#!/usr/bin/env bash
# Builds libghostty-vt, the terminal control's engine (docs/terminal.md), with the official Zig
# release, from the release archives and with the switches of os/elements/rouge/libghostty-vt.bst.
# Everything fetched is pinned by a sum; nothing is installed. Prints the folder to give as
# KIT_VT_PREFIX. Linux (arm64 or x86_64), or macOS (arm64) in a hosted job.
#
#   eval "$(bash tests/ci/terminal-engine.sh)"   # from kit/
set -euo pipefail

kit=$(cd "$(dirname "$0")/../.." && pwd)
work=${KIT_VT_WORK:-$kit/target/vt}
arch=$(uname -m)
case $(uname -s)-$arch in
  Linux-aarch64) os=aarch64-linux; zig_sum=a1546d5646eb184437918d6635ca6b762a0e889eac09cef720ee7a1ed3fe7795 ;;
  Linux-x86_64) os=x86_64-linux; zig_sum=3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a ;;
  Darwin-arm64) os=aarch64-macos; zig_sum=75f1bc7a1e9852f17ec9a0c1895f767c4ec56d46bc8a834920eece1d0359dd8d ;;
  *) echo "terminal-engine: no Zig is pinned for $(uname -s) $arch" >&2; exit 2 ;;
esac
zig=zig-$os-0.17.1
release=https://release.files.ghostty.org/libghostty-vt/1.1.0

fetch() { # url sha256 file
  [ -f "$3" ] || curl -fsSL --retry 3 -o "$3" "$1"
  if command -v sha256sum >/dev/null; then echo "$2  $3" | sha256sum -c - >&2; else echo "$2  $3" | shasum -a 256 -c - >&2; fi
}

if [ ! -f "$work/out/lib/libghostty-vt.a" ]; then
  mkdir -p "$work"
  fetch "https://ziglang.org/download/0.17.1/$zig.tar.xz" "$zig_sum" "$work/zig.tar.xz"
  fetch "$release/libghostty-vt-1.1.0.tar.gz" e6bc7f1299b57c74c61fbf8d8a05cc102974d0a848731dae568bb7a362eee570 "$work/vt.tar.gz"
  fetch "$release/libghostty-vt-1.1.0-deps.tar.gz" a4165a3ad16193a0740eb77d1b1379d43cfd90f42d42a89bf74ce21794eb5ac8 "$work/vt-deps.tar.gz"
  for f in zig.tar.xz vt.tar.gz vt-deps.tar.gz; do tar -C "$work" -xf "$work/$f"; done
  (cd "$work/libghostty-vt-1.1.0" && ZIG_GLOBAL_CACHE_DIR="$work/cache" "$work/$zig/zig" build --prefix "$work/out" --prefix-lib-dir lib \
    --system "$work/libghostty-vt-1.1.0-deps" -Demit-lib-vt -Dsimd=false -Dcpu=baseline -Dvt-features=-kitty-graphics -Doptimize=ReleaseSafe) >&2
  # A member that says nothing of the stack makes GNU ld mark the whole module's executable: say
  # it for the member, as the image's element does. A member may be named with a folder.
  if [ "$(uname -s)" = Linux ]; then
    (cd "$work/out/lib" && for member in $(ar t libghostty-vt.a | grep 'compiler_rt' || true); do
      echo "terminal-engine: no executable stack for $member"
      ar p libghostty-vt.a "$member" > rt.o
      objcopy --add-section .note.GNU-stack=/dev/null --set-section-flags .note.GNU-stack=contents,readonly rt.o
      ar d libghostty-vt.a "$member" && mv rt.o "$(basename "$member")" && ar rs libghostty-vt.a "$(basename "$member")" && rm "$(basename "$member")"
    done) >&2
  fi
fi
echo "export KIT_VT_PREFIX=$work/out"
