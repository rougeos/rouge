#!/usr/bin/env bash
# T2975, a trial: t2975.sh PATH TRIALS LOADPROCESSES. In a hosted job, from kit/.
set -eu
kit=$PWD
if [ -n "${4:-}" ]; then
  # The framework built against the fork at its pin with a proposed patch (patches/rune/README.md).
  R=$kit/../build/rune-proposed; C=$kit/../build/rune-proposed.toml
  git clone -q --depth 1 --branch pin-2026-12-31a https://github.com/rougeos/rune "$R"
  git -C "$R" apply "$kit/patches/rune/proposed/$4.patch"
  [ -z "${T2975_DEBUG:-}" ] || git -C "$R" apply "$kit/packages/components/test/t2975-debug.patch"
  { echo '[patch."https://github.com/rougeos/rune"]'
    for c in $(grep -oE '^rune[a-z-]* = \{ git' Cargo.toml | cut -d' ' -f1); do echo "$c = { path = \"$R/crates/$c\" }"; done; } > "$C"
  cargo build -q --release -p kit-node-host --features test-hooks --config "$C"
  mkdir -p target/addon && cp target/release/libkit_node_host.so target/addon/kit_node_host.node
  git status --short Cargo.lock
fi
(cd packages/components/test/app && node "$kit/packages/cli/node/cli.mjs" build --entry longMenus.tsx --css app.css --out dist/long_menus.mjs)
if [ -z "${KIT_BUILT:-}" ] || [ "${KIT_BUILT}" != yes ]; then
set -e; T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
[ -n "$(ls "$D/rpms")" ] || dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" \
  libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm \
  libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
if [ ! -e "$D/root/done" ]; then
  cd "$D/root"
  for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  # A library link the packages leave dangling points at the copy in the image.
  for l in usr/lib64/*.so*; do
    if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
  done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
    usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
  touch done; cd "$T"
fi
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
(cd "$T/desktop/compositor" && cargo build --release --features test-hooks)
export KIT_COMPOSITOR=$(cd "$T/desktop/compositor" && cargo metadata --format-version 1 --no-deps | python3 -c "import json,sys;print(json.load(sys.stdin)['target_directory'])")/release/rouge-compositor
fi
cd "$kit"
eval "$(tests/lib/session.sh start 1)"
for i in $(seq 1 "$3"); do timeout 2400 sh -c 'while :; do :; done' & done
nproc
if [ "$1" = check ]; then
  # The check's own step, as long_menus.py runs it, $2 times.
  for i in $(seq 1 "$2"); do
    python3 -c 'import sys, tempfile; sys.path.insert(0, "packages/components/test"); import long_menus as m
for s in (False, True): m.run(tempfile.mkdtemp(), s, "400x300", (m.strips,))'
  done
else
  python3 packages/components/test/t2975_measure.py "$1" "$2" 2100
fi
kill $(jobs -p) 2>/dev/null || true
