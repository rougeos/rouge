#!/usr/bin/env bash
# xwayland-satellite's own tests, on the release the image pins with our patches
# applied (os/elements/rouge/xwayland-satellite.bst). Not part of any image
# build. Run it at each move of the pin or of a patch, on a hosted runner:
#
#   kit/tests/tools/remote run --hosted BRANCH -- 'bash ../os/tests/satellite-upstream.sh'
#
# Tests that can still fail one at a time, and why (seen 2026-12-26, T919):
# copy_from_wayland, incr_copy_from_wayland and wayland_then_x11_clipboard_owner,
# with "Did not get any X11 events". It is the program's fault, not a short wait:
# an X event that the library reads while the program waits for a reply stays in
# the library's queue, and the program then sleeps on its sockets until something
# else wakes it. One of the three failed with its wait raised from 0.1 to 5 s; all
# three fail every time with the program held 0.3 s between its two requests for
# the clipboard, and pass when it looks at the queue again before it sleeps.
# Others wait 50 or 100 ms by the clock and can fail on a busy machine
# (primary_output, "surface role was wrong: None").
#
# One test at a time. Rust, Xwayland and the libraries are the runner's Fedora
# ones, not freedesktop-sdk's: this tests the program's logic, and X1 to X3 test
# what is in the image. A packaged Xwayland that is not there is unpacked, with
# no root, under a folder of the script's own.
set -euo pipefail
top=$(git -C "$(pwd)" rev-parse --show-toplevel)
pin=$(sed -n 's/^  ref: .*-g\([0-9a-f]\{40\}\)$/\1/p' "$top/os/elements/rouge/xwayland-satellite.bst")
w=$(mktemp -d)
git clone -q https://github.com/Supreeeme/xwayland-satellite.git "$w/src"
git -C "$w/src" -c advice.detachedHead=false checkout -q "$pin"
for p in "$top"/os/patches/xwayland-satellite/*.patch; do git -C "$w/src" apply "$p"; done

r=$w/root
mkdir -p "$w/rpm" "$r" "$w/bin"
dnf -y -q --setopt=cachedir="$w/cache" --setopt=system_cachedir="$w/cache" --setopt=logdir="$w/log" \
  --setopt=install_weak_deps=False download --resolve --destdir "$w/rpm" \
  xorg-x11-server-Xwayland xkbcomp xcb-util-cursor-devel libxcb-devel > "$w/dnf.txt" 2>&1 || { tail -5 "$w/dnf.txt"; exit 1; }
for f in "$w"/rpm/*.rpm; do rpm2archive - < "$f" | tar -xz -C "$r" 2>/dev/null || echo "not unpacked: $f"; done
# The unpacked packages come first, where the machine has none of its own.
x=$(command -v Xwayland || echo "$r/usr/bin/Xwayland")
if [ "$x" = "$r/usr/bin/Xwayland" ] && ! [ -x /usr/bin/xkbcomp ]; then
  # Xwayland starts its keyboard compiler from /usr/bin, where nothing can be
  # put without root: this copy looks in /tmp/xkb.
  mkdir -p /tmp/xkb && cp "$r/usr/bin/xkbcomp" /tmp/xkb/
  python3 -I -c 'import sys; p = sys.argv[1]; b = open(p, "rb").read(); open(p, "wb").write(b.replace(b"/usr/bin\0", b"/tmp/xkb\0"))' "$x"
fi
if [ -d "$r/usr/lib64/pkgconfig" ]; then
  sed -i "s#^prefix=.*#prefix=$r/usr#" "$r"/usr/lib64/pkgconfig/*.pc
fi
export PKG_CONFIG_PATH=$r/usr/lib64/pkgconfig:$r/usr/share/pkgconfig
export BINDGEN_EXTRA_CLANG_ARGS="-I$r/usr/include" LD_LIBRARY_PATH=$r/usr/lib64
export RUSTFLAGS="-L native=$r/usr/lib64 -C link-arg=-Wl,-rpath-link,$r/usr/lib64"

# Started with no authority file Xwayland admits its user by name. As our unit
# does (os/services/x11), the tests' server is started with -ac.
printf '#!/bin/sh\nexec %s -ac "$@"\n' "$x" > "$w/bin/Xwayland"
chmod 755 "$w/bin/Xwayland"
export PATH=$w/bin:$PATH
XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_RUNTIME_DIR
# Where Rust comes through rustup, the toolchain is the one kit names: the
# satellite's own folder names none.
if tc=$(cd "$top/kit" && rustup show active-toolchain 2>/dev/null); then
  export RUSTUP_TOOLCHAIN=${tc%% *}
fi
cd "$w/src"
CARGO_TARGET_DIR=$w/target cargo test --release --locked --no-fail-fast -- --test-threads=1
