.PHONY: help build plain bench quick suite languages test ripgrep-tests verify dist clean
RUNS ?= 11

help:
	@echo "make bench          build everything, make the test data, compare all three"
	@echo "make quick          the same with 3 runs per search"
	@echo "make suite          ripgrep's own benchmark suite on all three, and on the plain translation (5 GB of data)"
	@echo "make languages      searches in eight languages, on one thread (450 MB of data)"
	@echo "make build          only build target/release/kgrep"
	@echo "make plain          build work/kgrep-plain, without the searches that bgrep doesn't have"
	@echo "make test           unit tests"
	@echo "make ripgrep-tests  run ripgrep's own tests on ripgrep, bgrep and kgrep"
	@echo "make verify         build target/verify/kgrep, which checks every skipped bounds check"
	@echo "make dist           pack the program for a release, in target/dist"
	@echo "make clean          delete the build, downloads and test data"

# The C library is linked into the program where the system has it as libc.a: it starts faster and runs on any Linux.
TARGET := x86_64-unknown-linux-gnu
STATIC := $(if $(wildcard $(shell cc -print-file-name=libc.a)),-C target-feature=+crt-static)

build:
	RUSTFLAGS="-C target-cpu=x86-64-v3 $(STATIC)" cargo build --release --locked --target $(TARGET)
	mkdir -p target/release
	install -m 755 target/$(TARGET)/release/kgrep target/release/kgrep

plain:
	RUSTFLAGS="-C target-cpu=x86-64-v3 $(STATIC)" cargo build --release --locked --target $(TARGET) --features plain --target-dir target/plain
	mkdir -p work
	install -m 755 target/plain/$(TARGET)/release/kgrep work/kgrep-plain

bench: plain
	sh scripts/fetch.sh
	python3 scripts/bench.py $(RUNS)

quick:
	$(MAKE) bench RUNS=3

suite: build plain
	sh scripts/fetch.sh
	python3 scripts/suite.py $(RUNS)

languages: build plain
	sh scripts/fetch.sh
	python3 scripts/languages.py

test:
	cargo test --locked

ripgrep-tests: build
	sh scripts/fetch.sh
	sh scripts/ripgrep.sh

verify:
	cargo build --profile verify --locked

dist: build
	rm -rf target/dist
	mkdir -p target/dist/kgrep
	cp target/release/kgrep LICENSE UNICODE-LICENSE.txt THIRD-PARTY-NOTICES.md target/dist/kgrep/
	[ -n "$(STATIC)" ] || { echo "a release needs the static C library, libc.a" >&2; exit 1; }
	cp licenses/GLIBC.txt target/dist/kgrep/
	[ ! -f /usr/share/common-licenses/LGPL-2.1 ] || cp /usr/share/common-licenses/LGPL-2.1 target/dist/kgrep/
	python3 scripts/licenses.py target/dist/kgrep/crates
	cd target/dist && tar --owner=0 --group=0 --numeric-owner -czf kgrep-x86_64-linux.tar.gz kgrep && sha256sum kgrep-x86_64-linux.tar.gz > kgrep-x86_64-linux.tar.gz.sha256

clean:
	rm -rf target work
