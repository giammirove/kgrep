#!/bin/sh
# Get what the port is compared with. Every download is pinned and checksummed.
#   ripgrep  official release build, and its source for the tests
#   tree     Blood's source at the commit this port was made from; also the code tree to search
#   blood    Blood's compiler, which builds the original bgrep from that commit. The bgrep 0.1.9
#            release is 12 days older and slower, so comparing with it would be unfair.
set -eu
cd "$(dirname "$0")/.."; mkdir -p work; cd work
get() { # name url sha256
	[ -f "$1.ok" ] && return
	echo "downloading $1"
	curl -fsSL --retry 3 -o "$1.tgz" "$2"
	echo "$3  $1.tgz" | sha256sum -c --quiet
	rm -rf "$1"; mkdir "$1"; tar xzf "$1.tgz" -C "$1" $4; rm "$1.tgz"; touch "$1.ok"
}
get ripgrep https://github.com/BurntSushi/ripgrep/releases/download/16.0.0/ripgrep-16.0.0-x86_64-unknown-linux-musl.tar.gz \
	54268ab4643c00a290a29b0086066d64b3f56236dd805ec64629a86f9bd29fd0 --strip-components=1
get ripgrep-src https://github.com/BurntSushi/ripgrep/archive/669cb4c755db20b26c3af3d923c042ae224c7496.tar.gz \
	21002cba547651acf2ffb2f1e90010ee9533df3ce8819b171378d55a4f5953fd --strip-components=1
get tree https://github.com/anomalyco/blood/archive/1a0f516d981d5c772d5b00202f65be3b452097f2.tar.gz \
	e4df03f85dfef9c2591566b4c745e97ceb707394097cc65a974e98516636438c --strip-components=1
get blood https://github.com/anomalyco/blood/releases/download/v0.0.25/blood-0.0.25-linux-x86_64.tar.gz \
	0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84 ""
if [ ! -x bgrep ]; then
	command -v clang >/dev/null || { echo "Blood's compiler needs clang and lld, version 16 or newer" >&2; exit 1; }
	echo "building the original bgrep"
	W=$PWD; (cd tree && XDG_CACHE_HOME="$W/cache" "$W/blood/blood" build bgrep.main -o "$W/bgrep" </dev/null)
fi
