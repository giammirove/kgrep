# kgrep

*k as in constant: change the language, and the speed stays the same.*

**Blood's bgrep, translated to Rust. It runs just as fast.**

[Blood](https://github.com/anomalyco/blood) is a new programming language. Its showcase is bgrep, a rewrite of
[ripgrep](https://github.com/BurntSushi/ripgrep) that is about twice as fast. Is that because of the language?

To find out, this repository holds the same program in Rust: the same algorithms and data structures, translated
function by function. If Blood were the reason, the translation would be slower. It isn't:

| Average speed on ripgrep's own benchmark suite, 42 searches | ripgrep = 1, higher is faster |
|---|--:|
| ripgrep (Rust) | 1.00x |
| bgrep (Blood) | 1.72x |
| **kgrep, the same code (Rust)** | **1.81x** |
| kgrep with [additions](#additions) that are not Blood's code | 2.86x |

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

- bgrep isn't always faster than ripgrep. ripgrep wins 7 of the suite's 42 commands: 5 on Russian text and 2 near ties. In
  the worst one it takes 0.25 seconds, bgrep about 25 and the plain translation about 22.
- Much of the speed comes from using more cores: bgrep and kgrep split one large file between threads, and ripgrep doesn't.
  On one thread, a large file takes about the same time in all three.
- It is one program on one machine. It says nothing about Blood in general, or about how pleasant either language is.
- The Rust is not idiomatic. `src/generated.rs` was made by a translator (not included here) and is not meant to be read.
- The Rust needed `unsafe` to skip bounds checks in places where Blood's compiled code has none.
- Blood's runtime and standard library had to be replaced in part. [DEVIATIONS.md](DEVIATIONS.md) lists every difference.
- bgrep is built from the exact commit that was translated. The released bgrep 0.1.9 is older and slower.

## Additions

The kgrep you install also has a few searches that bgrep doesn't have, in [`src/faster.rs`](src/faster.rs). They were
written to fix slow cases found with ripgrep's suite, so their average there says little about everyday use. 11 of the 42
commands got faster, the others are unchanged:

- Searching for a word, or for a pattern with some fixed text, is **no faster** than in the plain translation.
- Some patterns without fixed text (`[0-9a-f]{12}`, `\w{15,}`) and some searches for non-English text are several times faster.
- A few searches get slower, such as `[A-Z]{5,}` on Russian text.

[docs/languages.md](docs/languages.md) has examples in eight languages, with those that ripgrep wins. `make plain` builds
kgrep without the additions.

## Related work

[heme](https://github.com/mkusaka/heme) ports 20 of Blood's programs to Rust, bgrep among them as `hgrep`. Its
[notes on Blood and Rust](https://github.com/mkusaka/heme/blob/HEAD/docs/blood-vs-rust.md) come to a similar conclusion,
"The languages are close", and explain why a plain translation starts out slower.

Made with [Claude Code](https://claude.com/claude-code). Not affiliated with Blood or ripgrep.

## Licence

MIT, like Blood: [LICENSE](LICENSE). Others: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
