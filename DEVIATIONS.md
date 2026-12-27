# Where this port differs from Blood's bgrep

Source: anomalyco/blood, commit 1a0f516d. 5,258 items (functions, types, tables) were translated by a script
that refuses what it does not know; it refused none. The script is not in this repository. Everything below is what is *not* a
direct translation. `src/generated.rs` is never edited by hand.

## Replaced by hand-written Rust (about 590 lines: runtime.rs, rt.rs, main.rs)

| Blood | Here | Visible effect |
|---|---|---|
| fiber scheduler and thread pool | operating-system threads, reused | output order between files can differ, as it does between two runs of bgrep |
| mutex, channel, atomics, cancel token | Rust's standard library | none known; a cancel token (1 byte) is never freed |
| memory allocator | the system allocator | memory use and timing |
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

## Left out

- macOS, Windows, ARM and WebAssembly code. This port runs on Linux x86-64 only.
- CPUs without AVX2: the build targets x86-64-v3, as Blood's compiler does by default here.
- Blood's own tests are not ported; the port is compared with the bgrep binary instead.
