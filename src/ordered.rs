//! Searches one large file with several threads that never wait for each other to finish a round. It is not in
//! Blood's bgrep, which searches a few blocks, waits for all threads, prints, and starts the next round.
//!
//! Each thread takes the next block, counts its lines, and so knows its first line number as soon as the blocks
//! before it are counted. It then searches the block and formats what it found while the block is still in the
//! processor's cache. Blocks are printed in order by whichever thread finishes the next one.
//!
//! A large file in a folder is searched like this too. It begins with the thread that found it, others join while
//! the folder has nothing else for them to do, and leave when it has.

use crate::generated::*;
use crate::runtime::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard};

const BLOCK: u64 = 262_144;
/// How far a thread may be ahead of the output, in blocks for each thread. Limits the memory for output.
const AHEAD: u64 = 4;
/// Output that may wait to be printed before threads stop taking more blocks.
const WAITING: u64 = 8 << 20;

/// Whether this search prints lines, and all of them. Others are left to bgrep's way. So is `--vimgrep`, which prints a
/// line again for each match in it: that can be too much to keep in memory.
pub fn suits(o: &bgrep_Options, shape: bgrep_Shape) -> bool {
    let context = matches!(shape, bgrep_Shape::Context);
    crate::faster::ON && matches!(o.mode, bgrep_Mode::Lines) && !matches!(shape, bgrep_Shape::Quiet)
        && !(o.quiet || o.vimgrep || o.passthru || o.multiline || o.null_data) && o.limit.is_none()
        && !(context && (o.json || o.stats || o.before > 64 || o.after > 64))
}

/// A block of whole lines. `lines` is known after counting, `part` after searching.
#[derive(Default)]
struct Block { end: u64, lines: u64, counted: bool, part: Option<bgrep_RenderedPart>, ctx: Option<bgrep_Ctx> }

struct State {
    /// The blocks from number `first` on, which are not printed yet.
    blocks: VecDeque<Block>,
    first: u64,
    /// All blocks before number `counted` are counted and have no NUL. They end at `clean`, `lines` lines in.
    counted: u64,
    clean: u64,
    lines: u64,
    printing: bool,
    /// Bytes of output that wait to be printed.
    waiting: u64,
    spare: Vec<std_bytes_Bytes>,
}

/// Where the output goes. Only the thread that set `printing` uses it.
struct Out<'a> { st: &'a mut bgrep_StreamState, sink: &'a mut std_bytes_Bytes, ctx: &'a mut bgrep_Ctx, began: bool, error: Option<Fail> }

struct Search<'a> {
    path: &'a [u8], o: &'a bgrep_Options, e: &'a bgrep_Engine, paint: &'a bgrep_Paint, color: bool, count: bool, shape: bgrep_Shape, mode: bgrep_SinkMode,
    fd: i32, size: u64, blocks: u64, ahead: u64, check_nul: bool, hold: u64,
    next: AtomicU64, threads: AtomicU64, stop: AtomicBool, state: Mutex<State>, changed: Condvar, out: Mutex<Out<'a>>,
}

/// Searches the file from the start, and leaves in `st` how far it came. Returns whether that is the end. If not, there
/// is a NUL byte somewhere, and the caller goes on from there in bgrep's way, which decides what is still printed.
pub fn search(path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, workers: u64, shape: bgrep_Shape, mode: bgrep_SinkMode, fd: i32, size: u64,
              check_nul: bool, hold: u64, st: &mut bgrep_StreamState, sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<bool, Fail> {
    let s = Search::new(path, o, e, paint, workers, shape, mode, fd, size, check_nul, hold, st, sink, ctx);
    std_tasks_run_workers(workers.min(s.blocks), |_| s.work(None, true));
    s.finish()
}

/// Files in folders from this size on are worth more than one thread.
const SHARED_MIN: u64 = 4 << 20;
/// Blocks that must be left for each thread before another joins. Below that, starting it doesn't save any time.
const JOIN_FOR: u64 = 16;
/// Threads that joined others in searching a file.
static JOINED: AtomicU64 = AtomicU64::new(0);
struct Joining<'s, 'e> { scope: &'s std::thread::Scope<'s, 'e>, free: &'s (dyn Fn() -> u64 + Sync), most: u64 }

thread_local! { static FOLDER: std::cell::Cell<Option<(&'static std_sync_Atomic<u64>, u64)>> = const { std::cell::Cell::new(None) } }
/// While this exists, the calling thread is one of those that search a folder, with `live` pieces of work left
/// and up to `workers` threads. The folder may have started fewer, one for each file.
pub struct InFolder;
impl InFolder {
    pub fn new(live: &std_sync_Atomic<u64>, workers: u64) -> Self {
        // SAFETY: `live` belongs to the folder's threads, and is forgotten before the calling thread is done.
        if workers > 1 { FOLDER.set(Some((unsafe { &*(live as *const std_sync_Atomic<u64>) }, workers))) }
        InFolder
    }
}
impl Drop for InFolder { fn drop(&mut self) { FOLDER.set(None) } }

/// Searches a large file in a folder if this thread is one of several. Others join while the folder has no work for
/// them. Returns nothing if the file has to be searched in bgrep's way, with everything as it was before.
pub fn in_folder(path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, shape: bgrep_Shape, fd: i32, size: u64,
                 sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<Option<bgrep_FileHit>, Fail> {
    if size < SHARED_MIN || !suits(o, shape) || !bgrep_can_map_encoding(o) { return Ok(None) }
    let Some((live, workers)) = FOLDER.get() else { return Ok(None) };
    let free = &|| workers.saturating_sub(std_sync_Atomic_load(live, std_sync_Ordering::Relaxed));
    let start_ns = if o.json || o.stats { crate::rt::now_ns() } else { 0 };
    let mut st = bgrep_StreamState { base: 0, line_no: 1, remaining: None, matched_lines: 0, matches: 0, started: false, stopped: None, stop_line: 0,
        done: false, binary_offset: None, bytes_printed: 0, start_ns, last_match_end: 0, keep_summary_after: false };
    let (before, ctx_before) = (std_bytes_Bytes_len(sink), ctx.clone());
    let most = crate::faster::threads_for_one_file();
    let s = Search::new(path, o, e, paint, most, shape, bgrep_SinkMode::Buffer, fd, size, !o.text, 0, &mut st, sink, ctx);
    // Threads started here can use `fd`. Those of the folder have their own tables of open files.
    std::thread::scope(|scope| s.work(Some(&Joining { scope, free, most }), true));
    if s.finish()? { return Ok(Some(bgrep_finish_stream_ok(path, o, e, st, size, sink, ctx, paint, shape, bgrep_SinkMode::Buffer)?)) }
    std_bytes_Bytes_truncate(sink, before);
    *ctx = ctx_before;
    Ok(None)
}

impl<'a> Search<'a> {
    fn new(path: &'a [u8], o: &'a bgrep_Options, e: &'a bgrep_Engine, paint: &'a bgrep_Paint, workers: u64, shape: bgrep_Shape, mode: bgrep_SinkMode, fd: i32, size: u64,
           check_nul: bool, hold: u64, st: &'a mut bgrep_StreamState, sink: &'a mut std_bytes_Bytes, ctx: &'a mut bgrep_Ctx) -> Self { Search {
        path, o, e, paint, color: paint.fmt.color, count: o.line_number || o.json || matches!(shape, bgrep_Shape::Context), shape, mode, fd, size, blocks: size.div_ceil(BLOCK), ahead: workers * AHEAD, check_nul, hold,
        next: AtomicU64::new(0), threads: AtomicU64::new(1), stop: AtomicBool::new(false), changed: Condvar::new(),
        state: Mutex::new(State { blocks: VecDeque::new(), first: 0, counted: 0, clean: 0, lines: 1, printing: false, waiting: 0, spare: vec![] }),
        out: Mutex::new(Out { st, sink, ctx, began: false, error: None }),
    } }
    fn finish(self) -> Result<bool, Fail> {
        let out = self.out.into_inner().unwrap();
        if let Some(e) = out.error { return Err(e) }
        let done = self.state.into_inner().unwrap().first == self.blocks;
        if done { out.st.base = self.size }
        Ok(done)
    }

    /// Lets one more thread join if there is a free one and enough left to do.
    fn grow<'s, 'e>(&'s self, j: &Joining<'s, 'e>) {
        let threads = self.threads.load(Relaxed);
        if threads >= j.most || self.next.load(Relaxed) + JOIN_FOR * threads >= self.blocks { return }
        let joined = JOINED.load(Relaxed);
        if joined >= (j.free)() || JOINED.compare_exchange(joined, joined + 1, Relaxed, Relaxed).is_err() { return }
        self.threads.fetch_add(1, Relaxed);
        let (scope, free, most) = (j.scope, j.free, j.most);
        let work = move || {
            self.work(Some(&Joining { scope, free, most }), false);
            self.threads.fetch_sub(1, Relaxed);
            JOINED.fetch_sub(1, Relaxed);
        };
        if std::thread::Builder::new().spawn_scoped(scope, work).is_err() {
            self.threads.fetch_sub(1, Relaxed);
            JOINED.fetch_sub(1, Relaxed);
        }
    }

    fn work<'s, 'e>(&'s self, joining: Option<&Joining<'s, 'e>>, first: bool) {
        let mut buf = std_bytes_Bytes_new();
        while !self.stop.load(Relaxed) {
            if let Some(j) = joining {
                if !first && JOINED.load(Relaxed) > (j.free)() { return }
                self.grow(j);
            }
            let i = self.next.fetch_add(1, Relaxed);
            if i >= self.blocks { return }
            let mut s = self.state.lock().unwrap();
            // Unless printing waits for more blocks to be checked for NUL.
            while (i >= s.first + self.ahead || s.waiting > WAITING) && !self.stop.load(Relaxed) && !(s.blocks.front().is_some_and(|b| b.part.is_some()) && !s.printing) {
                s = self.changed.wait(s).unwrap();
            }
            drop(s);
            let (at, back, from, to) = match self.read(i, &mut buf) { Ok(r) => r, Err(e) => return self.fail(e) };
            let all = std_bytes_Bytes_view_of(&buf);
            if self.check_nul && bgrep_find_nul_range(all, from.min(to), to) < to { return self.halt() }
            let text = &all[from.min(to) as usize..to as usize];
            // A block inside one long line has no line of its own.
            let end = if text.is_empty() { 0 } else { at + to };
            let lines = if self.count { bgrep_count_byte_avx2(text, bgrep_NL) } else { 0 };
            let mut s = self.state.lock().unwrap();
            let k = (i - s.first) as usize;
            while s.blocks.len() <= k { s.blocks.push_back(Block::default()) }
            s.blocks[k] = Block { end, lines, counted: true, part: None, ctx: None };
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
            } else if self.count {
                while s.counted <= i && !self.stop.load(Relaxed) { s = self.changed.wait(s).unwrap() }
                if s.counted <= i { return }
                // Not printed yet, as this block isn't searched.
                first_line = s.lines - s.blocks.range((i - s.first) as usize..(s.counted - s.first) as usize).map(|b| b.lines).sum::<u64>();
            }
            let mut spare = s.spare.pop().unwrap_or_else(std_bytes_Bytes_new);
            std_bytes_Bytes_clear(&mut spare);
            drop(s);
            let mut ctx = None;
            let part = if matches!(self.shape, bgrep_Shape::Context) {
                if text.is_empty() { bgrep_RenderedPart { errno_code: 0, out: spare, matched_lines: 0, matches: 0, first_full_end: 0, last_match_end: 0 } }
                else {
                    match self.with_context(&all[back as usize..from as usize], text, i == 0, first_line, at + from, spare) {
                        Ok((p, c)) => { ctx = Some(c); p }
                        Err(e) => return self.fail(e),
                    }
                }
            } else if bgrep_is_direct_human(self.o, self.color, self.shape) {
                bgrep_render_one_pread_buf(text, first_line, at + from, self.path, self.o, self.e, self.color, self.shape, spare)
            } else {
                bgrep_render_subchunks(text, first_line, self.count, at + from, self.path, self.o, self.e, self.color, None, bgrep_needs_spans(self.o, self.color), spare)
            };
            let mut s = self.state.lock().unwrap();
            let k = (i - s.first) as usize;
            s.waiting += std_bytes_Bytes_len(&part.out);
            s.blocks[k].part = Some(part);
            s.blocks[k].ctx = ctx;
            self.print(s);
        }
    }

    /// Searches a block whose matches are printed with the lines around them. `before` are the lines before it: enough to
    /// know which lines of this block follow a match, and which ones before it still have to be printed.
    fn with_context(&self, before: &[u8], text: &[u8], is_first: bool, first_line: u64, start: u64, mut out: std_bytes_Bytes) -> Result<(bgrep_RenderedPart, bgrep_Ctx), Fail> {
        let mut ctx = bgrep_Ctx_new(self.o.before, self.o.after);
        // The heading is added when printing. So is a `--` before the first lines of the file, while all other blocks
        // start as if there had been lines somewhere before them.
        ctx.started = true;
        if !is_first { ctx.printed_any = true; ctx.last_printed = 1; }
        let spans = bgrep_needs_spans(self.o, self.color);
        let mut feed = |text: &[u8], line: u64, start: u64, out: &mut std_bytes_Bytes| {
            let found = bgrep_scan_block(text, self.o, self.e, None, spans)?;
            bgrep_feed_lines(&mut ctx, out, self.paint, self.e, text, &found, line, start, 0)?;
            Ok::<_, Fail>(found)
        };
        if !before.is_empty() { feed(before, first_line - bgrep_count_byte_avx2(before, bgrep_NL), start - before.len() as u64, &mut out)?; }
        std_bytes_Bytes_clear(&mut out);
        let found = feed(text, first_line, start, &mut out)?;
        let matches = if spans { bgrep_submatch_total_for(&found, bgrep_suppress_zero_span_floor(self.o)) } else { 0 };
        let last_match_end = found.lines.items.last().map_or(0, |l| start + l.full_end);
        Ok((bgrep_RenderedPart { errno_code: 0, out, matched_lines: found.lines.items.len() as u64, matches, first_full_end: 0, last_match_end }, ctx))
    }

    /// Reads block `i`. Returns where `buf` starts in the file, where the lines before the block start in it, and where
    /// the block's own lines are: those that start after its first byte, up to and with the one that starts at the next block.
    fn read(&self, i: u64, buf: &mut std_bytes_Bytes) -> Result<(u64, u64, u64, u64), Fail> {
        let len = |b: &std_bytes_Bytes| std_bytes_Bytes_len(b);
        let newline = |b: &std_bytes_Bytes, from: u64| std_bytes_find_byte(std_bytes_Bytes_view_of(b), from, len(b), bgrep_NL);
        let start = i * BLOCK;
        let size = BLOCK.min(self.size - start);
        let context = matches!(self.shape, bgrep_Shape::Context);
        let mut more = if context { 4096 } else { 0 };
        loop {
            let at = start - start.min(more);
            // Where the block starts and ends in `buf`.
            let (first, last) = (start - at, start - at + size);
            let room = (last + bgrep_PREAD_PEEK).min(self.size - at);
            std_bytes_Bytes_clear(buf);
            std_bytes_Bytes_reserve(buf, room);
            std_bytes_Bytes_read_at(buf, self.fd, at, room)?;
            let from = if i == 0 { 0 } else { newline(buf, first) + 1 };
            // Inside one long line. The block it starts in reads all of it.
            if from > len(buf) { return Ok((at, 0, 0, 0)) }
            let mut back = from;
            if context && i > 0 {
                let want = self.o.before + self.o.after + 1;
                let (found, pos) = bgrep_tail_lines_start(&std_bytes_Bytes_view_of(buf)[..from as usize], want);
                // At 0 it may be the rest of a line.
                if at > 0 && (found < want || pos == 0) { more *= 8; continue }
                back = pos;
            }
            if start + size >= self.size || len(buf) <= last { return Ok((at, back, from, len(buf))) }
            let mut seen = last;
            loop {
                let end = newline(buf, seen);
                if end < len(buf) { return Ok((at, back, from, end + 1)) }
                seen = len(buf);
                let left = self.size.saturating_sub(at + seen);
                if left == 0 || std_bytes_Bytes_read_at(buf, self.fd, at + seen, left.min(bgrep_READ_BLOCK))? == 0 { return Ok((at, back, from, len(buf))) }
            }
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
            let is_first = s.first == 0;
            s.first += 1;
            self.changed.notify_all();
            drop(s);
            let part = b.part.unwrap();
            let r = self.print_block(is_first, b.end, b.lines, &part, b.ctx);
            if let Err(e) = r { self.fail(e) }
            s = self.state.lock().unwrap();
            s.waiting -= std_bytes_Bytes_len(&part.out);
            if std_bytes_Bytes_cap(&part.out) <= 4 * BLOCK { s.spare.push(part.out) }
        }
        s.printing = false;
        self.changed.notify_all();
    }

    fn print_block(&self, is_first: bool, end: u64, lines: u64, part: &bgrep_RenderedPart, block_ctx: Option<bgrep_Ctx>) -> Result<(), Fail> {
        if part.errno_code != 0 { return Err(Fail::std_os_Errno(std_os_Errno { code: part.errno_code })) }
        let mut out = self.out.lock().unwrap();
        let Out { st, sink, ctx, began, .. } = &mut *out;
        st.base = st.base.max(end);
        st.line_no += lines;
        st.matched_lines += part.matched_lines;
        st.matches += part.matches;
        bgrep_advance_last_match_end(st, part.last_match_end);
        let mut text = std_bytes_Bytes_view_of(&part.out);
        if !text.is_empty() {
            if bgrep_ensure_file_header(st, sink, self.path, self.o, self.color, bgrep_heading_gap(ctx.printed_any)) { ctx.printed_any = true }
            else if block_ctx.is_some() && !*began {
                if ctx.printed_any { self.separator(sink) }
            }
            if block_ctx.is_some() && !*began && !is_first {
                let mut s = std_bytes_Bytes_new();
                self.separator(&mut s);
                text = &text[std_bytes_Bytes_len(&s) as usize..];
            }
            *began = true;
            if self.o.json || self.o.stats { st.bytes_printed += bgrep_stats_visible_len(text, self.color && !self.o.json) }
            bgrep_emit_buf_to_sink(sink, text, self.mode)?;
        }
        // The caller prints what is still waiting for the lines after it, and may go on from here.
        if let Some(mut c) = block_ctx {
            c.printed_any = ctx.printed_any || *began;
            if !*began { c.last_printed = 0; c.started = false }
            c.matched_lines += ctx.matched_lines;
            c.matches += ctx.matches;
            **ctx = c;
        }
        if bgrep_should_flush(self.mode, std_bytes_Bytes_len(sink)) { bgrep_flush(sink)? }
        Ok(())
    }
    fn separator(&self, out: &mut std_bytes_Bytes) {
        if self.paint.ctx_sep_on { bgrep_push_context_sep(out, &Some(self.paint.ctx_sep.clone()), self.paint.fmt) }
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
