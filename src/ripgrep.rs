//! What ripgrep has and Blood's bgrep lacks. Nothing here comes from Blood: this file, and the lines in
//! generated.rs that call `ripgrep::`, exist to pass ripgrep's own tests.
//!
//! Most of these features search other bytes than the file holds: a preprocessor's output, another
//! encoding, only the first bytes. `swap` puts those bytes in a memory file under the same descriptor,
//! so the search code stays as it was. When none of them is in use, that costs one flag check per file.
use crate::generated::*;
use crate::rt::Str;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::mem::ManuallyDrop;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

unsafe extern "C" {
    fn memfd_create(name: *const std::ffi::c_char, flags: u32) -> i32;
    fn dup3(old: i32, new: i32, flags: i32) -> i32;
}
const CLOEXEC: i32 = 0o2000000;

#[derive(Default)]
pub struct Extra {
    max_bytes: Option<u64>,
    pre: Option<Vec<u8>>,
    pre_globs: Vec<walk_Glob>,
    stop: bool,
    encoding: Option<&'static encoding_rs::Encoding>,
    zip: bool,
    /// (positional arguments before the flag, paths read from its file)
    inputs: Vec<(usize, Vec<Vec<u8>>)>,
    stdin_used: bool,
    ignore_files: Option<bool>,
    ignore_case: Option<bool>,
    threads_set: bool,
    debug: bool,
}
static EXTRA: OnceLock<Extra> = OnceLock::new();
static MATCHER: OnceLock<(bgrep_Options, bgrep_Engine)> = OnceLock::new();
static SWAP: AtomicBool = AtomicBool::new(false);
static DEBUG: AtomicBool = AtomicBool::new(false);
static FAILED: AtomicBool = AtomicBool::new(false);

#[inline] pub fn swaps() -> bool { SWAP.load(Relaxed) }
#[inline] pub fn debug() -> bool { DEBUG.load(Relaxed) }
/// A preprocessor or decompressor failed: the exit code is 2, as for any other error.
pub fn failed() -> bool { FAILED.load(Relaxed) }

/// Messages start with the name the program was started as.
pub fn named(message: &str) -> String {
    let Some(rest) = message.strip_prefix("bgrep: ") else { return message.into() };
    let arg0 = std::env::args_os().next().unwrap_or_default();
    let name = Path::new(&arg0).file_name().unwrap_or(OsStr::new("kgrep")).to_string_lossy();
    format!("{name}: {rest}")
}
fn say(message: &str) { std_sys_Stdio_eprintln(message) }
fn usage<T>(message: String) -> Result<T, Fail> { Err(Fail::bgrep_Fault(bgrep_usage_err(Str::from(message)))) }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

// ---- command line

/// Take the flags bgrep doesn't know out of the arguments.
pub fn extract(argv: std_Vec<std_bytes_Bytes>) -> Result<(std_Vec<std_bytes_Bytes>, Extra), Fail> {
    let spec = bgrep_cli_spec();
    let args: Vec<Vec<u8>> = argv.items.iter().map(|a| std_bytes_Bytes_view_of(a).to_vec()).collect();
    let (mut x, mut out, mut positional, mut i) = (Extra::default(), Vec::new(), 0, 0);
    while i < args.len() {
        let a = &args[i];
        i += 1;
        if a == b"--" {
            out.push(a.clone());
            out.extend_from_slice(&args[i..]);
            break;
        }
        if let Some(long) = a.strip_prefix(b"--") {
            let (name, inline) = match long.iter().position(|&c| c == b'=') {
                Some(p) => (text(&long[..p]), Some(long[p + 1..].to_vec())),
                None => (text(long), None),
            };
            let mut value = |i: &mut usize| match &inline {
                Some(v) => Ok(v.clone()),
                None if *i < args.len() => { *i += 1; Ok(args[*i - 1].clone()) }
                None => usage(format!("bgrep: missing value for flag --{name}")),
            };
            match name.as_str() {
                "in" | "in0" => {
                    let file = value(&mut i)?;
                    let paths = read_paths(&file, name == "in0", &mut x)?;
                    x.inputs.push((positional, paths));
                }
                "max-bytes" => x.max_bytes = Some(bgrep_count_value(&text(&value(&mut i)?), "--max-bytes")?),
                "pre" => {
                    let command = value(&mut i)?;
                    x.pre = (!command.is_empty()).then_some(command);
                }
                "no-pre" => x.pre = None,
                "pre-glob" => {
                    let glob = text(&value(&mut i)?);
                    bgrep_validate_glob(&glob)?;
                    x.pre_globs.push(walk_Glob_parse(&glob));
                }
                // Blood's engine has no such limit to change. ripgrep's only trades speed for memory.
                "dfa-size-limit" => { bgrep_parse_filesize(&text(&value(&mut i)?))?; }
                "stop-on-nonmatch" => x.stop = true,
                "ignore-files" => x.ignore_files = Some(true),
                "no-ignore-files" => x.ignore_files = Some(false),
                "ignore-file-case-insensitive" => x.ignore_case = Some(true),
                "no-ignore-file-case-insensitive" => x.ignore_case = Some(false),
                "debug" | "trace" => x.debug = true,
                "encoding" => {
                    let v = value(&mut i)?;
                    out.push(encoding(&v, &mut x));
                }
                _ => {
                    match name.as_str() {
                        "no-encoding" => x.encoding = None,
                        "threads" => x.threads_set = true,
                        "search-zip" => x.pre = None,
                        "multiline" => x.stop = false,
                        _ => {}
                    }
                    out.push(a.clone());
                    if inline.is_none() && i < args.len() && bgrep_long_flag_takes_value(&spec, a) {
                        out.push(args[i].clone());
                        i += 1;
                    }
                }
            }
        } else if a.len() > 1 && a[0] == b'-' {
            let mut keep = a.clone();
            for k in 1..a.len() {
                match a[k] {
                    b'z' => x.pre = None,
                    b'U' => x.stop = false,
                    b'j' => x.threads_set = true,
                    _ => {}
                }
                if a[k] >= 0x80 { break }
                if !bgrep_short_flag_takes_value(&spec, a[k]) { continue }
                let next = (k + 1 == a.len() && i < args.len()).then(|| { i += 1; args[i - 1].clone() });
                if a[k] == b'E' && (next.is_some() || k + 1 < a.len()) {
                    let rest = &a[k + 1..];
                    let v = next.unwrap_or_else(|| rest.strip_prefix(b"=").unwrap_or(rest).to_vec());
                    if k > 1 { out.push(a[..k].to_vec()) }
                    keep = encoding(&v, &mut x);
                } else if let Some(v) = next {
                    out.push(std::mem::replace(&mut keep, v));
                }
                break;
            }
            out.push(keep);
        } else {
            positional += 1;
            out.push(a.clone());
        }
    }
    Ok((std_Vec { items: out.iter().map(|a| bgrep_path_bytes(a)).collect() }, x))
}

/// Encodings Blood knows stay with Blood. For the others the bytes are converted before the search.
fn encoding(label: &[u8], x: &mut Extra) -> Vec<u8> {
    x.encoding = match bgrep_parse_encoding_mode(&text(label)) {
        Ok(_) => None,
        Err(_) => encoding_rs::Encoding::for_label(label),
    };
    if x.encoding.is_some() { b"--encoding=none".to_vec() } else { [b"--encoding=", label].concat() }
}

/// The paths listed in FILE, for --in and --in0.
fn read_paths(file: &[u8], nul: bool, x: &mut Extra) -> Result<Vec<Vec<u8>>, Fail> {
    let flag = if nul { "--in0" } else { "--in" };
    let mut data = Vec::new();
    let done = if file == b"-" {
        if std::mem::replace(&mut x.stdin_used, true) {
            return usage(format!("bgrep: error: attempted to read {flag} from stdin: stdin has already been consumed"));
        }
        std::io::stdin().read_to_end(&mut data)
    } else {
        File::open(OsStr::from_bytes(file)).and_then(|mut f| f.read_to_end(&mut data))
    };
    if let Err(e) = done { return usage(format!("bgrep: {}: {e}", text(file))) }
    if !nul && data.contains(&0) {
        return usage(format!("bgrep: {}: file contains a NUL byte, did you intend to use --in0 instead of --in?", text(file)));
    }
    let end = if nul { 0 } else { b'\n' };
    let mut paths: Vec<Vec<u8>> = data.split(|&b| b == end).map(<[u8]>::to_vec).collect();
    if paths.last().is_some_and(Vec::is_empty) { paths.pop(); }
    if !nul { for p in &mut paths { if p.last() == Some(&b'\r') { p.pop(); } } }
    Ok(paths)
}

/// Finish the options bgrep parsed, then keep the rest for the search.
pub fn apply(o: &mut bgrep_Options, mut x: Extra) -> Result<(), Fail> {
    if !x.inputs.is_empty() {
        let mut roots = std::mem::take(&mut o.roots.items);
        if std::mem::replace(&mut o.implicit_root, false) { roots.clear() }
        let pattern = o.pattern_from_positional as usize;
        for (before, paths) in std::mem::take(&mut x.inputs).into_iter().rev() {
            let at = before.saturating_sub(pattern).min(roots.len());
            roots.splice(at..at, paths.iter().map(|p| bgrep_path_bytes(p)));
        }
        if roots.is_empty() { return usage("bgrep: when --in or --in0 are used, ripgrep requires at least one path".into()) }
        o.roots.items = roots;
    }
    let patterns = o.raw_pattern_files.items.iter().any(std_path_OsPath_is_dash) as usize;
    let searched = if o.implicit_root { 0 } else { o.roots.items.iter().filter(|r| std_bytes_Bytes_view_of(r) == b"-").count() };
    if patterns + x.stdin_used as usize + searched > 1 {
        return usage("bgrep: error: attempted to read from stdin: stdin has already been consumed".into());
    }
    if let Some(on) = x.ignore_files { o.no_ignore_files = !on }
    if let Some(on) = x.ignore_case { o.ignore_file_case_insensitive = on }
    if !x.threads_set && let Some(raw) = std::env::var_os("RIPGREP_THREADS") {
        match raw.to_string_lossy().parse::<u64>() {
            Ok(n) => o.threads = n,
            Err(e) => return usage(format!("bgrep: invalid RIPGREP_THREADS value: {raw:?}: {e}")),
        }
    }
    if x.stop { o.multiline = false }
    if x.pre.is_some() { o.search_zip = false }
    x.zip = o.search_zip;
    // With --search-zip these need the unpacked bytes, so everything is unpacked in `swap`.
    let changes = x.max_bytes.is_some() || x.encoding.is_some() || x.stop;
    if changes { o.search_zip = false }
    if changes || x.pre.is_some() || x.zip {
        SWAP.store(true, Relaxed);
        o.cache = Some(false);
    }
    DEBUG.store(x.debug, Relaxed);
    let _ = EXTRA.set(x);
    Ok(())
}

/// ripgrep reads each pattern as `(?:pattern)`, which makes one like `)(` valid.
pub fn group_patterns(o: &mut bgrep_Options) {
    if o.fixed { return }
    for p in &mut o.patterns.items {
        if p.contains(')') && regex_analyze_runtime(p).is_err() {
            let grouped = Str::from(format!("(?:{p})"));
            if regex_analyze_runtime(&grouped).is_ok() { *p = grouped }
        }
    }
    if let Some(first) = o.patterns.items.first() { o.query = first.clone() }
}

/// Binary files are not searched past a NUL, so a pattern that needs one can never match.
pub fn reject_nul(patterns: &[Str], o: &bgrep_Options) -> Result<(), Fail> {
    if o.text || o.null_data || !matches!(o.engine, bgrep_RegexEngine::Default) { return Ok(()) }
    // ripgrep doesn't check plain words, unless it has to parse them to ignore case.
    let plain = |p: &Str| o.fixed || !p.contains(|c| r"\.+*?()|[]{}^$#&-~".contains(c));
    if !o.ignore_case && matches!(o.case_mode, bgrep_CaseMode::Sensitive) && patterns.iter().all(plain) { return Ok(()) }
    // `a|\x00` is a set of two characters and can match. Telling it from `ab|\x00` isn't worth a wrong error.
    if patterns.iter().any(|p| p.contains('|')) || bgrep_reject_pattern_nul(patterns, o).is_ok() { return Ok(()) }
    usage("bgrep: pattern contains \"\\0\" but it is impossible to match\n\nConsider enabling text mode with the --text flag (or -a for short). Otherwise,\nbinary detection is enabled and matching a NUL byte is impossible.".into())
}

/// --stop-on-nonmatch has to know which lines match before the search proper.
pub fn prepare(o: &bgrep_Options) -> Result<(), Fail> {
    if EXTRA.get().is_some_and(|x| x.stop) && !matches!(o.mode, bgrep_Mode::Files) {
        let _ = MATCHER.set((bgrep_copy_options(o), bgrep_Engine_new(o)?));
    }
    Ok(())
}

// ---- searching other bytes than the file holds

/// Point `fd` at the bytes to search instead of the file's own.
pub fn swap(fd: i32) {
    if !swaps() { return }
    // SAFETY: the caller owns `fd` and keeps it open; ManuallyDrop leaves closing it to the caller.
    let mut file = ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
    let Some(x) = EXTRA.get() else { return };
    let Ok(meta) = file.metadata() else { return };
    if meta.is_dir() { return }
    // Not /proc/self, which only shows the files of the main thread.
    let full = std::fs::read_link(format!("/proc/thread-self/fd/{fd}")).unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_default();
    let path = full.strip_prefix(&cwd).unwrap_or(&full);
    let command = match &x.pre {
        Some(c) if pre_wanted(x, path) => Some((vec![OsStr::from_bytes(c)], "preprocessor")),
        None if x.zip => unpacker(path, x).map(|c| (c, "decompression")),
        _ => None,
    };
    let Some((command, what)) = command else {
        if x.encoding.is_some() || x.stop || x.max_bytes.is_some_and(|n| !meta.is_file() || meta.len() > n) {
            let mut data = Vec::new();
            if (&*file).take(x.max_bytes.unwrap_or(u64::MAX)).read_to_end(&mut data).is_ok() { replace(fd, convert(data, x)) }
            else { let _ = file.rewind(); }
        }
        return;
    };
    let shown = if path.as_os_str().as_bytes().starts_with(b"-") { Path::new(".").join(path) } else { path.into() };
    let mut run = Command::new(command[0]);
    run.args(&command[1..]).arg(&shown).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Ok(input) = file.try_clone() { run.stdin(input); }
    let line = format!("{run:?}");
    let mut data = Vec::new();
    match run.spawn() {
        // As in ripgrep, a missing decompressor means the file is searched as it is.
        Err(_) if what == "decompression" => { let _ = file.rewind(); return }
        Err(e) => fail(&shown, &format!("{what} command could not start: '{line}': {e}")),
        Ok(mut child) => {
            let mut errors = child.stderr.take().unwrap();
            let errors = std::thread::spawn(move || { let mut s = Vec::new(); let _ = errors.read_to_end(&mut s); s });
            let mut stdout = child.stdout.take().unwrap();
            let limit = x.max_bytes.unwrap_or(u64::MAX);
            let _ = stdout.by_ref().take(limit).read_to_end(&mut data);
            // Stopping early closes the pipe, which is not the command's failure.
            let cut = data.len() as u64 == limit;
            drop(stdout);
            let status = child.wait();
            let errors = errors.join().unwrap_or_default();
            if !cut && !status.is_ok_and(|s| s.success()) {
                let why = if errors.is_empty() { "<stderr is empty>".into() } else { text(&errors) };
                fail(&shown, &format!("{what} command failed: '{line}': {}", why.trim_end()));
            }
        }
    }
    replace(fd, convert(data, x));
}

/// The same for standard input, which has no preprocessor.
pub fn swap_stdin() {
    let Some(x) = EXTRA.get() else { return };
    if x.max_bytes.is_none() && x.encoding.is_none() && !x.stop { return }
    // SAFETY: descriptor 0 stays open; ManuallyDrop does not close it.
    let file = ManuallyDrop::new(unsafe { File::from_raw_fd(0) });
    let mut data = Vec::new();
    if (&*file).take(x.max_bytes.unwrap_or(u64::MAX)).read_to_end(&mut data).is_ok() { replace(0, convert(data, x)) }
}

fn fail(path: &Path, message: &str) {
    FAILED.store(true, Relaxed);
    say(&format!("bgrep: {}: {message}", path.display()));
}

fn replace(fd: i32, data: Vec<u8>) {
    // SAFETY: plain system calls on descriptors this process owns.
    unsafe {
        let mem = memfd_create(c"kgrep".as_ptr(), 1);
        if mem < 0 { return }
        let mut mem = File::from_raw_fd(mem);
        if mem.write_all(&data).is_ok() && mem.rewind().is_ok() { dup3(mem.as_raw_fd(), fd, if fd == 0 { 0 } else { CLOEXEC }); }
    }
}

fn convert(data: Vec<u8>, x: &Extra) -> Vec<u8> {
    let mut data = match x.encoding {
        Some(e) => e.decode(&data).0.into_owned().into_bytes(),
        None => data,
    };
    if let Some((o, engine)) = MATCHER.get() {
        let end = if o.null_data { 0 } else { b'\n' };
        let (mut at, mut matched) = (0, false);
        while at < data.len() {
            let next = data[at..].iter().position(|&b| b == end).map_or(data.len(), |p| at + p + 1);
            let hit = bgrep_count_block(&data[at..next], o, engine, Some(1)).is_ok_and(|n| n > 0);
            at = next;
            // The first line that doesn't match stays: it can be printed as context.
            if matched && !hit { break }
            matched |= hit;
        }
        data.truncate(at);
    }
    data
}

fn pre_wanted(x: &Extra, path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().as_bytes();
    let parent = path.parent().unwrap_or(Path::new("")).as_os_str().as_bytes();
    x.pre_globs.is_empty() || walk_allowed_entry(&x.pre_globs, parent, name, walk_EntryKind::File, &mut walk_EntryScratch_new())
}

/// ripgrep's table of decompressors. Blood unpacks its own formats unless the result has to be changed.
fn unpacker(path: &Path, x: &Extra) -> Option<Vec<&'static OsStr>> {
    let all = x.max_bytes.is_some() || x.encoding.is_some() || x.stop;
    let command: &[&str] = match path.extension()?.to_str()? {
        "br" => &["brotli", "-d", "-c", "--"],
        "lzma" => &["xz", "--format=lzma", "-d", "-c", "--"],
        "gz" | "tgz" if all => &["gzip", "-d", "-c", "--"],
        "bz2" | "tbz2" if all => &["bzip2", "-d", "-c", "--"],
        "xz" | "txz" if all => &["xz", "-d", "-c", "--"],
        "lz4" if all => &["lz4", "-d", "-c", "--"],
        "zst" | "zstd" if all => &["zstd", "-q", "-d", "-c", "--"],
        "Z" if all => &["uncompress", "-c"],
        _ => return None,
    };
    Some(command.iter().map(OsStr::new).collect())
}

// ---- ignore rules

/// --debug: say which files are skipped, and why.
pub fn skipped(parent: &[u8], leaf: &[u8], hidden: bool) {
    let slash = if parent.is_empty() { "" } else { "/" };
    let why = if hidden { "hidden" } else { "matched an ignore rule, glob or type filter" };
    say(&format!("bgrep: DEBUG: ignoring {}{slash}{}: {why}", text(parent), text(leaf)));
}

/// Git's config file from the environment replaces the usual ones.
pub fn git_config_global(home: &str) -> Option<Option<Str>> {
    let path = std::env::var("GIT_CONFIG_GLOBAL").ok().filter(|p| !p.is_empty())?;
    match walk_read_gitconfig_excludes(&path, home) { walk_ExcludesFile::Set(file) => Some(file), walk_ExcludesFile::Unset => None }
}

/// A relative `gitdir:` counts from the repository, as in git, or else from the current directory, as in ripgrep.
pub fn git_dir(from_repo: std_bytes_Bytes, target: &str) -> std_bytes_Bytes {
    let here = Path::new(target);
    if here.is_relative() && !Path::new(OsStr::from_bytes(std_bytes_Bytes_view_of(&from_repo))).exists() && here.is_dir() {
        return bgrep_path_bytes(target.trim_end_matches('/').as_bytes());
    }
    from_repo
}

/// `--ignore-file` rules count from the current directory. When that lies below the searched
/// directory, this is the way down to it. As in ripgrep, only for an absolute search path.
pub fn below_root(root: &str) -> Option<Vec<u8>> {
    if !root.starts_with('/') { return None }
    let root = std::fs::canonicalize(root).ok()?;
    let rest = std::env::current_dir().ok()?.canonicalize().ok()?.strip_prefix(&root).ok()?.to_path_buf();
    let rest = rest.into_os_string().into_vec();
    (!rest.is_empty()).then_some(rest)
}
