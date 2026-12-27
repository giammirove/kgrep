.PHONY: help build bench quick suite test ripgrep-tests verify dist clean
RUNS ?= 11

help:
	@echo "make bench          build everything, make the test data, compare all three"
	@echo "make quick          the same with 3 runs per search"
	@echo "make suite          ripgrep's own benchmark suite on all three (5 GB of data)"
	@echo "make build          only build target/release/kgrep"
	@echo "make test           unit tests"
	@echo "make ripgrep-tests  run ripgrep's own tests on ripgrep, bgrep and kgrep"
	@echo "make verify         build target/verify/kgrep, which checks every skipped bounds check"
	@echo "make dist           pack the program for a release, in target/dist"
	@echo "make clean          delete the build, downloads and test data"

build:
	cargo build --release --locked

bench: build
	sh scripts/fetch.sh
	python3 scripts/bench.py $(RUNS)

quick:
	$(MAKE) bench RUNS=3

suite: build
	sh scripts/fetch.sh
	python3 scripts/suite.py $(RUNS)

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
	python3 scripts/licenses.py target/dist/kgrep/crates
	cd target/dist && tar --owner=0 --group=0 --numeric-owner -czf kgrep-x86_64-linux.tar.gz kgrep && sha256sum kgrep-x86_64-linux.tar.gz > kgrep-x86_64-linux.tar.gz.sha256

clean:
	rm -rf target work
