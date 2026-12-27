#!/bin/sh
# Run ripgrep 16.0.0's own integration tests, unmodified, on ripgrep, the original bgrep and this port.
# ripgrep and the port must pass them all. The original bgrep must fail exactly those in tests/bgrep-failures.txt.
# Every program is started as `rg`, because two tests expect error messages to begin with that name.
set -eu
cd "$(dirname "$0")/.."; R=$PWD; W=$R/work
echo "building ripgrep's tests"
T=$(cd "$W/ripgrep-src" && RUSTFLAGS= cargo test --locked --features pcre2 --test integration --no-run \
	--target-dir "$W/ripgrep-tests" --message-format=json 2>/dev/null |
	sed -n 's/.*"executable":"\([^"]*integration-[^"]*\)".*/\1/p' | tail -1)
[ -x "$T" ] || { echo "could not build ripgrep's tests" >&2; exit 1; }
bad=0
check() { # name program expected-failures
	mkdir -p "$W/as-rg/$1"; ln -sf "$2" "$W/as-rg/$1/rg"
	CARGO_BIN_EXE_rg=$W/as-rg/$1/rg "$T" >"$W/$1.log" 2>&1 || true
	grep -q '^test result' "$W/$1.log" || { echo "$1: the tests did not finish" >&2; exit 1; }
	sed -n 's/^test \([^ ]*\) .*FAILED$/\1/p' "$W/$1.log" | LC_ALL=C sort >"$W/$1.failed"
	echo "$1: $(grep -c '^test .* ok$' "$W/$1.log") passed, $(grep -c . "$W/$1.failed" || true) failed"
	cmp -s "$3" "$W/$1.failed" || { bad=1; echo "  not as expected:"; LC_ALL=C comm -3 "$3" "$W/$1.failed" | sed 's/^/    /'; }
}
check ripgrep "$W/ripgrep/rg" /dev/null
check bgrep "$W/bgrep" tests/bgrep-failures.txt
check kgrep "$R/target/release/kgrep" /dev/null
exit $bad
