# kgrep

*k as in constant: change the language, and the speed stays the same.*

**Blood's bgrep, translated to Rust. It runs just as fast.**

[Blood](https://github.com/anomalyco/blood) is a new programming language. Its showcase is bgrep, a rewrite of
[ripgrep](https://github.com/BurntSushi/ripgrep) that is a good deal faster. Is that because of the language?

To find out, this repository holds the same program in Rust: the same algorithms and data structures, translated
function by function. If Blood were the reason, the translation would be slower. It isn't:

| Average speed on ripgrep's own benchmark suite, 42 searches | ripgrep = 1, higher is faster |
|---|--:|
| ripgrep (Rust) | 1.00x |
| bgrep (Blood) | 1.60x |
| **kgrep, the same code (Rust)** | **1.71x** |
| kgrep with [additions](#additions) that are not Blood's code | 4.43x |

**bgrep is fast because of how it is written, not because of the language it is written in.**

All results: [the project page](https://giammirove.github.io/kgrep/) and [ripgrep's suite](docs/suite.md).

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/giammirove/kgrep/main/scripts/install.sh | sh
```

This puts the [latest release](https://github.com/giammirove/kgrep/releases) in `~/.local/bin`, after checking its
checksum. Set `KGREP_INSTALL_DIR` for another folder. It needs Linux on an x86-64 processor with AVX2.
kgrep takes ripgrep's options: `kgrep -i todo src/`.

## Run the benchmark

```sh
git clone https://github.com/giammirove/kgrep
cd kgrep
make bench
```

This builds the port, downloads ripgrep 16.0.0 and the Blood compiler, builds bgrep with it, checks that the port
prints the same as bgrep, and times all three. Everything stays inside the folder.

You need Linux on an x86-64 processor with AVX2, and `rustup`, `clang`, `lld` 16 or later, `python3`, `curl` and `make`.

| Command | What it does |
|---|---|
| `make bench` | 13 searches picked for this project |
| `make suite` | ripgrep's own benchmark suite, the table above, on about 5 GB of downloaded data |
| `make ripgrep-tests` | ripgrep's own 385 tests, on all three programs |
| `make build` | only the port: `target/release/kgrep` |
| `make languages` | searches in eight languages, on about 450 MB of downloaded data |
| `make plain` | the port with bgrep's searches only: `work/kgrep-plain` |

## Tests

ripgrep's integration tests, unmodified: ripgrep passes 385 of 385, bgrep 353, kgrep 385.
The plain translation failed the same 32 as bgrep. The code that fixes them is not from Blood. It is kept apart in
[`src/ripgrep.rs`](src/ripgrep.rs).

## What this does and doesn't show

- bgrep isn't always faster than ripgrep. ripgrep wins 6 of the suite's 42 commands: 5 on Russian text and a near tie. In
  the worst one it takes 0.19 seconds, bgrep about 26 and the plain translation about 22.
- The averages change by about 4% from one full run to the next, mostly with the processor's temperature.
- Memory is measured for every search, in [docs/suite.md](docs/suite.md). In the Linux source, ripgrep allocates 61 to 73 MB,
  kgrep 15 to 19 and bgrep 11 to 12. For one large file, all three mostly need less than 5 MB. Tools that show RSS report the whole
  file for ripgrep, because it maps the file into memory.
- Much of the speed comes from using more cores: bgrep and kgrep split one large file between threads, and ripgrep doesn't.
  On one thread, a large file takes about the same time in all three.
- How the test files lie in memory matters. Up to version 0.1.1 they were searched as downloaded, which made ripgrep up to
  twice as slow on large files. They are now read from disk again first,
  which lowers the averages of bgrep and the plain translation.
- It is one program on one machine. It says nothing about Blood in general, or about how pleasant either language is.
- The Rust is not idiomatic. `src/generated.rs` was made by a translator (not included here) and is not meant to be read.
- The Rust needed `unsafe` to skip bounds checks in places where Blood's compiled code has none.
- Blood's runtime and standard library had to be replaced in part. [DEVIATIONS.md](DEVIATIONS.md) lists every difference.
- bgrep is built from the exact commit that was translated. The released bgrep 0.1.9 is older and slower.

## Additions

The kgrep you install also has code that isn't Blood's, in [`src/faster.rs`](src/faster.rs) and
[`src/ordered.rs`](src/ordered.rs), and is faster than the plain translation. This doesn't count in the comparison of the languages. Compared with kgrep 0.1.1, which searched for words
no faster than bgrep:

- Large folders: a rare word in the Linux source takes about 20% less time, a very common one about 8% less. Threads no
  longer wait for each other to open files.
- Large files: a word in 1.6 GB takes about half the time, and a quarter at a terminal, where bgrep uses one thread. Up to
  8 threads work on it instead of 4, and they no longer stop after each block to wait for each other. This costs 10 to 20%
  more processor time.
- Folders of large files, such as logs: a word in 8 files of 30 MB takes 8 ms instead of 43 (ripgrep: 16). Threads with
  nothing else to do help with files of 4 MB and more. This costs about a third more processor time, and 17 MB of memory where
  bgrep allocates 2 (ripgrep: about 60 to 70). Folders of smaller files take the same time as before.
- Since version 0.1.2, in a 256 MB log: `kgrep word < log` takes 13 ms instead of 43 (ripgrep: 46), `-m 20` with a rare word
  11 instead of 19 (ripgrep: 23), and `cat log | kgrep word` 38 instead of 48 (ripgrep: 48), of which `cat` alone needs about 28. `-m`
  uses about three times the processor time for that. `-l` for a rare word and `--sort path` in the folder of logs take about
  30% less time. A pipe from a slower program, such as `zcat`, isn't any faster.
- Small projects: about 12% less time. With 8,000 files it is about 4%.

Some patterns without fixed text (`[0-9a-f]{12}`, `\w{15,}`) and some searches for non-English text are several times
faster than in bgrep. They were written to fix slow cases found with ripgrep's suite, and they raise the average there more
than everyday searches would.

[docs/languages.md](docs/languages.md) has examples in eight languages, with those that ripgrep wins. `make plain` builds
kgrep without the additions.

## Related work

[heme](https://github.com/mkusaka/heme) ports 20 of Blood's programs to Rust, bgrep among them as `hgrep`. Its
[notes on Blood and Rust](https://github.com/mkusaka/heme/blob/HEAD/docs/blood-vs-rust.md) come to a similar conclusion,
"The languages are close", and explain why a plain translation starts out slower.

Made with [Claude Code](https://claude.com/claude-code). Not affiliated with Blood or ripgrep.

## Licence

MIT, like Blood: [LICENSE](LICENSE). Others: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
