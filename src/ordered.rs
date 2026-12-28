//! Searches one large file with several threads that never wait for each other to finish a round. It is not in
//! Blood's bgrep, which searches a few blocks, waits for all threads, prints, and starts the next round.
//!
//! Each thread takes the next block, counts its lines, and so knows its first line number as soon as the blocks
//! before it are counted. It then searches the block and formats what it found while the block is still in the
//! processor's cache. Blocks are printed in order by whichever thread finishes the next one.
//!
//! A large file in a folder is searched like this too. It begins with the thread that found it, others join while
//! the folder has nothing else for them to do, and leave when it has.
//!
//! What comes through a pipe is read by one thread at a time, which then searches what it read while the next one
//! reads. It begins when data arrives faster than one thread searches it, and ends when it doesn't.
//!
//! None of this decides what happens at a NUL byte or at the limit of `-m`: it stops before that block, and bgrep's
//! own code goes on from there.

use crate::generated::*;
use crate::runtime::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

const BLOCK: u64 = 262_144;
/// How far a thread may be ahead of the output, in blocks for each thread. Limits the memory for output.
const AHEAD: u64 = 4;
/// Output that may wait to be printed before threads stop taking more blocks.
const WAITING: u64 = 8 << 20;

/// Whether this search prints lines, and all of them. Others are left to bgrep's way. So is `--vimgrep`, which prints a
/// line again for each match in it: that can be too much to keep in memory.
pub fn suits(o: &bgrep_Options, shape: bgrep_Shape) -> bool { o.limit.is_none() && prints(o, shape) }
fn prints(o: &bgrep_Options, shape: bgrep_Shape) -> bool {
    let context = matches!(shape, bgrep_Shape::Context);
    crate::faster::ON && matches!(o.mode, bgrep_Mode::Lines) && !matches!(shape, bgrep_Shape::Quiet)
        && !(o.quiet || o.vimgrep || o.passthru || o.multiline || o.null_data)
        && !(context && (o.json || o.stats || o.before > 64 || o.after > 64))
}

/// Whether this search only counts, or only asks whether there is a match.
fn counts(o: &bgrep_Options, shape: bgrep_Shape) -> bool {
    crate::faster::ON && (o.quiet || !matches!(o.mode, bgrep_Mode::Lines | bgrep_Mode::Files))
        && !(o.json || o.stats || o.vimgrep || o.passthru || o.multiline || o.null_data)
        && !bgrep_opts_count_keeps_window(o) && !bgrep_summary_keeps_after_context(o, shape)
}

/// Whether a large file in a folder is searched with `in_folder`.
pub fn shares(o: &bgrep_Options, shape: bgrep_Shape) -> bool { FOLDER.get().is_some() && (prints(o, shape) || counts(o, shape)) && bgrep_can_map_encoding(o) }

/// A block of whole lines. `lines` is known after counting, `part` after searching.
#[derive(Default)]
struct Block { end: u64, lines: u64, counted: bool, part: Option<bgrep_RenderedPart>, ctx: Option<bgrep_Ctx>, text: Option<Arc<std_bytes_Bytes>> }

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

/// Data that can only be read in order. Whoever has the lock reads the next block.
struct Stream {
    next: u64,
    /// Where `carry` starts, which is the start of a line that isn't complete yet.
    at: u64,
    carry: std_bytes_Bytes,
    /// The last piece that was read, if it has a NUL byte.
    nul: std_bytes_Bytes,
    ended: bool,
    late: u32,
}

/// Where the output goes. Only the thread that set `printing` uses it.
struct Out<'a> { st: &'a mut bgrep_StreamState, sink: &'a mut std_bytes_Bytes, ctx: &'a mut bgrep_Ctx, began: bool, error: Option<Fail> }

struct Search<'a> {
    path: &'a [u8], o: &'a bgrep_Options, e: &'a bgrep_Engine, paint: &'a bgrep_Paint, color: bool, count: bool, shape: bgrep_Shape, mode: bgrep_SinkMode,
    silent: bool, stream: Option<Mutex<Stream>>, fd: i32, size: u64, blocks: AtomicU64, ahead: u64, check_nul: bool, hold: u64, few: bool,
    next: AtomicU64, threads: AtomicU64, stop: AtomicBool, limit: AtomicBool, state: Mutex<State>, changed: Condvar, out: Mutex<Out<'a>>,
}

/// Searches the file from the start, and leaves in `st` how far it came. Returns whether that is the end. If not, there
/// is a NUL byte somewhere, and the caller goes on from there in bgrep's way, which decides what is still printed.
pub fn search(path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, workers: u64, shape: bgrep_Shape, mode: bgrep_SinkMode, fd: i32, size: u64,
              check_nul: bool, hold: u64, st: &mut bgrep_StreamState, sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<bool, Fail> {
    let s = Search::new(path, o, e, paint, workers, shape, mode, fd, size, check_nul, hold, st, sink, ctx);
    std_tasks_run_workers(workers.min(size.div_ceil(BLOCK)), |_| s.work(None, true));
    s.finish()
}

/// Files in folders from this size on are worth more than one thread.
pub const SHARED_MIN: u64 = 4 << 20;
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

/// Threads of a sorted search that have something to do.
static SORTING: std_sync_Atomic<u64> = std_sync_Atomic(AtomicU64::new(0));
/// While this exists, the calling thread works on a piece of a sorted search.
pub struct Sorting { _folder: InFolder }
impl Sorting {
    pub fn new(workers: u64) -> Self { SORTING.0.fetch_add(1, Relaxed); Sorting { _folder: InFolder::new(&SORTING, workers) } }
}
impl Drop for Sorting { fn drop(&mut self) { SORTING.0.fetch_sub(1, Relaxed); } }
/// What is found in a file of this size may wait in memory until the files before it are printed.
pub const SORTED_MAX: u64 = 256 << 20;

/// Searches a large file in a folder if this thread is one of several. Others join while the folder has no work for
/// them. Returns nothing if the file has to be searched in bgrep's way, with everything as it was before.
pub fn in_folder(path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, shape: bgrep_Shape, fd: i32, size: u64,
                 sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<Option<bgrep_FileHit>, Fail> {
    if size < SHARED_MIN || !(prints(o, shape) || counts(o, shape)) || bgrep_budget_spent(o.limit) || !bgrep_can_map_encoding(o) { return Ok(None) }
    let Some((live, workers)) = FOLDER.get() else { return Ok(None) };
    let free = &|| workers.saturating_sub(std_sync_Atomic_load(live, std_sync_Ordering::Relaxed));
    let mut st = start(o);
    let (before, ctx_before) = (std_bytes_Bytes_len(sink), ctx.clone());
    let most = crate::faster::threads_for_one_file();
    let s = Search::new(path, o, e, paint, most, shape, bgrep_SinkMode::Buffer, fd, size, !o.text, 0, &mut st, sink, ctx);
    // Threads started here can use `fd`. Those of the folder have their own tables of open files.
    std::thread::scope(|scope| s.work(Some(&Joining { scope, free, most }), true));
    let limit = s.limit.load(Relaxed);
    if s.finish()? { return Ok(Some(bgrep_finish_stream_ok(path, o, e, st, size, sink, ctx, paint, shape, bgrep_SinkMode::Buffer)?)) }
    if limit {
        let mut carry = go_on_at(fd, st.base, bgrep_CHUNK)?;
        if o.text || bgrep_find_nul(std_bytes_Bytes_view_of(&carry)) == std_bytes_Bytes_len(&carry) {
            return Ok(Some(bgrep_huge_search_serial_from(path, o, e, st, &mut carry, sink, ctx, paint, shape, &std_os_from_raw(fd), size,
                                                         bgrep_PathOrigin::Walked, bgrep_CHUNK, bgrep_SinkMode::Buffer)?))
        }
    }
    std_bytes_Bytes_truncate(sink, before);
    *ctx = ctx_before;
    Ok(None)
}

pub fn start(o: &bgrep_Options) -> bgrep_StreamState { bgrep_StreamState {
    base: 0, line_no: 1, remaining: bgrep_file_limit(o), matched_lines: 0, matches: 0, started: false, stopped: None, stop_line: 0,
    done: false, binary_offset: None, bytes_printed: 0, start_ns: if o.json || o.stats { crate::rt::now_ns() } else { 0 }, last_match_end: 0, keep_summary_after: false,
} }

/// Makes `fd` ready for bgrep's way of reading from `base` on, with reads that start at multiples of `step` as if it had
/// read from the start. Returns the rest before that.
fn go_on_at(fd: i32, base: u64, step: u64) -> Result<std_bytes_Bytes, Fail> {
    let mut carry = std_bytes_Bytes_new();
    let rest = base.next_multiple_of(step) - base;
    // With this much room, all later reads are `step` long.
    std_bytes_Bytes_reserve(&mut carry, rest + 2 * step);
    if rest > 0 { std_bytes_Bytes_read_at(&mut carry, fd, base, rest)?; }
    std_os_Fd_lseek(&std_os_from_raw(fd), (base + std_bytes_Bytes_len(&carry)) as i64, std_os_SEEK_SET)?;
    Ok(carry)
}

/// Searches a large file of which only the first matches are printed. Usually they come early, so it begins with one
/// thread. `step` is how much bgrep would read at a time. The file must not start with a byte order mark.
pub fn limited(path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, workers: u64, origin: bgrep_PathOrigin, shape: bgrep_Shape, mode: bgrep_SinkMode,
               fd: i32, size: u64, step: u64, sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<Option<bgrep_FileHit>, Fail> {
    if workers <= 1 || size < SHARED_MIN || o.limit.is_none() || bgrep_budget_spent(o.limit) || !(prints(o, shape) || counts(o, shape)) { return Ok(None) }
    let mut st = start(o);
    let s = Search::new(path, o, e, paint, workers, shape, mode, fd, size, !o.text, bgrep_late_nul_hold(o, origin, shape), &mut st, sink, ctx);
    let free = &|| workers;
    std::thread::scope(|scope| s.work(Some(&Joining { scope, free, most: workers }), true));
    if s.finish()? { return Ok(Some(bgrep_finish_stream_ok(path, o, e, st, size, sink, ctx, paint, shape, mode)?)) }
    let mut carry = go_on_at(fd, st.base, step)?;
    Ok(Some(bgrep_huge_search_serial_from(path, o, e, st, &mut carry, sink, ctx, paint, shape, &std_os_from_raw(fd), size, origin, step, mode)?))
}

/// Searches a large file that is the standard input, as in `kgrep word < file`.
pub fn redirected(path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, shape: bgrep_Shape, mode: bgrep_SinkMode,
                  sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<Option<bgrep_FileHit>, Fail> {
    if !(prints(o, shape) || counts(o, shape)) || bgrep_budget_spent(o.limit) { return Ok(None) }
    let fd = std_os_from_raw(0);
    let size = std_os_regular_file_size(&fd);
    let workers = bgrep_single_file_workers(o, bgrep_par_threads(o.threads), size, e);
    if workers <= 1 || size < SHARED_MIN || std_os_Fd_lseek(&fd, 0, std_os_SEEK_CUR).unwrap_or(1) != 0 { return Ok(None) }
    let mut head = std_bytes_Bytes_new();
    std_bytes_Bytes_reserve(&mut head, 16);
    std_bytes_Bytes_read_at(&mut head, 0, 0, 16)?;
    if !matches!(bgrep_resolve_head_encoding(o.encoding, std_bytes_Bytes_view_of(&head)).0, bgrep_BomKind::None) { return Ok(None) }
    let mut st = start(o);
    let few = st.remaining.is_some();
    let s = Search::new(path, o, e, paint, workers, shape, mode, 0, size, !o.text, 0, &mut st, sink, ctx);
    let free = &|| workers;
    if few { std::thread::scope(|scope| s.work(Some(&Joining { scope, free, most: workers }), true)) }
    else { std_tasks_run_workers(workers, |_| s.work(None, true)); }
    s.finish()?;
    // The file may have grown.
    let mut carry = go_on_at(0, st.base, bgrep_READ_BLOCK)?;
    Ok(Some(bgrep_huge_search_serial_from(path, o, e, st, &mut carry, sink, ctx, paint, shape, &fd, 0, bgrep_PathOrigin::Explicit, bgrep_READ_BLOCK, mode)?))
}

unsafe extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn poll(fds: *mut PollFd, n: u64, ms: i32) -> i32;
}
#[repr(C)]
struct PollFd { fd: i32, events: i16, revents: i16 }
/// Bytes that can be read from `fd` now.
fn ready(fd: i32) -> u64 {
    let mut n = 0i32;
    // SAFETY: FIONREAD writes one int.
    if unsafe { ioctl(fd, 0x541B, &mut n) } == 0 { n as u32 as u64 } else { 0 }
}
/// Waits up to `ms` for something to read, or the end.
fn wait_for(fd: i32, ms: i32) -> bool {
    let mut p = PollFd { fd, events: 1, revents: 0 };
    // SAFETY: one valid entry.
    unsafe { poll(&mut p, 1, ms) != 0 }
}

/// Bytes that one thread searches first, and reads after that which found enough waiting, before more threads help.
const ALONE: u64 = 1 << 20;
const BEHIND: u32 = 4;
/// Blocks in a row that nobody was there to read, before one more thread helps.
const LATE: u32 = 6;

/// How bgrep's loop over a stream gets help. It calls `help` before each read, with the state that the read begins with.
pub struct Helper { fits: bool, behind: u32, nul: std_bytes_Bytes, threads: u64 }
impl Helper {
    pub fn new(o: &bgrep_Options, shape: bgrep_Shape, size: u64, step: u64) -> Self {
        let fits = size == 0 && step == bgrep_READ_BLOCK && !matches!(shape, bgrep_Shape::Context) && (prints(o, shape) || counts(o, shape));
        Helper { fits, behind: 0, nul: std_bytes_Bytes_new(), threads: if fits { bgrep_par_threads(o.threads).min(crate::faster::threads_for_one_file()) } else { 1 } }
    }
    /// Searches with several threads for as long as data keeps coming, if it does. `st` and `carry` are then as if bgrep had
    /// read all that itself. Returns whether `carry` has more lines to search before the next read.
    pub fn help(&mut self, path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, shape: bgrep_Shape, mode: bgrep_SinkMode, fd: i32,
                st: &mut bgrep_StreamState, carry: &mut std_bytes_Bytes, sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<bool, Fail> {
        if self.threads <= 1 || st.base < ALONE || st.binary_offset.is_some() || st.stop_line > 0 { return Ok(false) }
        self.behind = if ready(fd) >= bgrep_READ_BLOCK / 2 { self.behind + 1 } else { 0 };
        if self.behind < BEHIND { return Ok(false) }
        self.behind = 0;
        if fd != 0 {
            let size = std_os_regular_file_size(&std_os_from_raw(fd));
            if size > 0 {
                self.threads = 1;
                return self.rest_of_file(path, o, e, paint, shape, mode, fd, size, st, carry, sink, ctx)
            }
        }
        let stream = Stream { next: 0, at: st.base, carry: std::mem::replace(carry, std_bytes_Bytes_new()), nul: std_bytes_Bytes_new(), ended: false, late: 0 };
        let mut s = Search::new(path, o, e, paint, self.threads, shape, mode, fd, 0, false, 0, st, sink, ctx);
        s.stream = Some(Mutex::new(stream));
        s.blocks = AtomicU64::new(u64::MAX);
        std::thread::scope(|scope| {
            let j = Joining { scope, free: &|| 0, most: self.threads };
            s.start_one(&j);
            s.work(Some(&j), true);
        });
        let stream = s.stream.take().unwrap().into_inner().unwrap();
        // Blocks from the one with the last match that is wanted.
        let rest = std::mem::take(&mut s.state.get_mut().unwrap().blocks);
        s.finish()?;
        for b in rest { if let Some(t) = &b.text { std_bytes_Bytes_push_bytes(carry, std_bytes_Bytes_view_of(t)) } }
        let more = std_bytes_Bytes_len(carry) > 0;
        std_bytes_Bytes_reserve(carry, std_bytes_Bytes_len(&stream.carry) + 2 * bgrep_READ_BLOCK);
        std_bytes_Bytes_push_bytes(carry, std_bytes_Bytes_view_of(&stream.carry));
        self.nul = stream.nul;
        Ok(more)
    }
    /// Searches the rest of a file in a folder for its first match, for which bgrep reads small pieces.
    fn rest_of_file(&self, path: &[u8], o: &bgrep_Options, e: &bgrep_Engine, paint: &bgrep_Paint, shape: bgrep_Shape, mode: bgrep_SinkMode, fd: i32, size: u64,
                    st: &mut bgrep_StreamState, carry: &mut std_bytes_Bytes, sink: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<bool, Fail> {
        let Some((live, workers)) = FOLDER.get() else { return Ok(false) };
        if size < st.base + SHARED_MIN || !counts(o, shape) || !bgrep_is_count_only(o) || !bgrep_quits_on_first_match(o) || st.matched_lines > 0 { return Ok(false) }
        let free = &|| workers.saturating_sub(std_sync_Atomic_load(live, std_sync_Ordering::Relaxed));
        // Nothing was found up to here, so some lines may be searched again.
        let from = (st.base - 1) / BLOCK;
        let most = crate::faster::threads_for_one_file();
        let mut s = Search::new(path, o, e, paint, most, shape, mode, fd, size, !o.text, 0, st, sink, ctx);
        s.next = AtomicU64::new(from);
        s.few = false;
        let state = s.state.get_mut().unwrap();
        (state.first, state.counted, state.clean) = (from, from, from * BLOCK);
        std::thread::scope(|scope| s.work(Some(&Joining { scope, free, most }), true));
        s.finish()?;
        *carry = go_on_at(fd, st.base, bgrep_READ_BLOCK)?;
        Ok(std_bytes_Bytes_len(carry) > 0)
    }
    /// What was read already but not searched, which is the next thing to read. It has a NUL byte.
    pub fn take(&mut self, carry: &mut std_bytes_Bytes) -> u64 {
        let nul = std::mem::replace(&mut self.nul, std_bytes_Bytes_new());
        std_bytes_Bytes_push_bytes(carry, std_bytes_Bytes_view_of(&nul));
        std_bytes_Bytes_len(&nul)
    }
}

impl<'a> Search<'a> {
    fn new(path: &'a [u8], o: &'a bgrep_Options, e: &'a bgrep_Engine, paint: &'a bgrep_Paint, workers: u64, shape: bgrep_Shape, mode: bgrep_SinkMode, fd: i32, size: u64,
           check_nul: bool, hold: u64, st: &'a mut bgrep_StreamState, sink: &'a mut std_bytes_Bytes, ctx: &'a mut bgrep_Ctx) -> Self { Search {
        silent: counts(o, shape), stream: None, limit: AtomicBool::new(false),
        path, o, e, paint, color: paint.fmt.color, count: o.line_number || o.json || matches!(shape, bgrep_Shape::Context), shape, mode, fd, size, blocks: AtomicU64::new(size.div_ceil(BLOCK)), ahead: workers.max(2) * AHEAD, check_nul, hold, few: st.remaining.is_some(),
        next: AtomicU64::new(0), threads: AtomicU64::new(1), stop: AtomicBool::new(false), changed: Condvar::new(),
        state: Mutex::new(State { blocks: VecDeque::new(), first: 0, counted: 0, clean: 0, lines: st.line_no, printing: false, waiting: 0, spare: vec![] }),
        out: Mutex::new(Out { st, sink, ctx, began: false, error: None }),
    } }
    fn finish(self) -> Result<bool, Fail> {
        let out = self.out.into_inner().unwrap();
        if let Some(e) = out.error { return Err(e) }
        let done = self.state.into_inner().unwrap().first == self.blocks.load(Relaxed);
        if done && self.stream.is_none() && self.size > 0 { out.st.base = self.size }
        Ok(done)
    }

    /// Lets one more thread join if there is a free one and enough left to do.
    fn grow<'s, 'e>(&'s self, j: &Joining<'s, 'e>) {
        let threads = self.threads.load(Relaxed);
        if threads >= j.most || self.next.load(Relaxed) + JOIN_FOR * threads >= self.blocks.load(Relaxed) { return }
        // The first matches are often enough.
        if self.few && self.next.load(Relaxed) < 4 { return }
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

    /// Starts one more thread for a stream.
    fn start_one<'s, 'e>(&'s self, j: &Joining<'s, 'e>) {
        self.threads.fetch_add(1, Relaxed);
        let (scope, most) = (j.scope, j.most);
        let _ = std::thread::Builder::new().spawn_scoped(scope, move || self.work(Some(&Joining { scope, free: &|| 0, most }), false));
    }

    fn work<'s, 'e>(&'s self, joining: Option<&Joining<'s, 'e>>, first: bool) {
        let mut buf = std_bytes_Bytes_new();
        while !self.stop.load(Relaxed) {
            if let Some(j) = joining.filter(|_| self.stream.is_none()) {
                if !first && JOINED.load(Relaxed) > (j.free)() { return }
                self.grow(j);
            }
            let (i, at, back, from, to);
            if let Some(stream) = &self.stream {
                // If nobody was reading, although there was something to read, all threads were busy searching.
                let (mut stream, free) = match stream.try_lock() { Ok(s) => (s, true), Err(_) => (stream.lock().unwrap(), false) };
                drop(self.wait_to_print(stream.next));
                if self.stop.load(Relaxed) { return }
                stream.late = if free && ready(self.fd) >= bgrep_READ_BLOCK / 2 { stream.late + 1 } else { 0 };
                if let Some(j) = joining.filter(|j| stream.late >= LATE && self.threads.load(Relaxed) < j.most) { stream.late = 0; self.start_one(j) }
                if !self.take(&mut stream, &mut buf) { return }
                i = stream.next;
                stream.next += 1;
                (back, from, to) = (0, 0, std_bytes_Bytes_len(&buf));
                at = stream.at - to;
            } else {
                i = self.next.fetch_add(1, Relaxed);
                if i >= self.blocks.load(Relaxed) { return }
                drop(self.wait_to_print(i));
                (at, back, from, to) = match self.read(i, &mut buf) { Ok(r) => r, Err(e) => return self.fail(e) };
            }
            // Kept until it is printed, in case it can't be.
            let keep = if self.stream.is_some() && self.few { Some(Arc::new(std::mem::replace(&mut buf, std_bytes_Bytes_new()))) } else { None };
            let all = std_bytes_Bytes_view_of(keep.as_deref().unwrap_or(&buf));
            if self.check_nul && bgrep_find_nul_range(all, from.min(to), to) < to { return self.halt() }
            let text = &all[from.min(to) as usize..to as usize];
            // A block inside one long line has no line of its own.
            let end = if text.is_empty() { 0 } else { at + to };
            let lines = if self.count { bgrep_count_byte_avx2(text, bgrep_NL) } else { 0 };
            let mut s = self.state.lock().unwrap();
            let k = (i - s.first) as usize;
            while s.blocks.len() <= k { s.blocks.push_back(Block::default()) }
            s.blocks[k] = Block { end, lines, counted: true, part: None, ctx: None, text: keep.clone() };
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
            let part = if self.silent {
                match self.count_matches(text, at + from) { Ok(p) => p, Err(e) => return self.fail(e) }
            } else if matches!(self.shape, bgrep_Shape::Context) {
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

    /// Waits until block `i` isn't too far ahead of the output.
    fn wait_to_print(&self, i: u64) -> MutexGuard<'_, State> {
        let mut s = self.state.lock().unwrap();
        // Unless printing waits for more blocks to be checked for NUL.
        while (i >= s.first + self.ahead || s.waiting > WAITING) && !self.stop.load(Relaxed) && !(s.blocks.front().is_some_and(|b| b.part.is_some()) && !s.printing) {
            s = self.changed.wait(s).unwrap();
        }
        s
    }

    /// Reads the next block of a stream, of whole lines, into `buf`. Returns whether there is one. If not, the stream ended,
    /// has a NUL byte, or nothing came for a while: then bgrep's loop goes on, which knows how to wait.
    fn take(&self, stream: &mut Stream, buf: &mut std_bytes_Bytes) -> bool {
        if stream.ended { return false }
        std_bytes_Bytes_clear(buf);
        std_bytes_Bytes_push_bytes(buf, std_bytes_Bytes_view_of(&stream.carry));
        let mut cut = 0;
        loop {
            let len = std_bytes_Bytes_len(buf);
            if len >= BLOCK && cut > 0 { break }
            if ready(self.fd) == 0 {
                if !wait_for(self.fd, if cut > 0 { 1 } else { 2 }) { stream.ended = cut == 0; break }
            }
            let got = std_bytes_Bytes_read_from_fd(buf, &std_os_from_raw(self.fd), BLOCK).unwrap_or(0);
            if got == 0 { stream.ended = true; break }
            let all = std_bytes_Bytes_view_of(buf);
            let nul = if self.o.text { len + got } else { bgrep_find_nul_range(all, len, len + got) };
            if nul < len + got {
                // bgrep reads less at a time, and prints nothing of the piece with the NUL in it.
                let keep = len.max(nul - ((stream.at + nul) % bgrep_READ_BLOCK).min(nul));
                cut = cut.max(bgrep_last_line_end(&all[..keep as usize], len));
                std_bytes_Bytes_push_bytes(&mut stream.nul, &all[keep as usize..]);
                std_bytes_Bytes_truncate(buf, keep);
                stream.ended = true;
                break
            }
            cut = cut.max(bgrep_last_line_end(all, len));
        }
        std_bytes_Bytes_clear(&mut stream.carry);
        std_bytes_Bytes_push_bytes(&mut stream.carry, &std_bytes_Bytes_view_of(buf)[cut as usize..]);
        std_bytes_Bytes_truncate(buf, cut);
        stream.at += cut;
        if stream.ended { self.blocks.store(stream.next + (cut > 0) as u64, Relaxed) }
        cut > 0
    }

    fn count_matches(&self, text: &[u8], start: u64) -> Result<bgrep_RenderedPart, Fail> {
        let mut part = bgrep_RenderedPart { errno_code: 0, out: std_bytes_Bytes_new(), matched_lines: 0, matches: 0, first_full_end: 0, last_match_end: 0 };
        if bgrep_is_count_only(self.o) {
            part.matched_lines = bgrep_count_block(text, self.o, self.e, if bgrep_quits_on_first_match(self.o) { Some(1) } else { None })?;
        } else {
            let found = bgrep_scan_block(text, self.o, self.e, None, true)?;
            part.matched_lines = found.lines.items.len() as u64;
            part.matches = bgrep_submatch_total_for(&found, bgrep_suppress_zero_span_floor(self.o));
            part.last_match_end = found.lines.items.last().map_or(0, |l| start + l.full_end);
        }
        Ok(part)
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
            let safe = if !self.check_nul || s.counted == self.blocks.load(Relaxed) { u64::MAX }
                else if self.hold > 0 { s.clean.saturating_sub(self.hold) }
                else { s.clean / bgrep_READ_BLOCK * bgrep_READ_BLOCK };
            if !s.blocks.front().is_some_and(|b| b.part.is_some() && b.end <= safe) || self.stop.load(Relaxed) && self.failed() { break }
            // The one with the last match that is wanted.
            if self.out.lock().unwrap().st.remaining.is_some_and(|left| s.blocks[0].part.as_ref().unwrap().matched_lines >= left) {
                self.limit.store(true, Relaxed);
                self.stop.store(true, Relaxed);
                break
            }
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
        if let Some(left) = &mut st.remaining { *left -= part.matched_lines }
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
