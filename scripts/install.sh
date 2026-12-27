#!/bin/sh
# Installs kgrep: curl -fsSL https://raw.githubusercontent.com/giammirove/kgrep/main/scripts/install.sh | sh
#
# KGREP_INSTALL_DIR  where to put it (default: ~/.local/bin)
# KGREP_VERSION      a release such as v0.1.0 (default: the latest)
set -eu

fail() {
	echo "kgrep: $*" >&2
	exit 1
}

main() {
	dir=${KGREP_INSTALL_DIR:-$HOME/.local/bin}
	url=${KGREP_URL:-https://github.com/giammirove/kgrep/releases}
	file=kgrep-x86_64-linux.tar.gz
	if [ -n "${KGREP_VERSION:-}" ]; then url=$url/download/$KGREP_VERSION; else url=$url/latest/download; fi

	[ "$(uname -s)" = Linux ] || fail "only Linux is supported"
	case $(uname -m) in x86_64 | amd64) ;; *) fail "only x86-64 processors are supported" ;; esac
	for flag in avx2 bmi2 fma; do
		grep -qw "$flag" /proc/cpuinfo || fail "this processor has no $flag, which kgrep needs"
	done
	for tool in curl tar gzip sha256sum; do
		command -v "$tool" >/dev/null || fail "$tool is needed to install"
	done

	tmp=$(mktemp -d)
	trap 'rm -rf "$tmp"' EXIT
	trap 'exit 1' HUP INT TERM
	echo "Downloading $url/$file"
	curl -fsSL --retry 3 -o "$tmp/$file" "$url/$file" || fail "the download failed"
	curl -fsSL --retry 3 -o "$tmp/$file.sha256" "$url/$file.sha256" || fail "the checksum download failed"
	(cd "$tmp" && sha256sum -c "$file.sha256" >/dev/null 2>&1) || fail "the checksum doesn't match, nothing was installed"
	tar -xzf "$tmp/$file" -C "$tmp"
	version=$("$tmp/kgrep/kgrep" --version) || fail "the program doesn't start here (it needs glibc 2.35 or later), nothing was installed"

	mkdir -p "$dir"
	# Copy next to the target first, so a running kgrep is replaced in one step.
	cp "$tmp/kgrep/kgrep" "$dir/.kgrep.new"
	chmod 755 "$dir/.kgrep.new"
	mv -f "$dir/.kgrep.new" "$dir/kgrep"
	echo "Installed $version in $dir/kgrep"
	case :$PATH: in
	*":$dir:"*) ;;
	*) echo "$dir is not in your PATH. Add this line to your shell's startup file:"
		echo "  export PATH=\"$dir:\$PATH\"" ;;
	esac
}

# Last, so that a download cut short runs nothing.
main
