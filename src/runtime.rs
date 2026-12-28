//! What Blood's own runtime provides, on top of Rust's std: locks, atomics, channels, worker threads.
#![allow(non_camel_case_types, non_snake_case)]
use crate::rt::Str;
use crate::generated::*;
use std::sync::atomic as at;
use std::collections::VecDeque;

// ---- atomics
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum std_sync_Ordering { Relaxed, Acquire, Release, AcqRel, SeqCst }
fn ord(o: std_sync_Ordering) -> at::Ordering { match o { std_sync_Ordering::Relaxed => at::Ordering::Relaxed, std_sync_Ordering::Acquire => at::Ordering::Acquire, std_sync_Ordering::Release => at::Ordering::Release, std_sync_Ordering::AcqRel => at::Ordering::AcqRel, std_sync_Ordering::SeqCst => at::Ordering::SeqCst } }
pub trait Cell: Copy { type A: Sync + Send; fn new(self) -> Self::A; fn load(a: &Self::A, o: at::Ordering) -> Self; fn store(a: &Self::A, v: Self, o: at::Ordering); fn add(a: &Self::A, v: Self, o: at::Ordering) -> Self; fn sub(a: &Self::A, v: Self, o: at::Ordering) -> Self; }
macro_rules! cells { ($($t:ty, $a:ty;)*) => { $(impl Cell for $t { type A = $a;
    fn new(self) -> $a { <$a>::new(self) } #[inline] fn load(a: &$a, o: at::Ordering) -> $t { a.load(o) } #[inline] fn store(a: &$a, v: $t, o: at::Ordering) { a.store(v, o) }
    #[inline] fn add(a: &$a, v: $t, o: at::Ordering) -> $t { a.fetch_add(v, o) } #[inline] fn sub(a: &$a, v: $t, o: at::Ordering) -> $t { a.fetch_sub(v, o) } })* } }
cells! { u8, at::AtomicU8; u32, at::AtomicU32; u64, at::AtomicU64; i32, at::AtomicI32; i64, at::AtomicI64; }
impl Cell for bool { type A = at::AtomicBool;
    fn new(self) -> at::AtomicBool { at::AtomicBool::new(self) } fn load(a: &at::AtomicBool, o: at::Ordering) -> bool { a.load(o) } fn store(a: &at::AtomicBool, v: bool, o: at::Ordering) { a.store(v, o) }
    fn add(_: &at::AtomicBool, _: bool, _: at::Ordering) -> bool { unreachable!() } fn sub(_: &at::AtomicBool, _: bool, _: at::Ordering) -> bool { unreachable!() } }
pub struct std_sync_Atomic<T: Cell>(pub T::A);
pub fn std_sync_Atomic_new<T: Cell>(v: T) -> std_sync_Atomic<T> { std_sync_Atomic(v.new()) }
#[inline] pub fn std_sync_Atomic_load<T: Cell>(a: &std_sync_Atomic<T>, o: std_sync_Ordering) -> T { T::load(&a.0, ord(o)) }
#[inline] pub fn std_sync_Atomic_store<T: Cell>(a: &std_sync_Atomic<T>, v: T, o: std_sync_Ordering) { T::store(&a.0, v, ord(o)) }
#[inline] pub fn std_sync_Atomic_fetch_add<T: Cell>(a: &std_sync_Atomic<T>, v: T, o: std_sync_Ordering) -> T { T::add(&a.0, v, ord(o)) }
#[inline] pub fn std_sync_Atomic_fetch_sub<T: Cell>(a: &std_sync_Atomic<T>, v: T, o: std_sync_Ordering) -> T { T::sub(&a.0, v, ord(o)) }
pub fn std_sync_Atomic_into_inner<T: Cell>(a: std_sync_Atomic<T>) -> T { T::load(&a.0, at::Ordering::SeqCst) }

// ---- mutex
pub struct std_sync_Mutex<T>(std::sync::Mutex<T>);
pub fn std_sync_Mutex_new<T>(v: T) -> std_sync_Mutex<T> { std_sync_Mutex(std::sync::Mutex::new(v)) }
pub fn std_sync_Mutex_into_inner<T>(m: std_sync_Mutex<T>) -> T { m.0.into_inner().unwrap() }
pub fn std_sync_Mutex_with<T, R>(m: &std_sync_Mutex<T>, body: impl FnOnce(&mut T) -> Result<R, Fail>) -> Result<R, Fail> { body(&mut m.0.lock().unwrap()) }

// ---- unbounded channel
struct Chan<T> { q: VecDeque<T>, closed: bool }
/// The last field is the number of items that wait, and is only a hint.
pub struct std_sync_Channel<T>(std::sync::Mutex<Chan<T>>, std::sync::Condvar, pub std::sync::atomic::AtomicU32);
#[derive(Clone, Debug, PartialEq)] pub enum std_sync_SendError<T> { Full { item: T }, Closed { item: T } }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct std_sync_ChannelClosed {}
pub fn std_sync_Channel_unbounded<T>() -> std_sync_Channel<T> { std_sync_Channel(std::sync::Mutex::new(Chan { q: VecDeque::new(), closed: false }), std::sync::Condvar::new(), std::sync::atomic::AtomicU32::new(0)) }
pub fn std_sync_Channel_send<T>(c: &std_sync_Channel<T>, item: T) -> Result<(), std_sync_SendError<T>> {
    let mut g = c.0.lock().unwrap();
    if g.closed { return Err(std_sync_SendError::Closed { item }); }
    g.q.push_back(item); c.2.store(g.q.len() as u32, at::Ordering::Relaxed); drop(g); c.1.notify_one(); Ok(())
}
pub fn std_sync_Channel_close<T>(c: &std_sync_Channel<T>) { c.0.lock().unwrap().closed = true; c.1.notify_all() }
/// Queued items are still delivered after `close`; then it fails.
pub fn std_sync_Channel_recv<T>(c: &std_sync_Channel<T>) -> Result<T, Fail> {
    let mut g = c.0.lock().unwrap();
    loop {
        if let Some(v) = g.q.pop_front() { c.2.store(g.q.len() as u32, at::Ordering::Relaxed); return Ok(v); }
        if g.closed { return Err(Fail::std_sync_ChannelClosed(std_sync_ChannelClosed {})); }
        g = c.1.wait(g).unwrap();
    }
}
pub fn std_sync_Channel_into_vec<T>(c: std_sync_Channel<T>) -> std_Vec<T> { std_Vec { items: c.0.into_inner().unwrap().q.into() } }

// ---- workers: worker 0 runs on the calling thread, results come back in index order
/// One flag per scope. Blood's token is Copy, so the flag lives for the rest of the process.
#[derive(Clone, Copy, Debug)] pub struct std_tasks_CancelToken(&'static at::AtomicBool);
impl PartialEq for std_tasks_CancelToken { fn eq(&self, o: &Self) -> bool { std::ptr::eq(self.0, o.0) } }
pub fn std_tasks_scope_token() -> std_tasks_CancelToken { std_tasks_CancelToken(Box::leak(Box::new(at::AtomicBool::new(false)))) }
pub fn std_tasks_CancelToken_is_cancelled(t: std_tasks_CancelToken) -> bool { t.0.load(at::Ordering::Acquire) }
pub fn std_tasks_CancelToken_cancel(t: std_tasks_CancelToken) { t.0.store(true, at::Ordering::Release) }
/// Threads outlive the call and are reused, as Blood's pool does. A call never waits for a free
/// thread: it starts a new one when none is idle, so nested calls cannot deadlock.
type Job = Box<dyn FnOnce() + Send>;
static IDLE: std::sync::Mutex<Vec<std::sync::mpsc::Sender<Job>>> = std::sync::Mutex::new(Vec::new());
fn on_pool(job: Job) {
    // Shares this thread's open files, as an idle thread wouldn't: a new thread gets those of its creator.
    if crate::faster::has_own_files() { std::thread::spawn(move || { crate::faster::inherit_own_files(); job() }); return }
    let idle = IDLE.lock().unwrap().pop();
    let tx = idle.unwrap_or_else(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Job>();
        let me = tx.clone();
        std::thread::spawn(move || for job in rx { job(); if crate::faster::has_own_files() { break } IDLE.lock().unwrap().push(me.clone()) });
        tx
    });
    tx.send(job).unwrap()
}
pub fn std_tasks_run_workers<T: Send>(n: u64, f: impl Fn(u64) -> T + Sync) -> std_Vec<T> {
    if n == 0 { return std_Vec { items: vec![] }; }
    let left = (std::sync::Mutex::new(n - 1), std::sync::Condvar::new());
    let slots: Vec<std::sync::Mutex<Option<T>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();
    for i in 1..n {
        let (f, slots, left) = (&f, &slots, &left);
        let job: Box<dyn FnOnce() + Send + '_> = Box::new(move || {
            let r = f(i);
            *slots[i as usize].lock().unwrap() = Some(r);
            // Notify while holding the lock: `left` is gone as soon as the caller sees zero.
            let mut g = left.0.lock().unwrap(); *g -= 1; if *g == 0 { left.1.notify_one() }
        });
        // SAFETY: this function does not return until every job has finished, and a panic aborts the
        // process, so the borrows inside the job outlive it.
        on_pool(unsafe { std::mem::transmute::<Box<dyn FnOnce() + Send + '_>, Job>(job) });
    }
    let first = f(0);
    let mut g = left.0.lock().unwrap(); while *g > 0 { g = left.1.wait(g).unwrap() } drop(g);
    *slots[0].lock().unwrap() = Some(first);
    std_Vec { items: slots.into_iter().map(|s| s.into_inner().unwrap().unwrap()).collect() }
}
pub fn std_tasks_parallel_for(n: u64, f: impl Fn(u64) + Sync) { std_tasks_run_workers(n, f); }
/// Workers that search a tree. They only pass paths to each other, and `root` is the only open file they share.
pub fn run_tree_workers<T: Send>(root: &std_os_DirFd, n: u64, f: impl Fn(u64) -> T + Sync) -> std_Vec<T> {
    std_tasks_run_workers(n, |i| { if i > 0 { crate::faster::own_files(Some(root.raw)) } f(i) })
}
pub fn std_rt_cpu_count() -> u64 {
    let count = || std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    // Asked for several times, and this reads the container's limits from files each time. So does bgrep.
    static N: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    if crate::faster::ON { *N.get_or_init(count) } else { count() }
}

// ---- blocking hints for Blood's scheduler: plain OS threads need none
#[derive(Clone, Copy, Debug, PartialEq)] pub enum std_rt_BlockKind { Readiness, ContendedMutex, Syscall }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct std_rt_BlockToken {}
pub fn std_rt_enter_blocking(_: std_rt_BlockKind) -> std_rt_BlockToken { std_rt_BlockToken {} }
pub fn std_rt_exit_blocking(_: std_rt_BlockToken) {}

// ---- process, clock, strings, mappings
pub fn std_rt_monotonic_ns() -> u64 { crate::rt::now_ns() }
pub fn std_rt_str_reserve(s: &mut Str, spare: u64, _site: u64) { s.reserve(spare as usize) }
pub fn std_rt_str_with_capacity(cap: u64, _site: u64) -> Str { Str::with_capacity(cap as usize) }
pub fn std_sys_Env_var(name: &str) -> Option<Str> { std::env::var(name).ok().map(Str::from) }
pub fn std_sys_Env_arg_bytes(i: u64) -> Option<std_bytes_Bytes> {
    use std::os::unix::ffi::OsStringExt;
    let data = std::env::args_os().nth(i as usize + 1)?.into_vec();
    Some(std_bytes_Bytes { len: data.len() as u64, data })
}
pub fn std_rt_env_at(i: u64) -> Option<Str> { std::env::vars_os().nth(i as usize).map(|(k, v)| compact_str::format_compact!("{}={}", k.to_string_lossy(), v.to_string_lossy())) }
pub fn std_rt_read_map_raw(fd: i32, n: u64) -> Result<(u64, u64), Fail> { crate::rt::sys::map_ro(fd, n).map(|a| (a, n)) }
pub fn std_rt_read_map_close_raw(a: u64, n: u64) -> Result<(), Fail> { crate::rt::sys::unmap(a, n).map(|_| ()) }

impl<T: Cell> Clone for std_sync_Atomic<T> { fn clone(&self) -> Self { std_sync_Atomic(T::load(&self.0, at::Ordering::SeqCst).new()) } }
impl<T: Cell + std::fmt::Debug> std::fmt::Debug for std_sync_Atomic<T> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { T::load(&self.0, at::Ordering::SeqCst).fmt(f) } }
impl<T: Cell + PartialEq> PartialEq for std_sync_Atomic<T> { fn eq(&self, o: &Self) -> bool { T::load(&self.0, at::Ordering::SeqCst) == T::load(&o.0, at::Ordering::SeqCst) } }

// These hold shared state; the generated structs around them only need the impls to exist.
macro_rules! shared { ($($t:ident)*) => { $(impl<T> Clone for $t<T> { fn clone(&self) -> Self { unreachable!("shared state is never copied") } }
impl<T> std::fmt::Debug for $t<T> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(stringify!($t)) } }
impl<T> PartialEq for $t<T> { fn eq(&self, o: &Self) -> bool { std::ptr::eq(self, o) } })* } }
shared! { std_sync_Mutex std_sync_Channel }
pub fn std_sync_Channel_try_send<T>(c: &std_sync_Channel<T>, item: T) -> Result<(), std_sync_SendError<T>> { std_sync_Channel_send(c, item) }
pub trait Cas: Cell { fn cas(a: &Self::A, old: Self, new: Self, s: at::Ordering, f: at::Ordering) -> (Self, bool); }
macro_rules! cas { ($($t:ty)*) => { $(impl Cas for $t { #[inline] fn cas(a: &Self::A, old: $t, new: $t, s: at::Ordering, f: at::Ordering) -> ($t, bool) { match a.compare_exchange(old, new, s, f) { Ok(v) => (v, true), Err(v) => (v, false) } } })* } }
cas! { u32 u64 }
/// The value seen, and whether the swap happened.
pub fn std_sync_Atomic_compare_exchange<T: Cas>(a: &std_sync_Atomic<T>, old: T, new: T, s: std_sync_Ordering, f: std_sync_Ordering) -> (T, bool) { T::cas(&a.0, old, new, ord(s), ord(f)) }
static HOST_CPU: at::AtomicU64 = at::AtomicU64::new(0);
pub fn std_rt_host_cpu_word() -> u64 { HOST_CPU.load(at::Ordering::Relaxed) }
pub fn std_rt_set_host_cpu_word(w: u64) { HOST_CPU.store(w, at::Ordering::Relaxed) }
pub fn std_sys_Clock_wall() -> std_time_Timestamp { std_time_Timestamp { ns: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as i64) } }

// ---- SIGPIPE: ignored while a guard lives, then restored (Rust starts with it ignored; main resets it)
unsafe extern "C" { fn signal(n: i32, h: usize) -> usize; fn raise(n: i32) -> i32; }
#[derive(Clone, Debug, PartialEq)] pub struct std_sys_SigpipeGuard { old: usize }
pub fn std_sys_ignore_sigpipe_scoped() -> Result<std_sys_SigpipeGuard, Fail> { Ok(std_sys_SigpipeGuard { old: unsafe { signal(13, 1) } }) }
pub fn std_sys_SigpipeGuard_restore(g: std_sys_SigpipeGuard) { unsafe { signal(13, g.old); } }
pub fn std_sys_SigpipeGuard_reraise(g: std_sys_SigpipeGuard) { unsafe { signal(13, g.old); raise(13); } }
/// Keep freed memory for the next file. By default the system's allocator returns large blocks to the
/// system at once, and every file searched then pays again for fresh pages.
pub fn keep_memory() {
    unsafe extern "C" { fn mallopt(param: i32, value: i32) -> i32; }
    // SAFETY: called before any other thread starts. M_MMAP_THRESHOLD, M_TRIM_THRESHOLD
    unsafe { mallopt(-3, 32 << 20); mallopt(-1, 256 << 20); }
}
pub fn reset_sigpipe() { unsafe { signal(13, 0); } }
