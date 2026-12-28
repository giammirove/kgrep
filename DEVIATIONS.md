# Where this port differs from Blood's bgrep

Source: anomalyco/blood, commit 1a0f516d. 5,258 items (functions, types, tables) were translated by a script
that refuses what it does not know; it refused none. The script is not in this repository. Everything below is what is *not* a
direct translation. Apart from the additions at the end, `src/generated.rs` is not edited by hand.

## Replaced by hand-written Rust (about 590 lines: runtime.rs, rt.rs, main.rs)

| Blood | Here | Visible effect |
|---|---|---|
| fiber scheduler and thread pool | operating-system threads, reused | output order between files can differ, as it does between two runs of bgrep |
| mutex, channel, atomics, cancel token | Rust's standard library | none known; a cancel token (1 byte) is never freed |
| memory allocator | the system allocator, told to keep freed memory (`keep_memory`) | memory use and timing |
| `buf<T>`, system calls, clock, arguments, SIGPIPE | `Vec<T>`, libc, Rust's standard library | arguments or environment text that is not UTF-8 goes through Rust's conversion |
| SIMD, CRC-32 and base64 built-ins of the compiler | the same CPU instructions, or plain Rust | none known; unit-tested |
| `str`: static, inline to 23 bytes, or heap | `compact_str`: static, inline to 24 bytes, or heap | none |
| sorts (raw-pointer code) | Rust's stable sort | equal items keep their order, also where Blood's unstable sort may not |
| `count_byte`, `mem_replace`, `mem.swap`, `buf.reserve`, `push_base64` | Rust equivalents | none |

## Translated, but expressed differently

- **Errors.** Blood gives each function its own error set. Here one small type holds any error, large ones boxed.
- **Compile-time tables.** 38 values Blood computes while compiling are stored as results.
- **Command-line code** comes from Blood's own expansion of its macros.
- **Bounds checks.** 496 functions skip checks that Blood's compiled code does not have either. This uses
  `unsafe`: a translation mistake there could read or write wrong memory. `make verify` builds a version that checks every one.
- **Copies.** 49 reviewed places copy a value. They were matched with Blood's compiled
  code by function, not line by line. In 4 of them Blood shows no copy: two static texts, one 8-byte key, and
  one path when `.git` is a symlink.
- **Borrowing.** 28 hand-written notes cover what Rust's checker cannot prove. 9 of them
  (`alias`, `lend`, `arg`) use `unsafe` or pass a borrowed view as Blood does.
- **Inlining.** 101 vector functions are kept separate because they are separate in the shipped bgrep.

## Added: what ripgrep has and bgrep lacks

bgrep fails 32 of the 385 tests in ripgrep 16.0.0. This port passes them all. The additions are in
`src/ripgrep.rs`, written by hand, and are called from the lines in `src/generated.rs` that contain `ripgrep::`.
The second commit of this repository shows exactly what was added to the translation.

- Flags: `--in`, `--in0`, `--max-bytes`, `--stop-on-nonmatch`, `--pre`, `--no-pre`, `--pre-glob`, `--debug`,
  `--trace` (the same as `--debug`), `--dfa-size-limit` (accepted, no effect), `--ignore-files`,
  `--no-ignore-file-case-insensitive`.
- `-E` takes every encoding ripgrep does, through the `encoding_rs` crate. `-z` also reads brotli and lzma.
- `RIPGREP_THREADS`, `GIT_CONFIG_GLOBAL`, git worktrees with a relative `gitdir`, rules ending in `\/`, and
  `--ignore-file` with an absolute search path.
- Patterns such as `)(` are accepted, and patterns that need a NUL byte are refused, as in ripgrep.
- Error messages start with the name the program was started as.
- `--pre`, `--max-bytes`, `--stop-on-nonmatch` and the added encodings hold each file's converted text in memory.

Known differences from ripgrep in these: `--stop-on-nonmatch -v` stops at the first line that isn't printed, as
ripgrep's manual says, while ripgrep itself may go on. `--files` with `-` as a path is an error, as in bgrep.

## Changed for speed

The searching is still bgrep's. These make up for what the replaced parts and Rust's compiler do differently:

- The regex engine's buffers get 128 spare bytes (`buf_apart`). Blood's allocator keeps threads apart. The system's may
  put two threads' buffers on one cache line, and then each write stalls the other thread.
- Freed memory is kept for the next file instead of going back to the system.
- Three small functions that Blood's compiler inlines are marked `#[inline(always)]`.
- `make build` links the C library into the program if the system has it as `libc.a`. That makes startup faster.

## Added for speed

These are not in bgrep. They are in `src/faster.rs` and `src/ordered.rs`, and `make plain` builds kgrep without them.

- The text a match must contain is collected for every alphabet; bgrep collects ASCII only. A line without that text
  never reaches the regex engine. (`regex_req_lits_walk`)
- Up to eight words that all have non-ASCII letters, or that ignore case beyond ASCII, are searched in one pass that compares
  four bytes of each. bgrep compares two, or searches for each word in turn. (`bgrep_drive_alternation_plan`,
  `bgrep_alt_next_dispatch`, `bgrep_drive_literals_uni_fold_view`)

- A pattern made of character classes, such as `\w{5}\s+\w{5}`, first goes through a filter that follows 64 characters at
  a time and picks the lines that may match. bgrep runs its regex engine over all the text, one byte at a time.
  (`bgrep_drive_regex_all`, `bgrep_drive_regex_whole_buf`)

For all searches of folders and large files, whatever the pattern:

- Each thread that searches a folder has its own table of open files. Threads share one by default, and wait for each other
  whenever they open or close a file. (`own_files`; needs Linux 5.9, and stays shared where that isn't allowed)
- The type of the file system is asked for once per device and thread, not in each folder, as threads that ask ext4 at the
  same time wait for each other. (`device`, in `bgrep_lean_trusts_short_eof`)
- With several threads, large files in a folder are read. bgrep maps them into memory, which also makes threads wait.
- Threads that search one large file and print lines don't wait for each other. bgrep works in rounds: each thread searches a
  block, all wait, one prints, and with line numbers the blocks are searched a second time. Here each thread takes the next
  block, numbers and formats its lines in one go, and blocks are printed in order as they get ready. This also works at a
  terminal, where bgrep uses one thread. `--vimgrep` and more than 64 lines of context still use bgrep's way.
  (`src/ordered.rs`)
- Threads with nothing else to do help with large files in a folder (4 MB and more) in the same way, and leave when the
  folder has work for them. In bgrep one thread searches each of those files. This includes `-l`, `-c`, `-m` and `--sort`,
  the last for files up to 256 MB. (`ordered::in_folder`, `Helper::rest_of_file`)
- With `-m`, one thread searches the first 1 MB of a large file, and others join if there is more to do. At the block with the
  last match that is wanted, bgrep's code takes over. (`ordered::limited`)
- `kgrep word < file` is searched like a file with a name. bgrep reads it as a stream with one thread. (`ordered::redirected`)
- When data comes through a pipe faster than one thread searches it, a second one helps, and more if both are always busy
  searching. They take turns reading, and stop when nothing comes for 2 ms. Output can be up to about 1 ms later than in
  bgrep, and kgrep can exit a few milliseconds later. If the data has a NUL byte, how much is printed before it depends on
  how the data arrives, as in bgrep, and can also differ after a line of several 100 KB. (`ordered::Helper`)
- A folder with only files in it is searched like any other when printing lines without line numbers. bgrep first splits its
  large files into parts, and if a part has more than 1 MB of output, throws that away and searches the whole file again with
  one thread. (`bgrep_flat_stripe_mode`)
- One file is searched by up to 8 threads. bgrep uses 4 unless `-j` asks for more. (`bgrep_single_file_workers`)
- Up to six threads start as soon as the options are read, while the main thread still prepares the search and reads ignore
  files. The others start when there is work for them. bgrep starts all of them right before the search. (`start_helpers`, `Crew`)
- A thread with several large files left gives half of them to an idle one, also with `-l`, `-t` and other options where
  bgrep doesn't. (`Share`)
- bgrep has a faster and a slower way to search a folder, and uses the faster one only to print lines in the simplest form.
  Here it is also used for `-l`, `-c`, `-m`, `-o`, colors, headings and context, and with `-t` and `-g`.
  (`suits_fast_walk`, `Groups`)
- `-l`, `-m1` and others that stop at the first match read up to 256 KB of a file at once, like other searches, and don't check
  again for the end of the file. bgrep reads 64 KB at a time for these. Files with a NUL byte there are still read its way.
  (`first_piece`, `early`)
- A thread that waits only counts as idle if there isn't already work for it in the queue. Otherwise others give away
  their work in ever smaller pieces until it wakes up. (`idle`)
- The description of all options is built once. bgrep builds it four times per run. (`Options`)
- Ignore files are read with a buffer of their size. bgrep makes room for 64 KB each time. (`walk_read_fd_bounded_ignore`)
- The number of processors is asked for once. bgrep reads the container's limits from files several times per run.

One fix: with `-A`, `-B` or `-C` and `--binary`, bgrep loses some `--` lines between files, a different number on every run.

## Left out

- macOS, Windows, ARM and WebAssembly code. This port runs on Linux x86-64 only.
- CPUs without AVX2: the build targets x86-64-v3, as Blood's compiler does by default here. kgrep says so and stops (`src/cpu.rs`).
- Blood's own tests are not ported; the port is compared with the bgrep binary instead.
