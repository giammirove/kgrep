//! Searches one large file with several threads that never wait for each other to finish a round. It is not in
//! Blood's bgrep, which searches a few blocks, waits for all threads, prints, and starts the next round.
//!
//! Each thread takes the next block, counts its lines, and so knows its first line number as soon as the blocks
//! before it are counted. It then searches the block and formats what it found while the block is still in the
//! processor's cache. Blocks are printed in order by whichever thread finishes the next one.

use crate::generated::*;
use crate::runtime::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard};

const BLOCK: u64 = 262_144;
/// How far a thread may be ahead of the output, in blocks for each thread. Limits the memory for output.
const AHEAD: u64 = 4;

/// Whether this search only prints lines, each on its own. All others are left to bgrep's way.
pub fn suits(o: &bgrep_Options, shape: bgrep_Shape) -> bool {
    crate::faster::ON && matches!(o.mode, bgrep_Mode::Lines) && !matches!(shape, bgrep_Shape::Quiet | bgrep_Shape::Context)
        && !(o.quiet || o.json || o.stats || o.vimgrep || o.passthru || o.multiline || o.null_data) && o.limit.is_none()
}

/// A block of whole lines. `lines` is known after counting, `part` after searching.
#[derive(Default)]
struct Block { end: u64, lines: u64, counted: bool, part: Option<bgrep_RenderedPart> }

struct State {
    /// The blocks from number `first` on, which are not printed yet.
    blocks: VecDeque<Block>,
    first: u64,
    /// All blocks before number `counted` are counted and have no NUL. They end at `clean`, `lines` lines in.
    counted: u64,
    clean: u64,
    lines: u64,
    printing: bool,
    spare: Vec<std_bytes_Bytes>,
}

/// Where the output goes. Only the thread that set `printing` uses it.
struct Out<'a> { st: &'a mut bgrep_StreamState, sink: &'a mut std_bytes_Bytes, ctx: &'a mut bgrep_Ctx, error: Option<Fail> }

struct Search<'a> {
    path: &'a [u8], o: &'a bgrep_Options, e: &'a bgrep_Engine, color: bool, shape: bgrep_Shape, mode: bgrep_SinkMode,
    fd: i32, size: u64, blocks: u64, ahead: u64, check_nul: bool, hold: u64,
    next: AtomicU64, stop: AtomicBool, state: Mutex<State>, changed: Condvar, out: Mutex<Out<'a>>,
}

/// Searches the file from the start, and leaves in `st` how far it came. Returns whether that is the end. If not, there
/// is a NUL byte somewhere, and the caller goes on from there in bgrep's way, which decides what is still printed.
pub fn search(path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, workers: u64, color: bool, shape: bgrep_Shape, mode: bgrep_SinkMode, fd: i32, size: u64,
              check_nul: bool, hold: u64, st: &mut bgrep_StreamState, sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<bool, Fail> {
    let s = Search {
        path, o, e, color, shape, mode, fd, size, blocks: size.div_ceil(BLOCK), ahead: workers * AHEAD, check_nul, hold,
        next: AtomicU64::new(0), stop: AtomicBool::new(false), changed: Condvar::new(),
        state: Mutex::new(State { blocks: VecDeque::new(), first: 0, counted: 0, clean: 0, lines: 1, printing: false, spare: vec![] }),
        out: Mutex::new(Out { st, sink, ctx, error: None }),
    };
    std_tasks_run_workers(workers.min(s.blocks), |_| s.work());
    let out = s.out.into_inner().unwrap();
    if let Some(e) = out.error { return Err(e) }
    let done = s.state.into_inner().unwrap().first == s.blocks;
    if done { out.st.base = size }
    Ok(done)
}

impl<'a> Search<'a> {
    fn work(&self) {
        let mut buf = std_bytes_Bytes_new();
        while !self.stop.load(Relaxed) {
            let i = self.next.fetch_add(1, Relaxed);
            if i >= self.blocks { return }
            let mut s = self.state.lock().unwrap();
            // Unless printing waits for more blocks to be checked for NUL.
            while i >= s.first + self.ahead && !self.stop.load(Relaxed) && !(s.blocks.front().is_some_and(|b| b.part.is_some()) && !s.printing) {
                s = self.changed.wait(s).unwrap();
            }
            drop(s);
            let (from, to) = match self.read(i, &mut buf) { Ok(r) => r, Err(e) => return self.fail(e) };
            let all = std_bytes_Bytes_view_of(&buf);
            let start = i * BLOCK;
            if self.check_nul && bgrep_find_nul_range(all, from.min(to), to) < to { return self.halt() }
            let text = &all[from.min(to) as usize..to as usize];
            // A block inside one long line has no line of its own.
            let end = if text.is_empty() { 0 } else { start + to };
            let lines = if self.o.line_number { bgrep_count_byte_avx2(text, bgrep_NL) } else { 0 };
            let mut s = self.state.lock().unwrap();
            let k = (i - s.first) as usize;
            while s.blocks.len() <= k { s.blocks.push_back(Block::default()) }
            s.blocks[k] = Block { end, lines, counted: true, part: None };
            let mut first_line = 1;
            if s.counted == i {
                first_line = s.lines;
                while let Some(b) = s.blocks.get((s.counted - s.first) as usize).filter(|b| b.counted) {
                    let (e, l) = (b.end, b.lines);
                    s.clean = s.clean.max(e);
                    s.lines += l;
                    s.counted += 1;
                }
                self.changed.notify_all();
            } else if self.o.line_number {
                while s.counted <= i && !self.stop.load(Relaxed) { s = self.changed.wait(s).unwrap() }
                if s.counted <= i { return }
                // Not printed yet, as this block isn't searched.
                first_line = s.lines - s.blocks.range((i - s.first) as usize..(s.counted - s.first) as usize).map(|b| b.lines).sum::<u64>();
            }
            let spare = s.spare.pop().unwrap_or_else(std_bytes_Bytes_new);
            drop(s);
            let part = if bgrep_is_direct_human(self.o, self.color, self.shape) {
                bgrep_render_one_pread_buf(text, first_line, start + from, self.path, self.o, self.e, self.color, self.shape, spare)
            } else {
                bgrep_render_subchunks(text, first_line, self.o.line_number, start + from, self.path, self.o, self.e, self.color, None, bgrep_needs_spans(self.o, self.color), spare)
            };
            let mut s = self.state.lock().unwrap();
            let k = (i - s.first) as usize;
            s.blocks[k].part = Some(part);
            self.print(s);
        }
    }

    /// Reads block `i`. Returns where its lines are in `buf`: those that start after its first byte, up to
    /// and with the one that starts at the next block.
    fn read(&self, i: u64, buf: &mut std_bytes_Bytes) -> Result<(u64, u64), Fail> {
        let start = i * BLOCK;
        let size = BLOCK.min(self.size - start);
        std_bytes_Bytes_clear(buf);
        let room = (size + bgrep_PREAD_PEEK).min(self.size - start);
        std_bytes_Bytes_reserve(buf, room);
        std_bytes_Bytes_read_at(buf, self.fd, start, room)?;
        let len = |b: &std_bytes_Bytes| std_bytes_Bytes_len(b);
        let newline = |b: &std_bytes_Bytes, from: u64| std_bytes_find_byte(std_bytes_Bytes_view_of(b), from, len(b), bgrep_NL);
        let from = if i == 0 { 0 } else { newline(buf, 0) + 1 };
        // One long line. The block it starts in reads all of it.
        if from > len(buf) { return Ok((0, 0)) }
        if start + size >= self.size || len(buf) <= size { return Ok((from, len(buf))) }
        let mut seen = size;
        loop {
            let at = newline(buf, seen);
            if at < len(buf) { return Ok((from, at + 1)) }
            seen = len(buf);
            let left = self.size.saturating_sub(start + seen);
            if left == 0 || std_bytes_Bytes_read_at(buf, self.fd, start + seen, left.min(bgrep_READ_BLOCK))? == 0 { return Ok((from, len(buf))) }
        }
    }

    /// Prints the blocks that are ready, unless another thread is doing so.
    fn print<'s>(&'s self, mut s: MutexGuard<'s, State>) {
        if s.printing { return }
        s.printing = true;
        loop {
            // bgrep prints nothing of a 64 KB block with a NUL in it, or of the last one before it (`hold`).
            let safe = if !self.check_nul || s.counted == self.blocks { u64::MAX }
                else if self.hold > 0 { s.clean.saturating_sub(self.hold) }
                else { s.clean / bgrep_READ_BLOCK * bgrep_READ_BLOCK };
            if !s.blocks.front().is_some_and(|b| b.part.is_some() && b.end <= safe) || self.stop.load(Relaxed) && self.failed() { break }
            let b = s.blocks.pop_front().unwrap();
            s.first += 1;
            self.changed.notify_all();
            drop(s);
            let part = b.part.unwrap();
            let r = self.print_block(b.end, b.lines, &part);
            if let Err(e) = r { self.fail(e) }
            s = self.state.lock().unwrap();
            if std_bytes_Bytes_cap(&part.out) <= 4 * BLOCK { s.spare.push(part.out) }
        }
        s.printing = false;
        self.changed.notify_all();
    }

    fn print_block(&self, end: u64, lines: u64, part: &bgrep_RenderedPart) -> Result<(), Fail> {
        if part.errno_code != 0 { return Err(Fail::std_os_Errno(std_os_Errno { code: part.errno_code })) }
        let mut out = self.out.lock().unwrap();
        let Out { st, sink, ctx, .. } = &mut *out;
        st.base = st.base.max(end);
        st.line_no += lines;
        if part.matched_lines == 0 { return Ok(()) }
        st.matched_lines += part.matched_lines;
        st.matches += part.matches;
        bgrep_advance_last_match_end(st, part.last_match_end);
        if bgrep_ensure_file_header(st, sink, self.path, self.o, self.color, bgrep_heading_gap(ctx.printed_any)) { ctx.printed_any = true }
        bgrep_emit_buf_to_sink(sink, std_bytes_Bytes_view_of(&part.out), self.mode)?;
        if bgrep_should_flush(self.mode, std_bytes_Bytes_len(sink)) { bgrep_flush(sink)? }
        Ok(())
    }

    fn failed(&self) -> bool { self.out.lock().unwrap().error.is_some() }
    fn fail(&self, e: Fail) {
        self.out.lock().unwrap().error.get_or_insert(e);
        self.halt()
    }
    fn halt(&self) {
        // With the lock, so that no thread misses it between its check and its wait.
        let _s = self.state.lock().unwrap();
        self.stop.store(true, Relaxed);
        self.changed.notify_all();
    }
}
