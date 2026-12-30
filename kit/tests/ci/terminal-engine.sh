#!/usr/bin/env bash
# Builds libghostty-vt, the terminal control's engine (docs/terminal.md), with the official Zig
# release, from the release archives and with the switches of os/elements/rouge/libghostty-vt.bst.
# Everything fetched is pinned by a sum; nothing is installed. Prints the folder to give as
# KIT_VT_PREFIX. Linux, arm64 or x86_64.
#
#   eval "$(bash tests/ci/terminal-engine.sh)"   # from kit/
set -euo pipefail

kit=$(cd "$(dirname "$0")/../.." && pwd)
work=${KIT_VT_WORK:-$kit/target/vt}
arch=$(uname -m)
case $arch in
  aarch64) zig_sum=a1546d5646eb184437918d6635ca6b762a0e889eac09cef720ee7a1ed3fe7795 ;;
  x86_64) zig_sum=3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a ;;
  *) echo "terminal-engine: no Zig is pinned for $arch" >&2; exit 2 ;;
esac
zig=zig-$arch-linux-0.17.1
release=https://release.files.ghostty.org/libghostty-vt/1.1.0

fetch() { # url sha256 file
  [ -f "$3" ] || curl -fsSL --retry 3 -o "$3" "$1"
  echo "$2  $3" | sha256sum -c - >&2
}

if [ ! -f "$work/out/lib/libghostty-vt.a" ]; then
  mkdir -p "$work"
  fetch "https://ziglang.org/download/0.17.1/$zig.tar.xz" "$zig_sum" "$work/zig.tar.xz"
  fetch "$release/libghostty-vt-1.1.0.tar.gz" e6bc7f1299b57c74c61fbf8d8a05cc102974d0a848731dae568bb7a362eee570 "$work/vt.tar.gz"
  fetch "$release/libghostty-vt-1.1.0-deps.tar.gz" a4165a3ad16193a0740eb77d1b1379d43cfd90f42d42a89bf74ce21794eb5ac8 "$work/vt-deps.tar.gz"
  for f in zig.tar.xz vt.tar.gz vt-deps.tar.gz; do tar -C "$work" -xf "$work/$f"; done
  (cd "$work/libghostty-vt-1.1.0" && ZIG_GLOBAL_CACHE_DIR="$work/cache" "$work/$zig/zig" build --prefix "$work/out" --prefix-lib-dir lib \
    --system "$work/libghostty-vt-1.1.0-deps" -Demit-lib-vt -Dsimd=false -Dcpu=baseline -Dvt-features=-kitty-graphics -Doptimize=ReleaseSafe) >&2
fi
echo "export KIT_VT_PREFIX=$work/out"
