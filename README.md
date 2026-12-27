# kgrep

*k as in constant: change the language, and the speed stays the same.*

**Blood's bgrep, translated to Rust. It runs just as fast.**

[Blood](https://github.com/anomalyco/blood) is a new programming language. Its showcase is bgrep, a rewrite of
[ripgrep](https://github.com/BurntSushi/ripgrep) that is about twice as fast. Is that because of the language?

To find out, this repository holds the same program in Rust: the same algorithms and data structures, translated
function by function. If Blood were the reason, the translation would be slower. It isn't:

| Speed compared with ripgrep (higher is faster) | ripgrep (Rust) | bgrep (Blood) | kgrep (Rust) |
|---|--:|--:|--:|
| 13 searches, `make bench` | 1.00x | 1.95x | **2.08x** |
| ripgrep's own benchmark suite, 42 commands, `make suite` | 1.00x | 1.85x | **1.93x** |

**bgrep is fast because of how it is written, not because of the language it is written in.**

kgrep has since gained a few searches that bgrep doesn't have, for text that isn't English and for patterns without
fixed text. With them it reaches
**2.64x** on ripgrep's suite. That says nothing about the languages, so the table leaves them out, and `make plain`
builds kgrep without them. None of the 13 searches uses them.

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
| `make bench` | the 13 searches above |
| `make suite` | ripgrep's own benchmark suite, on about 5 GB of downloaded data |
| `make ripgrep-tests` | ripgrep's own 385 tests, on all three programs |
| `make build` | only the port: `target/release/kgrep` |
| `make plain` | the port with bgrep's searches only: `work/kgrep-plain` |

## Tests

ripgrep's integration tests, unmodified: ripgrep passes 385 of 385, bgrep 353, kgrep 385.
The plain translation failed the same 32 as bgrep. The code that fixes them is not from Blood. It is kept apart in
[`src/ripgrep.rs`](src/ripgrep.rs).

## What this does and doesn't show

- bgrep isn't always faster than ripgrep. ripgrep wins 5 of the suite's 42 commands, all on Russian text. In the worst
  one it takes 0.25 seconds, bgrep 26 and the plain translation 23. The searches added to kgrep
  ([`src/faster.rs`](src/faster.rs)) bring that to 0.09. One Linux search is a tie between all of them.
- Much of the speed comes from using more cores: bgrep and kgrep split one large file between threads, and ripgrep doesn't.
  On one thread, a large file takes about the same time in all three.
- It is one program on one machine. It says nothing about Blood in general, or about how pleasant either language is.
- The Rust is not idiomatic. `src/generated.rs` was made by a translator (not included here) and is not meant to be read.
- The Rust needed `unsafe` to skip bounds checks in places where Blood's compiled code has none.
- Blood's runtime and standard library had to be replaced in part. [DEVIATIONS.md](DEVIATIONS.md) lists every difference.
- bgrep is built from the exact commit that was translated. The released bgrep 0.1.9 is older and slower.

## Related work

[heme](https://github.com/mkusaka/heme) ports 20 of Blood's programs to Rust, bgrep among them as `hgrep`. Its
[notes on Blood and Rust](https://github.com/mkusaka/heme/blob/HEAD/docs/blood-vs-rust.md) come to a similar conclusion,
"The languages are close", and explain why a plain translation starts out slower.

Made with [Claude Code](https://claude.com/claude-code). Not affiliated with Blood or ripgrep.

## Licence

MIT, like Blood: [LICENSE](LICENSE). Others: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
