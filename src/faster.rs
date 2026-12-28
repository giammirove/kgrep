//! Search improvements that are not in Blood's bgrep. Everything else in this program follows
//! bgrep's own way of searching; the few places that call into this file are listed in
//! DEVIATIONS.md under "Added for speed". A build with `--features plain` leaves them out, to compare
//! the languages with the same code.

use crate::generated::*;
use crate::rt;
use crate::runtime::*;
use std::os::unix::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

pub const ON: bool = !cfg!(feature = "plain");

/// The description of all options. bgrep builds it four times per run; this keeps the first one.
pub struct Options(Option<cli_Spec>);
static OPTIONS: std::sync::Mutex<Option<cli_Spec>> = std::sync::Mutex::new(None);
impl Options {
    pub fn take() -> Self { Options(Some(if ON { OPTIONS.lock().unwrap().take() } else { None }.unwrap_or_else(bgrep_cli_spec))) }
    pub fn into_inner(mut self) -> cli_Spec { self.0.take().unwrap() }
}
impl std::ops::Deref for Options { type Target = cli_Spec; fn deref(&self) -> &cli_Spec { self.0.as_ref().unwrap() } }
impl Drop for Options { fn drop(&mut self) { if ON && self.0.is_some() { *OPTIONS.lock().unwrap() = self.0.take() } } }

thread_local! { static OWN_FILES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }

/// Gives the calling thread its own table of open files, with only the standard streams and `keep` in it.
/// Threads share one table by default, and the kernel locks it whenever a file is opened or closed, so
/// many threads spend much of their time waiting for each other. Files opened from now on can't be used
/// by other threads. Everything else must be closed: a copy of a pipe that another thread has just opened to
/// a decompression program would keep that pipe from ever ending.
pub fn own_files(keep: Option<i32>) {
    unsafe extern "C" { fn syscall(n: i64, ...) -> i64; }
    const CLOSE_RANGE: i64 = 436; // the same number on every kind of processor
    const UNSHARE: u32 = 2;
    let close = |from: i32, to: u32, flags: u32| unsafe { syscall(CLOSE_RANGE, from as u32, to, flags) } == 0;
    // Linux before 5.9 doesn't have this. The table then stays shared, which is only slower.
    if ON && close(keep.map_or(3, |k| k.max(2) + 1), u32::MAX, UNSHARE) {
        if let Some(k) = keep.filter(|k| *k > 3) { close(3, k as u32 - 1, 0); }
        OWN_FILES.set(true)
    }
}
pub fn has_own_files() -> bool { ON && OWN_FILES.get() }
/// For a thread started by one with its own files.
pub fn inherit_own_files() { OWN_FILES.set(true) }

/// The most threads for one file without `-j`. bgrep uses 4, and 8 with `-j8`. Eight take about 30% less
/// time for up to a quarter more processor time. More than 8 don't help.
pub fn threads_for_one_file() -> u64 { if ON { 8 } else { bgrep_PAR_SINGLE_AUTO_MAX } }

/// Threads that search a tree together. It begins with one, and each thread that takes on work starts
/// another while more work is waiting: a small project is searched before 20 threads have started.
pub struct Crew { size: u64, started: AtomicU64, hurry: AtomicBool, since: std::time::Instant, running: (std::sync::Mutex<u64>, std::sync::Condvar), work: &'static (dyn Fn(&Crew) + Sync) }

pub fn run_crew<T: Send>(size: u64, work: impl Fn(&Crew) -> T + Sync) -> std_Vec<T> {
    let results = std::sync::Mutex::new(Vec::new());
    ALL_STARTED.store(false, Relaxed);
    let each = |crew: &Crew| { let r = work(crew); results.lock().unwrap().push(r) };
    let each: &(dyn Fn(&Crew) + Sync) = &each;
    // SAFETY: this function waits for every thread it started, and a panic aborts the process, so
    // `each`, `crew` and what they borrow outlive the threads.
    let each = unsafe { std::mem::transmute::<&(dyn Fn(&Crew) + Sync), &'static (dyn Fn(&Crew) + Sync)>(each) };
    let crew = Crew { size, started: AtomicU64::new(1), hurry: AtomicBool::new(false), since: std::time::Instant::now(), running: Default::default(), work: each };
    each(&crew);
    // Only a running thread starts another, so none can start after the count reached zero.
    let mut n = crew.running.0.lock().unwrap();
    while *n > 0 { n = crew.running.1.wait(n).unwrap() }
    drop(n);
    std_Vec { items: results.into_inner().unwrap() }
}

type Job = Box<dyn FnOnce() + Send>;
/// Threads that were started early and wait for a crew.
static HELPERS: std::sync::Mutex<Vec<std::sync::mpsc::Sender<Job>>> = std::sync::Mutex::new(Vec::new());
const EARLY_HELPERS: u64 = 6;

/// Starts a few threads for a folder while the main thread still prepares the search and reads ignore files.
/// Starting one takes about 0.1 ms, a large part of the time that a small project needs.
pub fn start_helpers(o: &bgrep_Options) {
    let Some(root) = o.roots.items.first() else { return };
    if !ON || o.threads == 1 || bgrep_Options_is_sorted(o) { return }
    let files = matches!(o.mode, bgrep_Mode::Files);
    let folder = if o.implicit_root { files || !bgrep_stdin_is_readable() }
        else { std::fs::metadata(std::ffi::OsStr::from_bytes(std_bytes_Bytes_view_of(root))).is_ok_and(|m| m.is_dir()) };
    if folder { helper(1, o.threads) }
}
/// Helper `i` starts numbers `2i` and `2i + 1`, so the main thread only starts one.
fn helper(i: u64, asked: u64) {
    if i > EARLY_HELPERS { return }
    // Without a helper the search still works, so a failure to start one is fine.
    let _ = std::thread::Builder::new().spawn(move || {
        // The first one also finds the number of processors, which the main thread will ask for.
        let n = bgrep_par_threads(asked);
        if i >= n { return }
        helper(2 * i, asked);
        helper(2 * i + 1, asked);
        own_files(None);
        // Has the memory for reading files ready.
        drop(std::hint::black_box(vec![1u8; bgrep_READ_BLOCK as usize]));
        let (tx, rx) = std::sync::mpsc::channel::<Job>();
        HELPERS.lock().unwrap().push(tx);
        if let Ok(job) = rx.recv() { job() }
    });
}

/// A directory or a few files take about 15 microseconds, starting a thread five to ten times that.
const WORK_PER_THREAD: u64 = 16;
const SHORT: std::time::Duration = std::time::Duration::from_micros(1000);

impl Crew {
    /// The work is known to be large, so every bit of it deserves a thread.
    pub fn hurry(&self) { self.hurry.store(true, Relaxed) }

    /// Starts another thread if there is more work than threads. Threads that haven't started count
    /// as idle ones, so that the others hand out work for them.
    pub fn grow(&self, live: &std_sync_Atomic<u64>, idle: &std_sync_Atomic<u32>) {
        let started = self.started.load(Relaxed);
        if started >= self.size || std_sync_Atomic_load(live, std_sync_Ordering::Relaxed) <= started { return }
        let helper = HELPERS.lock().unwrap().pop();
        let enough = helper.is_some() || std_sync_Atomic_load(live, std_sync_Ordering::Relaxed) >= started * WORK_PER_THREAD;
        if !enough && !self.hurry.load(Relaxed) && self.since.elapsed() < SHORT { return }
        if self.started.compare_exchange(started, started + 1, Relaxed, Relaxed).is_err() {
            HELPERS.lock().unwrap().extend(helper);
            return
        }
        *self.running.0.lock().unwrap() += 1;
        if started + 1 == self.size { ALL_STARTED.store(true, Relaxed) }
        // SAFETY: `run_crew` returns only after this thread is done with both.
        let (crew, idle) = unsafe { (&*(self as *const Crew), &*(idle as *const std_sync_Atomic<u32>)) };
        let work = move |early: bool| {
            if !early { own_files(None) }
            std_sync_Atomic_fetch_sub(idle, 1, std_sync_Ordering::AcqRel);
            (crew.work)(crew);
            // Notify while holding the lock: `crew` is gone as soon as `run_crew` sees zero.
            let mut n = crew.running.0.lock().unwrap();
            *n -= 1;
            if *n == 0 { crew.running.1.notify_one() }
        };
        match helper {
            Some(h) => { let _ = h.send(Box::new(move || work(true))); }
            None => { std::thread::spawn(move || work(false)); }
        }
    }
}

/// A file in a folder for such a search. If it is large and doesn't start with a match, the caller gets it back, to hand
/// the files after it to other threads and then search it with those that are free. Returns nothing if bgrep's way is needed.
pub fn early(dir: &std_os_DirFd, names: &std_bytes_Bytes, off: u64, len: u64, shown: &[u8], o: &bgrep_Options, e: &bgrep_Engine, mut fcfg: bgrep_WalkFileCfg,
             scratch: &mut std_bytes_Bytes, out: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Option<bgrep_WalkFileStep> {
    if !ON || o.search_zip || o.null_data || o.multiline || bgrep_late_nul_named(o, bgrep_PathOrigin::Walked) { return None }
    (fcfg.expect_reg, fcfg.trust_short) = (true, true);
    let fd = std_os_DirFd_open_file_at_in(dir, names, off, len).ok()?;
    let paint = bgrep_make_paint(shown, o, fcfg.color, fcfg.shape);
    std_bytes_Bytes_clear(scratch);
    let step = match first_piece(shown, o, e, fcfg, &fd, &paint, scratch, out, ctx) {
        Ok(Piece::Done(hit)) => Some(bgrep_WalkFileStep::Done { res: Ok(hit) }),
        Ok(Piece::Large(size)) => return Some(bgrep_WalkFileStep::Huge { fd, size, key: None, existing_pos: 0 }),
        Ok(Piece::Other) => None,
        Err(e) => Some(bgrep_WalkFileStep::Done { res: Err(match e.open() { FailV::std_os_Errno(e) => e.code, _ => std_os_EINVAL }) }),
    };
    std_os_close_quiet(fd);
    step
}

// The file system this thread has seen last, by its device number, and whether its files end where a read returns less.
thread_local! { static DEVICE: std::cell::Cell<Option<(u64, bool)>> = const { std::cell::Cell::new(None) } }
/// The device a folder is on. bgrep asks for the type of the file system in each folder. For that, ext4 adds up counters of
/// all processors, and threads that do so at the same time wait for each other: 10 us instead of 0.3.
#[inline]
pub fn device(dir: i32) -> Option<u64> {
    use std::os::{fd::FromRawFd, unix::fs::MetadataExt};
    if !ON { return None }
    // SAFETY: the folder stays open, as `file` is never dropped.
    let file = std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(dir) });
    file.metadata().ok().map(|m| m.dev())
}
#[inline]
pub fn known_device(dev: Option<u64>) -> Option<bool> { DEVICE.get().filter(|(d, _)| Some(*d) == dev).map(|(_, trusted)| trusted) }
#[inline]
pub fn learn_device(dev: Option<u64>, trusted: bool) -> bool { if let Some(d) = dev { DEVICE.set(Some((d, trusted))) } trusted }

/// Whether all threads of the crew have started. Until then, more work makes more of them start.
static ALL_STARTED: AtomicBool = AtomicBool::new(false);
/// Threads without work, apart from those that will find some in the queue. A thread takes a while to wake up, and if
/// it counts as idle until then, all others give it work, in ever smaller pieces.
#[inline]
pub fn idle<T>(idle: &std_sync_Atomic<u32>, queue: &std_sync_Channel<T>) -> u32 {
    let n = std_sync_Atomic_load(idle, std_sync_Ordering::Acquire);
    if n > 0 && ALL_STARTED.load(Relaxed) { n.saturating_sub(queue.2.load(Relaxed)) } else { n }
}

/// Whether bgrep's faster way to search a folder can be used. bgrep does so only to print lines in the simplest way, but
/// it also works for lists, counts, colors and `-o`, and with `Groups` for headings and context.
pub fn suits_fast_walk(o: &bgrep_Options) -> bool {
    ON && !(o.quiet || o.json || o.stats || o.passthru || o.multiline || matches!(o.mode, bgrep_Mode::Files))
}

/// The separators between the files' groups of lines, for headings and context. Each thread collects the output of several
/// files, and only knows when it prints them whether something came before.
pub struct Groups;
static PRINTED: AtomicBool = AtomicBool::new(false);
thread_local! { static STARTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; static ANY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
impl Groups {
    pub fn begin(ctx: &bgrep_Ctx) { PRINTED.store(ctx.printed_any, Relaxed); STARTS.set(false); ANY.set(false) }
    pub fn end(ctx: &mut bgrep_Ctx) { if ON { ctx.printed_any = PRINTED.load(Relaxed) } }
    /// After each file. `before` is how much output there was before it, and whether that has a group.
    pub fn file(before: (u64, bool), len: u64, ctx: &bgrep_Ctx) {
        if len > before.0 && !before.1 && ctx.printed_any { STARTS.set(true) }
        ANY.set(ctx.printed_any)
    }
    /// Whether what this thread prints now needs a separator before it. The caller has the lock for the output.
    pub fn next(o: &bgrep_Options) -> bool {
        let (starts, any) = (STARTS.take(), ANY.take());
        let before = if any { PRINTED.swap(true, Relaxed) } else { PRINTED.load(Relaxed) };
        ON && before && starts && (bgrep_use_heading(o) || matches!(bgrep_file_shape(o), bgrep_Shape::Context))
    }
}

pub enum Piece { Done(bgrep_FileHit), Large(u64), Other }
/// For searches that may stop early, such as `-l`. bgrep reads 64 KB at a time, and once more to see that the file has ended.
/// This reads 256 KB, as bgrep does for other searches. If that returns less, the file has ended (`expect_reg` and `trust_short`).
/// With a NUL byte in it, it matters which 64 KB it is in, so that is left to bgrep's way.
pub fn first_piece(shown: &[u8], o: &bgrep_Options, e: &bgrep_Engine, fcfg: bgrep_WalkFileCfg, fd: &std_os_Fd, paint: &bgrep_Paint,
                   scratch: &mut std_bytes_Bytes, out: &mut std_bytes_Bytes, ctx: &mut bgrep_Ctx) -> Result<Piece, Fail> {
    if !ON || o.null_data || o.multiline || bgrep_late_nul_named(o, bgrep_PathOrigin::Walked) { return Ok(Piece::Other) }
    // The memory for 256 KB is only taken when there is a file that needs it.
    let first = if std_bytes_Bytes_cap(scratch) < bgrep_CHUNK { bgrep_READ_BLOCK } else { bgrep_CHUNK };
    let mut got = std_bytes_Bytes_read_from_fd_upto(scratch, fd, first)?;
    if got == first && first < bgrep_CHUNK {
        std_bytes_Bytes_reserve(scratch, bgrep_CHUNK - got);
        got += std_bytes_Bytes_read_from_fd_upto(scratch, fd, bgrep_CHUNK - got)?;
    }
    let data = std_bytes_Bytes_view_of(scratch);
    if matches!(bgrep_resolve_head_encoding(o.encoding, data).0, bgrep_BomKind::None) && (o.text || bgrep_find_nul_range(data, 0, got) == got) {
        let ended = got < bgrep_CHUNK;
        let lines = if ended { got } else { bgrep_last_line_end(data, 0) };
        let mut st = crate::ordered::start(o);
        if lines > 0 { bgrep_stream_part(shown, o, e, &mut st, out, ctx, paint, fcfg.shape, &data[..lines as usize])? }
        if ended || st.matched_lines > 0 {
            return Ok(Piece::Done(bgrep_finish_stream_ok(shown, o, e, st, 0, out, ctx, paint, fcfg.shape, fcfg.sink_mode)?))
        }
        if !fcfg.allow_mmap {
            let size = std_os_regular_file_size(fd);
            if size >= crate::ordered::SHARED_MIN && crate::ordered::shares(o, fcfg.shape) { return Ok(Piece::Large(size)) }
        }
    }
    std_bytes_Bytes_clear(scratch);
    std_os_Fd_lseek(fd, 0, std_os_SEEK_SET)?;
    Ok(Piece::Other)
}

/// Where a batch of files is from, for giving some of them to another thread.
pub struct Share<'a> { root_id: u32, dir: &'a std_bytes_Bytes, rel_off: u32, follow: bool, since: Option<(std::time::Instant, u64)> }

impl<'a> Share<'a> {
    pub fn new(root_id: u32, dir: &'a std_bytes_Bytes, rel_off: u32, follow: bool) -> Self { Share { root_id, dir, rel_off, follow, since: None } }

    /// Gives half of the files `i + 1..end` to an idle thread, if there is one and they are likely to
    /// take longer than handing them over. Otherwise one thread would search a folder with
    /// several large files alone. Returns the new end.
    #[inline]
    pub fn files(&mut self, names: &std_bytes_Bytes, spans: &[walk_RawDirItem], i: u64, end: u64, pool: &bgrep_UnsortedPool, crew: Option<&Crew>) -> u64 {
        if !ON || end - i < 2 || idle(&pool.idle, &pool.ch) == 0 { return end }
        let now = std::time::Instant::now();
        let Some((start, first)) = self.since else { self.since = Some((now, i)); return end };
        let left = (end - i) as u128;
        if (now - start).as_nanos() * left < HAND_OVER_NS * (i - first) as u128 { return end }
        let mid = end - (end - i) / 2;
        let mut batch = std_Vec { items: vec![] };
        bgrep_split_unsorted_batches(self.root_id, self.dir, self.rel_off, self.follow, names, &spans[..end as usize], mid, end - mid, &mut batch);
        std_sync_Atomic_fetch_add(&pool.live, 1, std_sync_Ordering::AcqRel);
        if std_sync_Channel_send(&pool.ch, batch.items.pop().unwrap()).is_err() { std_sync_Atomic_fetch_sub(&pool.live, 1, std_sync_Ordering::AcqRel); }
        if let Some(crew) = crew { crew.grow(&pool.live, &pool.idle) }
        mid
    }
}
const HAND_OVER_NS: u128 = 100_000;

/// Adds a non-ASCII character to the text a match must contain. bgrep collects ASCII only, so
/// it has nothing to look for in a pattern such as `\w+\s+Холмс\s+\w+` and runs the regex engine
/// on every line. Text that ignores case stays ASCII only, as that search folds ASCII letters.
pub fn required_push_char(run: &mut std_Vec<regex_RequiredLiteral>, set: &regex_Set) -> bool {
    if !ON { return false }
    let Some(c) = regex_literal_scalar(set).filter(|c| *c >= 128) else { return false };
    let Some(c) = char::from_u32(c as u32) else { return false };
    let mut buf = [0u8; 4];
    let s = c.encode_utf8(&mut buf);
    let fits = |l: &regex_RequiredLiteral| !l.fold && l.text.len() + s.len() <= regex_LITERAL_LIMIT as usize;
    if run.items.is_empty() || !run.items.iter().all(fits) {
        return false;
    }
    for l in run.items.iter_mut() {
        rt::str_push(&mut l.text, s);
    }
    true
}

/// Whether an ASCII byte may follow the text collected so far (see `required_push_char`).
pub fn required_may_push(run: &std_Vec<regex_RequiredLiteral>, fold: bool) -> bool {
    !fold || run.items.iter().all(|l| l.text.is_ascii())
}

const WINDOW: usize = 4;

/// Four bytes in a row to look for in a word: the values each can have (several when case is
/// ignored), and how far from the start of the word they can be. That distance isn't fixed when
/// a letter before them has forms of different length: `д` is two bytes, its old form `ᲁ` three.
#[derive(Clone, Debug, PartialEq)]
pub struct Window { bytes: [Vec<u8>; WINDOW], min_off: usize, max_off: usize }

/// A guess of how rare the bytes of a letter are, for each byte.
fn rarity(forms: &[char]) -> Vec<u32> {
    let mut out: Vec<u32> = match forms[0].len_utf8() {
        1 => vec![255u32.saturating_sub(forms.iter().filter(|c| c.is_ascii()).map(|&c| regex_BYTE_FREQ[c as usize] as u32).max().unwrap())],
        // The first byte is nearly the same for a whole alphabet; the last one tells letters apart.
        n => (1..=n).map(|i| match i == n { false => 20, true if forms.len() == 1 && forms[0].is_uppercase() => 240, true => 180 }).collect(),
    };
    if forms.iter().any(|c| c.len_utf8() != forms[0].len_utf8()) {
        *out.last_mut().unwrap() /= 2;
    }
    out
}

/// The window of a word that is likely to be the rarest. `letters` has the forms of each letter.
fn window(letters: &[Vec<char>]) -> Option<Window> {
    let min = |l: &Vec<char>| l.iter().map(|c| c.len_utf8()).min().unwrap();
    let max = |l: &Vec<char>| l.iter().map(|c| c.len_utf8()).max().unwrap();
    let rare: Vec<Vec<u32>> = letters.iter().map(|l| rarity(l)).collect();
    let mut best: Option<(u32, usize)> = None;
    for s in 0..letters.len() {
        if letters[s..].iter().map(min).sum::<usize>() < WINDOW { break }
        let score = rare[s..].iter().flatten().take(WINDOW).sum::<u32>();
        if best.is_none_or(|b| score > b.0) { best = Some((score, s)) }
    }
    let (_, s) = best?;
    let mut w = Window { bytes: Default::default(), min_off: letters[..s].iter().map(min).sum(), max_off: letters[..s].iter().map(max).sum() };
    // Every way to write the letters from `s` on, as far as the window reaches.
    let mut texts = vec![String::new()];
    for l in &letters[s..] {
        if texts.iter().all(|t| t.len() >= WINDOW) { break }
        texts = texts.iter().flat_map(|t| l.iter().map(move |c| if t.len() < WINDOW { format!("{t}{c}") } else { t.clone() })).collect();
    }
    for t in &texts {
        for (i, set) in w.bytes.iter_mut().enumerate() {
            if !set.contains(&t.as_bytes()[i]) { set.push(t.as_bytes()[i]) }
        }
    }
    Some(w)
}

/// The window of a word when case is ignored.
pub fn fold_window(scalars: &std_Vec<u32>, folds: &[regex_ucd_Fold]) -> Option<Window> {
    let forms = |&c: &u32| bgrep_fold_class_members(c, folds).items.iter().map(|&c| char::from_u32(c)).collect::<Option<Vec<char>>>();
    window(&scalars.items.iter().map(forms).collect::<Option<Vec<_>>>()?)
}

/// Looks for up to eight words in one pass. For each word it compares the four bytes in a row
/// that are likely to be the rarest, wherever they are in the word. This is the table lookup of
/// Teddy (from Hyperscan, also used by ripgrep), which compares the first bytes of each word.
#[derive(Clone, Debug, PartialEq)]
pub struct Words { lo: [[u8; 16]; WINDOW], hi: [[u8; 16]; WINDOW], off: Vec<(usize, usize)>, max_off: usize }

impl Words {
    fn new<'a>(windows: impl Iterator<Item = Option<&'a Window>>) -> Option<Words> {
        let mut t = Words { lo: [[0; 16]; WINDOW], hi: [[0; 16]; WINDOW], off: Vec::new(), max_off: 0 };
        for (k, w) in windows.enumerate() {
            let w = w?;
            if k == 8 { return None }
            for (i, bytes) in w.bytes.iter().enumerate() {
                for &b in bytes {
                    t.lo[i][(b & 15) as usize] |= 1 << k;
                    t.hi[i][(b >> 4) as usize] |= 1 << k;
                }
            }
            t.off.push((w.min_off, w.max_off));
            t.max_off = t.max_off.max(w.max_off);
        }
        (t.off.len() >= 2).then_some(t)
    }

    /// For words that must match exactly. Only for text that isn't plain ASCII, where bgrep's
    /// own scanners do well.
    pub fn exact(needles: &std_Vec<std_Vec<u8>>, fold: bool) -> Option<Words> {
        let n = &needles.items;
        if !ON || fold || n.len() < 2 || n.len() > 8 || n.iter().any(|w| w.items.is_ascii()) {
            return None;
        }
        let windows: Vec<Option<Window>> = n.iter().map(|w| {
            window(&std::str::from_utf8(&w.items).ok()?.chars().map(|c| vec![c]).collect::<Vec<_>>())
        }).collect();
        Words::new(windows.iter().map(|w| w.as_ref()))
    }

    /// For words with case ignored. Building the tables isn't worth it for a small file.
    pub fn folded(needles: &[bgrep_FoldNeedle], data: &[u8]) -> Option<Words> {
        if !ON || data.len() < 4096 { return None }
        Words::new(needles.iter().map(|f| f.window.as_ref()))
    }

    /// The first match in `data[from..]`; of two that start at the same place, the word given
    /// first. `check(k, at)` returns the end of word `k` if it is at `at`.
    #[inline(always)]
    fn find(&self, data: &[u8], from: usize, check: impl Fn(usize, usize) -> Option<usize>) -> Option<bgrep_Submatch> {
        let mut best: Option<(usize, usize, usize)> = None;
        // Tries the words in `bits` with their four bytes at `p`; true when the search is over.
        let mut hit = |p: usize, mut bits: u8| -> bool {
            if best.is_some_and(|b| p > b.0 + self.max_off) { return true }
            while bits != 0 {
                let k = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let (near, far) = self.off[k];
                for at in p.saturating_sub(far).max(from)..(p + 1).saturating_sub(near) {
                    if best.is_some_and(|b| (b.0, b.1) <= (at, k)) { break }
                    if let Some(end) = check(k, at) { best = Some((at, k, end)) }
                }
            }
            false
        };
        let mut p = from;
        let mut over = false;
        #[cfg(target_feature = "avx2")]
        unsafe {
            use std::arch::x86_64::*;
            let table = |t: &[u8; 16]| _mm256_broadcastsi128_si256(_mm_loadu_si128(t.as_ptr().cast()));
            let lo = self.lo.each_ref().map(|t| table(t));
            let hi = self.hi.each_ref().map(|t| table(t));
            let low = _mm256_set1_epi8(15);
            let zero = _mm256_setzero_si256();
            let block = |p: usize| {
                let col = |i: usize| {
                    let v = _mm256_loadu_si256(data.as_ptr().add(p + i).cast());
                    let l = _mm256_shuffle_epi8(lo[i], _mm256_and_si256(v, low));
                    let h = _mm256_shuffle_epi8(hi[i], _mm256_and_si256(_mm256_srli_epi16::<4>(v), low));
                    _mm256_and_si256(l, h)
                };
                _mm256_and_si256(_mm256_and_si256(col(0), col(1)), _mm256_and_si256(col(2), col(3)))
            };
            // Each round reads data[p..p + 64 + WINDOW - 1].
            while !over && p + 64 + WINDOW - 1 <= data.len() {
                let (a, b) = (block(p), block(p + 32));
                let any = _mm256_or_si256(a, b);
                if _mm256_testz_si256(any, any) == 0 {
                    for (j, v) in [a, b].into_iter().enumerate() {
                        let mut words = [0u8; 32];
                        _mm256_storeu_si256(words.as_mut_ptr().cast(), v);
                        let mut m = !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(v, zero)) as u32);
                        while m != 0 && !over {
                            let i = m.trailing_zeros() as usize;
                            m &= m - 1;
                            over = hit(p + j * 32 + i, words[i]);
                        }
                    }
                }
                p += 64;
                // A match was found and no later place can hold an earlier one.
                over = over || hit(p, 0);
            }
        }
        while !over && p + WINDOW <= data.len() {
            let mut bits = 255;
            for i in 0..WINDOW {
                let b = data[p + i];
                bits &= self.lo[i][(b & 15) as usize] & self.hi[i][(b >> 4) as usize];
            }
            over = hit(p, bits);
            p += 1;
        }
        best.map(|(at, _, end)| bgrep_Submatch { start: at as u64, end: end as u64 })
    }

    #[inline(never)]
    pub fn find_exact(&self, data: &[u8], from: u64, needles: &std_Vec<std_Vec<u8>>, word: bool) -> Option<bgrep_Submatch> {
        self.find(data, from as usize, |k, at| {
            let w = &needles.items[k].items[..];
            let end = at + w.len();
            (data[at..].starts_with(w) && (!word || bgrep_word_ok(data, at as u64, end as u64))).then_some(end)
        })
    }

    #[inline(never)]
    pub fn find_folded(&self, data: &[u8], from: u64, needles: &[bgrep_FoldNeedle], word: bool) -> Option<bgrep_Submatch> {
        self.find(data, from as usize, |k, at| {
            let end = bgrep_uni_fold_end_at(data, at as u64, data.len() as u64, &needles[k].scalars.items[..]);
            (end != bgrep_NO_POS && (!word || bgrep_word_ok(data, at as u64, end))).then_some(end as usize)
        })
    }
}

/// One part of a pattern, for `Stream`: a character of a class; any number of them; one or none;
/// one of several sequences.
#[derive(Clone, Debug, PartialEq)]
enum Part { One(u8), Any(u8), Maybe(u8), Either(Vec<Vec<Part>>) }

/// The fewest characters that these parts match.
fn shortest(parts: &[Part]) -> usize {
    parts.iter().map(|p| match p {
        Part::One(_) => 1,
        Part::Any(_) | Part::Maybe(_) => 0,
        Part::Either(ways) => ways.iter().map(|w| shortest(w)).min().unwrap_or(0),
    }).sum()
}

/// The same as steps to follow. `Word` is a number in `Stream::words` and its length: the characters in
/// a row, put together. `Keep`, `Back` and `Or` save the places reached so far in a spare row, go
/// back to them, and add them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step { Word(u8, u8), Any(u8), Maybe(u8), Keep(u8), Back(u8), Or(u8) }

/// Which bytes a character of a class can start with, also as tables for `pshufb`: for every low
/// half of a byte, a bit for each high half.
#[derive(Clone, Debug, PartialEq)]
struct Class { starts: [u64; 4], low: [u8; 16], high: [u8; 16], pairs: Vec<Pair> }

/// For a first byte that has only some of its characters in the class: the second and third bytes that
/// those have, as bits and as a table for `pshufb`. There is no third for characters of two bytes.
#[derive(Clone, Debug, PartialEq)]
struct Pair { first: u8, next: Vec<(u64, [u8; 16])> }

/// A class with more first bytes like that counts them as in the class.
const MAX_PAIRS: usize = 4;

/// Finds the lines that may match a pattern made of character classes, such as `\w{5}\s+\w{5}`.
/// It follows 64 starting places at the same time: one bit for each character, and a step of the
/// pattern is a shift, or an addition whose carry runs through a class. The idea is from Parabix
/// (Cameron et al., "Bitwise Data Parallelism in Regular Expression Matching", 2014).
/// It only picks lines. The regex engine still decides, so finding too many is fine:
/// a character of three bytes counts as in the class if each of its bytes fits, one of four bytes
/// if the first does.
#[derive(Clone, Debug, PartialEq)]
pub struct Stream { classes: Vec<Class>, words: Vec<Vec<u8>>, steps: Vec<Step>, spare: usize }

const MAX_CLASSES: usize = 16;
const MAX_WORDS: usize = 24;
const MAX_STEPS: usize = 64;
const MAX_SPARE: usize = 8;
/// How many groups of 64 characters go through each step of the pattern before the next step.
const WORDS: usize = if cfg!(test) { 3 } else { 256 };

impl Stream {
    /// `lines` is false when a match can hold a line break, or lines end otherwise.
    pub fn new(p: &regex_Parsed, lines: bool) -> Option<Box<Stream>> {
        if !ON || !lines { return None }
        let mut b = Builder { p, classes: Vec::new(), run: Vec::new(), best: Vec::new(), left: 1000, broken: false };
        b.walk(p.root, 0);
        b.end_run();
        let mut s = Stream { classes: b.classes, words: Vec::new(), steps: Vec::new(), spare: 0 };
        // A shorter pattern finds more lines, not fewer, so it can stop where it gets too long.
        let mut used = 0;
        while used < b.best.len() {
            let len = word(&b.best[used..]).len().max(1);
            let steps = s.steps.len();
            if !s.add(&b.best[used..used + len], 0) {
                s.steps.truncate(steps);
                break;
            }
            used += len;
        }
        (shortest(&b.best[..used]) >= 2).then(|| Box::new(s))
    }

    /// Adds steps for these parts; false if that's too many. Spare rows from `spare` on are free.
    fn add(&mut self, parts: &[Part], spare: usize) -> bool {
        let mut i = 0;
        while i < parts.len() {
            match &parts[i] {
                Part::Any(c) => self.steps.push(Step::Any(*c)),
                Part::Maybe(c) => self.steps.push(Step::Maybe(*c)),
                Part::One(_) => {
                    let word = word(&parts[i..]);
                    i += word.len() - 1;
                    let len = word.len() as u8;
                    let at = self.words.iter().position(|w| *w == word).unwrap_or(self.words.len());
                    if at == MAX_WORDS { return false }
                    if at == self.words.len() { self.words.push(word) }
                    self.steps.push(Step::Word(at as u8, len));
                }
                Part::Either(ways) => {
                    if spare + 2 > MAX_SPARE { return false }
                    self.spare = self.spare.max(spare + 2);
                    let (start, ends) = (spare as u8, spare as u8 + 1);
                    self.steps.push(Step::Keep(start));
                    for (n, way) in ways.iter().enumerate() {
                        if n > 0 {
                            self.steps.push(Step::Keep(ends));
                            self.steps.push(Step::Back(start));
                        }
                        if !self.add(way, spare + 2) { return false }
                        if n > 0 { self.steps.push(Step::Or(ends)) }
                    }
                }
            }
            if self.steps.len() > MAX_STEPS { return false }
            i += 1;
        }
        true
    }

    pub fn scan<'a>(&'a self, data: &'a [u8]) -> Scan<'a> {
        let most = (data.len() / 64 + 2).min(WORDS);
        let row = || vec![0u64; most + 1];
        Scan {
            stream: self, data, most, next: 0, hits: 0, base: vec![0; most + 1], place: 0, end: 0,
            class: self.classes.iter().map(|_| row()).collect(), rest: [0; MAX_CLASSES], count: 0, rest_base: 0,
            ends: self.words.iter().map(|_| row()).collect(), at: row(), to: row(), spare: (0..self.spare).map(|_| row()).collect(), carry: [0; MAX_STEPS], ended: false,
        }
    }
}

/// The classes of the single characters that `parts` starts with.
fn word(parts: &[Part]) -> Vec<u8> {
    parts.iter().map_while(|p| match p { Part::One(c) => Some(*c), _ => None }).take(32).collect()
}

/// `broken` is set when something in the pattern can't be followed.
struct Builder<'a> { p: &'a regex_Parsed, classes: Vec<Class>, run: Vec<Part>, best: Vec<Part>, left: usize, broken: bool }

impl Builder<'_> {
    /// Keeps the longest part of the pattern without anything a `Stream` can't follow.
    fn end_run(&mut self) {
        self.broken = true;
        let mut run = std::mem::take(&mut self.run);
        // A match can start anywhere, so what may be left out at either end says nothing.
        while run.last().is_some_and(|p| shortest(std::slice::from_ref(p)) == 0) { run.pop(); }
        let first = run.iter().position(|p| shortest(std::slice::from_ref(p)) > 0).unwrap_or(run.len());
        run.drain(..first);
        if let [Part::One(a), Part::Any(b), ..] = run[..] {
            if a == b { run.remove(1); }
        }
        if shortest(&run) > shortest(&self.best) { self.best = run }
    }

    fn push(&mut self, p: Part) { self.run.push(p) }

    /// The parts of `id` on their own, or none if they can't be followed.
    fn way(&mut self, id: u64, depth: u64) -> Option<Vec<Part>> {
        let (run, best) = (std::mem::take(&mut self.run), std::mem::take(&mut self.best));
        let broken = std::mem::replace(&mut self.broken, false);
        self.walk(id, depth);
        let way = std::mem::replace(&mut self.run, run);
        self.best = best;
        (!std::mem::replace(&mut self.broken, broken)).then_some(way)
    }

    fn class(&mut self, set: u64) -> Option<u8> {
        let bytes = self.p.byte_mode || self.p.raw_bytes || self.p.raw_ill;
        let mut starts = [0u64; 4];
        let mut add = |b: u64| starts[b as usize / 64] |= 1 << (b % 64);
        for r in &self.p.sets[set as usize].ranges {
            if r.lo >= r.hi { continue }
            // A line break is never part of a match.
            (r.lo..r.hi.min(128)).filter(|&c| c != 10).for_each(&mut add);
            if r.hi <= 128 { continue }
            if bytes { return None }
            let (lo, hi) = (r.lo.max(128), r.hi - 1);
            for b in 0xc0..=0xffu64 {
                let (from, to) = match b {
                    0xc2..=0xdf => ((b & 31) << 6, (b & 31) << 6 | 63),
                    0xe0..=0xef => ((b & 15) << 12, (b & 15) << 12 | 0xfff),
                    0xf0..=0xf4 => ((b & 7) << 18, (b & 7) << 18 | 0x3ffff),
                    _ => (0, u64::MAX), // not valid UTF-8
                };
                if lo <= to && from <= hi { add(b) }
            }
        }
        let ranges = &self.p.sets[set as usize].ranges;
        let mut pairs: Vec<Pair> = Vec::new();
        for b in (0xc2..=0xefu64).filter(|b| starts[3] >> (b % 64) & 1 == 1) {
            // The bits after the first byte: 6 or 12 of them.
            let (from, bits) = if b < 0xe0 { ((b & 31) << 6, 6) } else { ((b & 15) << 12, 12) };
            let (mut second, mut third) = (0u64, 0u64);
            for r in ranges {
                for c in r.lo.max(from)..r.hi.min(from + (1 << bits)) {
                    second |= 1 << (c >> (bits - 6) & 63);
                    third |= 1 << (c & 63);
                }
            }
            let next = if bits == 6 { vec![second] } else { vec![second, third] };
            if next.iter().all(|&n| n == !0) { continue }
            let table = |n: u64| (0..64).filter(|i| n >> i & 1 == 1).fold([0u8; 16], |mut t, i| { t[i & 15] |= 1 << (i >> 4); t });
            pairs.push(Pair { first: b as u8, next: next.into_iter().map(|n| (n, table(n))).collect() });
        }
        if pairs.len() > MAX_PAIRS { pairs.clear() }
        for p in &pairs { starts[3] &= !(1 << (p.first % 64)) }
        if let Some(i) = self.classes.iter().position(|c| c.starts == starts && c.pairs == pairs) { return Some(i as u8) }
        if self.classes.len() == MAX_CLASSES { return None }
        let mut c = Class { starts, low: [0; 16], high: [0; 16], pairs };
        for b in (0..256usize).filter(|b| starts[b / 64] >> (b % 64) & 1 == 1) {
            let half = if b < 128 { &mut c.low } else { &mut c.high };
            half[b & 15] |= 1 << (b >> 4 & 7);
        }
        self.classes.push(c);
        Some(self.classes.len() as u8 - 1)
    }

    fn walk(&mut self, id: u64, depth: u64) {
        if self.left == 0 || depth > regex_PAT_DEPTH { return self.end_run() }
        self.left -= 1;
        let p = self.p;
        match &p.parts[id as usize] {
            regex_Part::Nothing | regex_Part::AtStart | regex_Part::AtEnd | regex_Part::LineStart { .. }
            | regex_Part::LineEnd { .. } | regex_Part::WordBound { .. } | regex_Part::Not { .. } => {}
            regex_Part::Sym { set } => match self.class(*set) {
                Some(c) => self.push(Part::One(c)),
                None => self.end_run(),
            },
            regex_Part::Series { kids } => kids.iter().for_each(|&k| self.walk(k, depth + 1)),
            regex_Part::Capture { body, .. } => self.walk(*body, depth + 1),
            regex_Part::Repeat { body, min, max, .. } => {
                let class = match &p.parts[*body as usize] {
                    regex_Part::Sym { set } => self.class(*set),
                    _ => None,
                };
                for _ in 0..*min {
                    if self.left == 0 { return self.end_run() }
                    self.walk(*body, depth + 1);
                }
                match class {
                    _ if max == min => {}
                    Some(c) if *max == *min + 1 => self.push(Part::Maybe(c)),
                    Some(c) => self.push(Part::Any(c)),
                    None if *max - *min <= 3 => match self.way(*body, depth + 1) {
                        Some(way) => (*min..*max).for_each(|_| self.push(Part::Either(vec![way.clone(), Vec::new()]))),
                        None => self.end_run(),
                    },
                    None => self.end_run(),
                }
            }
            regex_Part::Choice { kids } => {
                match kids.iter().map(|&k| self.way(k, depth + 1)).collect::<Option<Vec<_>>>() {
                    Some(ways) if !ways.is_empty() => self.push(Part::Either(ways)),
                    _ => self.end_run(),
                }
            }
            _ => self.end_run(),
        }
    }
}

/// Rows hold one bit for each character. Row[0] is the last word of the row before.
pub struct Scan<'a> {
    stream: &'a Stream,
    data: &'a [u8],
    most: usize,
    /// The next byte to read, and the number of lines picked.
    next: usize,
    hits: u64,
    class: Vec<Vec<u64>>,
    ends: Vec<Vec<u64>>,
    at: Vec<u64>,
    to: Vec<u64>,
    spare: Vec<Vec<u64>>,
    carry: [u64; MAX_STEPS],
    /// The byte where each word of a row starts, the word of `at` to look at next, and where it ends.
    base: Vec<usize>,
    place: usize,
    end: usize,
    /// Characters read but not yet in a row: their classes, how many, and the byte where they start.
    rest: [u64; MAX_CLASSES],
    count: u32,
    rest_base: usize,
    /// Whether the characters after the last one are in a row: a match can end just before them.
    ended: bool,
}

/// The bits `n` places up, with those that come from the word before. `n` is 1 to 63.
#[inline(always)]
fn up(w: &[u64], n: u32) -> u64 { w[1].wrapping_shl(n) | w[0].wrapping_shr(64 - n) }

impl Scan<'_> {
    /// A place in the next line, from `from` on, that may match; or the end of the data.
    #[inline(never)]
    pub fn line(&mut self, from: u64) -> u64 {
        loop {
            while self.place < self.end {
                let found = &mut self.at[self.place];
                if *found == 0 {
                    self.place += 1;
                    continue;
                }
                let n = found.trailing_zeros();
                *found &= *found - 1;
                // The match ends before this character, so the one before is in the line.
                let at = (self.byte_of(self.base[self.place], n) as u64).saturating_sub(1);
                if at >= from {
                    self.hits += 1;
                    return at;
                }
            }
            if self.ended { return self.data.len() as u64 }
            let n = self.read();
            self.follow(n);
            (self.place, self.end) = (1, n + 1);
        }
    }

    /// Whether so many lines are picked that it's faster to run the regex engine on all of them.
    pub fn useless(&self) -> bool { self.hits >= 64 && self.next < self.hits as usize * 80 }

    /// The byte where the character `n` after the one at `base` starts.
    fn byte_of(&self, base: usize, n: u32) -> usize {
        let mut starts = self.data[base..].iter().enumerate().filter(|(_, b)| **b & 0xc0 != 0x80);
        starts.nth(n as usize).map_or(self.data.len(), |(i, _)| base + i)
    }

    /// Fills the class rows. Returns the number of words in them.
    #[inline(never)]
    fn read(&mut self) -> usize {
        let mut n = 0;
        let mut padded = [b'\n'; 64];
        while n < self.most && self.next < self.data.len() {
            let at = self.next;
            self.next += 64;
            let block: &[u8; 64] = match self.data.get(at..at + 64) {
                Some(d) => d.try_into().unwrap(),
                None => {
                    padded[..self.data.len() - at].copy_from_slice(&self.data[at..]);
                    &padded
                }
            };
            let mut class = [0u64; MAX_CLASSES];
            let inner = classify(block, &self.stream.classes, &mut class);
            if inner == 0 && self.count == 0 {
                n += 1;
                self.base[n] = at;
                for (row, c) in self.class.iter_mut().zip(&class) { row[n] = *c }
                self.rest_base = at + 64;
                continue;
            }
            // Keep one bit for each character.
            let first = !inner;
            let (have, new) = (self.count, first.count_ones());
            if inner != 0 {
                for c in &mut class[..self.stream.classes.len()] { *c = squeeze(*c, first) }
            }
            if have + new < 64 {
                for (rest, c) in self.rest.iter_mut().zip(&class) { *rest |= c << have }
                self.count += new;
                continue;
            }
            n += 1;
            self.base[n] = self.rest_base;
            let used = 64 - have;
            for ((row, rest), c) in self.class.iter_mut().zip(&mut self.rest).zip(&class) {
                row[n] = *rest | c << have;
                *rest = if used == 64 { 0 } else { c >> used };
            }
            self.count = have + new - 64;
            self.rest_base = if self.count == 0 { at + 64 } else { at + nth_bit(first, used) as usize };
        }
        if n < self.most {
            self.ended = true;
            n += 1;
            self.base[n] = self.rest_base;
            for (row, rest) in self.class.iter_mut().zip(&mut self.rest) { row[n] = std::mem::take(rest) }
            self.count = 0;
        }
        n
    }

    /// Follows the pattern through `n` words, one step at a time. A bit in `at` means that the
    /// steps so far can match up to there, without that character.
    #[inline(never)]
    fn follow(&mut self, n: usize) {
        for (word, ends) in self.stream.words.iter().zip(&mut self.ends) {
            for (k, &c) in word.iter().rev().enumerate() {
                let class = &self.class[c as usize][..=n];
                if k == 0 {
                    ends[1..=n].copy_from_slice(&class[1..]);
                } else {
                    for (e, c) in ends[1..=n].iter_mut().zip(class.windows(2)) { *e &= up(c, k as u32) }
                }
            }
        }
        self.at[1..=n].fill(!0);
        for (step, carry) in self.stream.steps.iter().zip(&mut self.carry) {
            match *step {
                Step::Word(w, len) => {
                    self.at[0] = *carry;
                    *carry = self.at[n];
                    let rows = self.to[1..=n].iter_mut().zip(self.at[..=n].windows(2)).zip(self.ends[w as usize][..=n].windows(2));
                    rows.for_each(|((to, at), e)| *to = up(at, len as u32) & up(e, 1));
                    std::mem::swap(&mut self.at, &mut self.to);
                }
                Step::Keep(s) => self.spare[s as usize][1..=n].copy_from_slice(&self.at[1..=n]),
                Step::Back(s) => self.at[1..=n].copy_from_slice(&self.spare[s as usize][1..=n]),
                Step::Or(s) => self.at[1..=n].iter_mut().zip(&self.spare[s as usize][1..=n]).for_each(|(a, b)| *a |= b),
                Step::Any(c) => {
                    let mut add = *carry != 0;
                    for (at, &run) in self.at[1..=n].iter_mut().zip(&self.class[c as usize][1..=n]) {
                        let (a, x) = (*at & run).overflowing_add(run);
                        let (a, y) = a.overflowing_add(add as u64);
                        add = x | y;
                        *at |= a ^ run;
                    }
                    *carry = add as u64;
                }
                Step::Maybe(c) => {
                    let mut before = *carry;
                    for (at, &class) in self.at[1..=n].iter_mut().zip(&self.class[c as usize][1..=n]) {
                        let one = *at & class;
                        *at |= one << 1 | before >> 63;
                        before = one;
                    }
                    *carry = before;
                }
            }
        }
        for row in self.class.iter_mut().chain(&mut self.ends) { row[0] = row[n] }
    }
}

/// The bits of `x` where `keep` is set, next to each other.
#[inline(always)]
fn squeeze(x: u64, keep: u64) -> u64 {
    #[cfg(target_feature = "bmi2")]
    return unsafe { std::arch::x86_64::_pext_u64(x, keep) };
    #[allow(unreachable_code)]
    {
        let (mut out, mut n, mut k) = (0, 0, keep);
        while k != 0 {
            out |= (x >> k.trailing_zeros() & 1) << n;
            n += 1;
            k &= k - 1;
        }
        out
    }
}

/// The place of set bit number `n`.
#[inline(always)]
fn nth_bit(mut x: u64, n: u32) -> u32 {
    #[cfg(target_feature = "bmi2")]
    return unsafe { std::arch::x86_64::_pdep_u64(1 << n, x) }.trailing_zeros();
    #[allow(unreachable_code)]
    {
        for _ in 0..n { x &= x - 1 }
        x.trailing_zeros()
    }
}

/// Sets a bit in `out` for every byte that can start a character of each class. Returns the
/// bytes that are not the first of their character.
#[inline(always)]
fn classify(d: &[u8; 64], classes: &[Class], out: &mut [u64; MAX_CLASSES]) -> u64 {
    #[cfg(target_feature = "avx2")]
    unsafe {
        use std::arch::x86_64::*;
        let table = |t: &[u8; 16]| _mm256_broadcastsi128_si256(_mm_loadu_si128(t.as_ptr().cast()));
        let bit = table(&[1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128]);
        let mut inner = 0;
        for half in 0..2 {
            let v = _mm256_loadu_si256(d.as_ptr().add(half * 32).cast());
            let flipped = _mm256_xor_si256(v, _mm256_set1_epi8(-128));
            let bit = _mm256_shuffle_epi8(bit, _mm256_and_si256(_mm256_srli_epi16::<4>(v), _mm256_set1_epi8(15)));
            for (c, out) in classes.iter().zip(&mut *out) {
                // `pshufb` gives 0 where the top bit is set, so each table answers for its own half.
                let has = _mm256_or_si256(_mm256_shuffle_epi8(table(&c.low), v), _mm256_shuffle_epi8(table(&c.high), flipped));
                let m = _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_and_si256(has, bit), bit)) as u32;
                *out |= (m as u64) << (half * 32);
            }
            let m = _mm256_movemask_epi8(_mm256_cmpgt_epi8(_mm256_set1_epi8(-64), v)) as u32;
            inner |= (m as u64) << (half * 32);
        }
        // A character can also start in the last byte.
        if inner != 0 || d[63] >= 0xc0 {
            for (c, out) in classes.iter().zip(&mut *out) {
                for p in &c.pairs {
                    let v = [0, 32].map(|at| _mm256_loadu_si256(d.as_ptr().add(at).cast()));
                    let bits = |m: [__m256i; 2]| _mm256_movemask_epi8(m[0]) as u32 as u64 | (_mm256_movemask_epi8(m[1]) as u32 as u64) << 32;
                    let mut starts = bits(v.map(|v| _mm256_cmpeq_epi8(v, _mm256_set1_epi8(p.first as i8))));
                    if starts == 0 { continue }
                    for (n, (_, high)) in p.next.iter().enumerate() {
                        let fits = bits(v.map(|v| {
                            let flipped = _mm256_xor_si256(v, _mm256_set1_epi8(-128));
                            let bit = _mm256_shuffle_epi8(bit, _mm256_and_si256(_mm256_srli_epi16::<4>(v), _mm256_set1_epi8(15)));
                            _mm256_cmpeq_epi8(_mm256_and_si256(_mm256_shuffle_epi8(table(high), flipped), bit), bit)
                        }));
                        // Bytes after the last one here aren't known, so they fit.
                        starts &= !(!fits >> (n + 1));
                    }
                    *out |= starts;
                }
            }
        }
        return inner;
    }
    #[allow(unreachable_code)]
    {
        let mut inner = 0;
        for (i, &b) in d.iter().enumerate() {
            for (c, out) in classes.iter().zip(&mut *out) {
                *out |= (c.starts[b as usize / 64] >> (b % 64) & 1) << i;
                for p in c.pairs.iter().filter(|p| p.first == b) {
                    let fits = |(n, next): (usize, &(u64, [u8; 16]))| d.get(i + n + 1).is_none_or(|b| b & 0xc0 == 0x80 && next.0 >> (b & 63) & 1 == 1);
                    *out |= (p.next.iter().enumerate().all(fits) as u64) << i;
                }
            }
            inner |= ((b & 0xc0 == 0x80) as u64) << i;
        }
        inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares the scanner with trying every word at every place.
    #[test]
    fn same_as_trying_every_place() {
        let letters: Vec<char> = "дДᲁоОᲂсСшШ sSſ.".chars().collect();
        let mut seed = 7u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let (mut found, mut tables) = (0, 0);
        for round in 0..3000 {
            let mut text = |min: usize, n: usize| (0..min + next(n)).map(|_| letters[next(letters.len())]).collect::<String>();
            let words: Vec<String> = (0..2 + round % 7).map(|_| text(3, 3)).collect();
            let mut data = text(0, 200);
            if round % 2 == 0 { data += &words[round % words.len()] }
            data += &text(0, 90);
            let data = data.as_bytes();
            let from = next(20).min(data.len());

            let needles = std_Vec { items: words.iter().map(|w| std_Vec { items: w.as_bytes().to_vec() }).collect() };
            let folded: Vec<bgrep_FoldNeedle> = words.iter().map(|w| bgrep_build_fold_needle(w.as_bytes()).unwrap()).collect();
            let first = |end: &dyn Fn(usize, usize) -> u64| {
                (from..data.len()).find_map(|at| (0..words.len()).find_map(|k| {
                    let end = end(k, at);
                    (end != bgrep_NO_POS).then_some(bgrep_Submatch { start: at as u64, end })
                }))
            };
            if let Some(w) = Words::exact(&needles, false) {
                let want = first(&|k, at| if data[at..].starts_with(words[k].as_bytes()) { (at + words[k].len()) as u64 } else { bgrep_NO_POS });
                assert_eq!(w.find_exact(data, from as u64, &needles, false), want, "{words:?}");
                tables += 1;
            }
            if let Some(w) = Words::new(folded.iter().map(|f| f.window.as_ref())) {
                let want = first(&|k, at| bgrep_uni_fold_end_at(data, at as u64, data.len() as u64, &folded[k].scalars.items[..]));
                assert_eq!(w.find_folded(data, from as u64, &folded, false), want, "{words:?}");
                tables += 1;
                found += want.is_some() as usize;
            }
        }
        assert!(tables > 2000 && found > 500, "{tables} {found}");
    }

    /// Every line that the regex engine matches must be picked, wherever it is in a group of 64
    /// characters or in a row of groups.
    #[test]
    fn picks_every_matching_line() {
        let mut seed = 99u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let classes = [r"\w", r"\s", r"\d", r"[^a]", "[a-c1]", "[а-я]", "a", "b", " ", "я", ".", r"\S", r"\W", "[é😀]", "[аея]", "[^я]", "[日本]", "[^本]"];
        let counts = ["", "", "", "+", "+", "*", "?", "?", "{2,3}", "{2}", "{5}", "{3,}", "{1,3}", "{40}", "{64}", "{70}"];
        let texts = ["ab1 ", "abc ", "я1a ", "é😀a ", "日本語a", "a "];
        let (mut streams, mut lines, mut matches, mut skipped) = (0, 0, 0, 0);
        for round in 0..6000 {
            let part = |next: &mut dyn FnMut(usize) -> usize| format!("{}{}", classes[next(classes.len())], counts[next(counts.len())]);
            let pattern: String = (0..1 + next(6)).map(|_| match next(8) {
                0 => format!("({}|{}{})", part(&mut next), part(&mut next), part(&mut next)),
                1 => format!("({}{}){}", part(&mut next), part(&mut next), ["", "?", "{2}", "{1,3}", "+"][next(5)]),
                2 => format!("({}|({}|{})?{}|)", part(&mut next), part(&mut next), part(&mut next), part(&mut next)),
                _ => part(&mut next),
            }).collect();
            let Ok(parsed) = bgrep_parse_engine(&pattern, false) else { panic!("{pattern}") };
            let Some(stream) = Stream::new(&parsed, true) else { continue };
            streams += 1;
            let options = regex_CompileOptions { unicode: true, ucp: false, word: false, budget: regex_BudgetMode::Runtime, longest: false, dialect: regex_Dialect::Default };
            let Ok(engine) = regex_Matcher_from_parsed(&parsed, options) else { panic!("{pattern}") };
            let letters: Vec<char> = texts[next(texts.len())].chars().collect();
            let mut data = String::new();
            let size = if round % 20 == 0 { 40_000 } else { next(1500) };
            while data.len() < size {
                for _ in 0..next(12) {
                    let c = letters[next(letters.len())];
                    let n = [1, 1, 2, 3, 5, 40, 64, 130][next(8)];
                    data.extend(std::iter::repeat_n(c, n));
                }
                data.push('\n');
            }
            let mut data = data.into_bytes();
            if round % 5 == 0 && !data.is_empty() {
                for _ in 0..5 { let at = next(data.len()); data[at] = [0xff, 0xd0, 0x80, 0xe2][next(4)] }
            }
            let mut scan = stream.scan(&data);
            let mut at = 0;
            let mut pick = scan.line(0) as usize;
            for line in data.split_inclusive(|b| *b == b'\n') {
                let end = at + line.len();
                let text = line.strip_suffix(b"\n").unwrap_or(line);
                let is_match = regex_is_match_bytes(&engine, text);
                let picked = pick < end;
                assert!(!is_match || picked, "{pattern} doesn't pick {:?} at {at}", String::from_utf8_lossy(text));
                lines += 1;
                matches += is_match as usize;
                skipped += !picked as usize;
                if picked {
                    assert!(pick >= at);
                    pick = scan.line(end as u64) as usize;
                }
                at = end;
            }
        }
        assert!(streams > 1500 && matches > 2000 && skipped > 2000, "{streams} {lines} {matches} {skipped}");
        println!("{streams} patterns, {lines} lines, {matches} matches, {skipped} skipped");
    }

    /// A match at every distance from the borders between groups and rows, after text of
    /// one and of two bytes for each character.
    #[test]
    fn picks_a_match_at_every_place() {
        let cases = [
            (r"a{2}b?c", "aabc"), (r"a{2}b?c", "aac"), (r"a[bc]?d?a{2}", "abdaa"), (r"a\d+b{2}", "a123456bb"),
            (r"\w{3}\s+\w{3}", "abc   déf"), (r"a[日月]{2}b", "a日月b"), (r"a—?b—?c", "a—b—c"), (r"[a-f]{40}x", "abcdefabcdabcdefabcdabcdefabcdabcdefabcdx"),
            (r"a😀+b?a{2}", "a😀😀😀baa"), (r"a\d*b\d*c", "a12b34c"), (r"a\d*b\d*c", "abc"), (r"(ab|c)d(e|fg|)ab", "cdfgab"), (r"(ab|c)d(e|fg|)ab", "abdab"), (r"(a|b(c|dd))x{2}(yz)?q", "bddxxyzq"), (r"(a|b(c|dd))x{2}(yz)?q", "axxq"), (r"(\d+|\w{3}) ab(,c){1,3}", "123 ab,c,c"), (r"[аеиоу]{3}", "аиу"), (r"[一二三四五六七八九十]{3}", "二九四"), (r"[ァ-ヶ]{2}[日本]", "ンカ本"), (r"a[😀]b", "a😀b"), (r"[а-я]{4}", "ндст"), (r"[^я]б[жы]", "абы"), (r"[α-ω]+\s[é]a", "αβψω éa"),
        ];
        for (pattern, text) in cases {
            let Ok(parsed) = bgrep_parse_engine(pattern, false) else { panic!("{pattern}") };
            let stream = Stream::new(&parsed, true).unwrap();
            for fill in ["-", "ж"] {
                for n in 0..500 {
                    let data = format!("{}{text}-\n-", fill.repeat(n));
                    let at = stream.scan(data.as_bytes()).line(0) as usize;
                    assert!(at < data.len() - 2, "{pattern} after {n} times {fill}");
                }
            }
        }
    }
}
