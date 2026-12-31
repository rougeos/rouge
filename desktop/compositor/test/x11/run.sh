#!/usr/bin/env bash
# The check of two X11 apps (apart.py) against the bridge that the image ships:
# xwayland-satellite at the pin of its element under os/, with the patches there,
# started with the options of the base's unit (T1784; os/docs/x11-apps.md). All
# three are read from os/, so that nothing is pinned twice.
#
#   run.sh COMPOSITOR [WORK]     WORK is build/x11-check by default
#
# First two apps on two servers, which must be apart; then both on one server,
# where every "cannot" must fail, so that the check is seen to find what it is for.
#
# Ends 0 with a PASS line last, 1 with a FAIL line, and 0 with one UNJUDGED line
# where something that is not ours is missing: a package, the bridge's source or
# its crates cannot be fetched, or the X server here lacks what the check uses.
# X server and libraries are the machine's own, not the image's.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
top=$(git -C "$here" rev-parse --show-toplevel)
unjudged() { echo "UNJUDGED x11: $*"; exit 0; }
red() { echo "FAIL x11: $*"; exit 1; }

[ $# -ge 1 ] || { echo "usage: run.sh COMPOSITOR [WORK]" >&2; exit 2; }
[ -x "$1" ] || red "no compositor at $1"
compositor=$(realpath "$1")
work=${2:-$top/build/x11-check}
mkdir -p "$work" && work=$(realpath "$work") || red "no folder to work in"
began=$SECONDS

# What the machine has.
for tool in Xwayland xkbcomp pkg-config python3 cargo git; do
  command -v "$tool" >/dev/null || unjudged "no $tool here"
done
for library in xcb xcb-cursor; do
  pkg-config --exists "$library" || unjudged "no $library to build the bridge with"
done
options=$(Xwayland -help 2>&1)
case $options in *-listenfd*) ;; *) unjudged "this X server takes no socket (-listenfd)" ;; esac
xserver=$(Xwayland -version 2>&1 | sed -n 's/.*Xwayland Version \([0-9.]*\).*/\1/p')

# What the base says.
element=$top/os/elements/rouge/xwayland-satellite.bst
unit=$top/os/services/x11/units/rouge-x11@.service
repo=$(sed -n 's/^  url: github:\(.*\)$/\1/p' "$element")
pin=$(sed -n 's/^  ref: .*-g\([0-9a-f]\{40\}\)$/\1/p' "$element")
[ -n "$repo" ] && [ "${#pin}" = 40 ] || red "the element's source is not written as this script reads it: $element"
grep -q '^ExecStart=.*xwayland-satellite :0 -listenfd 3' "$unit" || red "the unit does not start the bridge as this script reads it: $unit"
args=$(sed -n 's/^ExecStart=.* -listenfd 3 *//p' "$unit")

# The bridge. A fetch gets two tries, each with an end.
fetch() { timeout -k 5 90 "$@" || { sleep 3; timeout -k 5 90 "$@"; }; }
rm -rf "${work:?}/src"
git init -q "$work/src" || red "no folder for the bridge's source"
cd "$work/src" || red "no folder for the bridge's source"
fetch git fetch -q --depth 1 "https://github.com/$repo" "$pin" || unjudged "the bridge's source cannot be fetched"
git -c advice.detachedHead=false checkout -q FETCH_HEAD || red "the bridge's source cannot be laid out"
patches=0
for patch in "$top"/os/patches/xwayland-satellite/*.patch; do
  [ -e "$patch" ] || continue
  git apply "$patch" || red "a patch does not apply: ${patch##*/}"
  patches=$((patches + 1))
done
# The desktop's own toolchain: the bridge's folder names none.
RUSTUP_TOOLCHAIN=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$top/desktop/compositor/rust-toolchain.toml")
export RUSTUP_TOOLCHAIN CARGO_TARGET_DIR=$work/target
fetch cargo fetch -q --locked || unjudged "the bridge's crates cannot be fetched"
# As the base builds it, but not optimized: that halves the build (50 s to 24 s on the
# workflow's runner), and nothing here depends on the bridge's speed.
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 cargo build --release --locked --offline --bin xwayland-satellite > "$work/build.log" 2>&1 \
  || { tail -30 "$work/build.log"; red "the bridge does not build"; }
printf '#!/bin/sh\nexec "%s" "$@" %s\n' "$work/target/release/xwayland-satellite" "$args" > "$work/bridge"
chmod 755 "$work/bridge"
echo "--- the bridge: ${pin:0:9} with $patches patches, options \"$args\", in $((SECONDS - began)) s; Xwayland $xserver"

# The check. Its sockets are in the machine's runtime folder, or in /tmp: under the
# checkout their paths could pass a socket's limit of 107 bytes.
[ -d "${XDG_RUNTIME_DIR:-}" ] || unset XDG_RUNTIME_DIR
# Both at the same time, each with a compositor and X servers of its own: most of a
# run is waiting for keys that must not come.
run() { timeout -k 5 150 python3 -B "$here/apart.py" --compositor "$compositor" --satellite "$work/bridge" "$@"; }
run > "$work/two.log" 2>&1 &
two=$!
run --one-server > "$work/one.log" 2>&1 &
one=$!
wait "$two"; two=$?
wait "$one"; one=$?
# The app that a link goes to comes to the front (link.py, T2879): with the portal's word, and without it,
# where it must not.
link() { timeout -k 5 150 python3 -B "$here/link.py" --compositor "$compositor" --satellite "$work/bridge" "$@"; }
link > "$work/link.log" 2>&1 || { cat "$work/link.log"; red "the app a link goes to"; }
link --without > "$work/link-without.log" 2>&1 || { cat "$work/link-without.log"; red "the app a link goes to, without the portal's word"; }
# And the way back to the desktop from an app in full screen with the keyboard grabbed (way.py, T107).
timeout -k 5 100 python3 -B "$here/way.py" --compositor "$compositor" --satellite "$work/bridge" > "$work/way.log" 2>&1 \
  || { cat "$work/way.log"; red "the way back from an X11 app"; }
echo "--- the way back"; cat "$work/way.log"
echo "--- a link's app"; cat "$work/link.log"; echo "--- without the portal's word"; cat "$work/link-without.log"
echo "--- two servers"; cat "$work/two.log"
echo "--- one server"; cat "$work/one.log"
[ "$two" = 0 ] || red "two servers: ended with $two, Xwayland $xserver"
[ "$one" = 0 ] || red "one server: ended with $one, Xwayland $xserver"
grep -h '^UNJUDGED' "$work/two.log" "$work/one.log" | head -1 | grep . && exit 0
echo "PASS x11: two X11 apps on two servers are apart, and on one server they are not; a link's app comes to the front; Xwayland $xserver, $((SECONDS - began)) s"
