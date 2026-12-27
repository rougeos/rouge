#!/usr/bin/env bash
# Trial (T1796), from kit/: the fork's popup-release-grab with the proposed patch, the trial app,
# then the same with the renderer's runtimes pinned to the keys they were made with.
set -uo pipefail
mkdir -p ../build
section() { echo; echo "######## $*"; }
# The compositor's development files (docs/remote.md, "Building the compositor there").
here=$PWD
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
set +e
cd "$here"; set -uo pipefail
if [ -f target/compositor/rouge-compositor ]; then
  export KIT_COMPOSITOR=$PWD/target/compositor/rouge-compositor; chmod +x "$KIT_COMPOSITOR"
else
  (cd ../desktop/compositor && CARGO_BUILD_JOBS=4 cargo build --release > ../../build/compositor.log 2>&1) || { grep -E "^error" -A 16 ../build/compositor.log | head -60; exit 1; }
  export KIT_COMPOSITOR=$(cd ../desktop/compositor && cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')/release/rouge-compositor
fi
ls -l "$KIT_COMPOSITOR" | wc -l
R=$PWD/../build/rune-proposed
git clone -q --depth 1 --branch popup-release-grab https://github.com/rougeos/rune "$R"
git -C "$R" log -1 --format='renderer: %h %s'
git -C "$R" apply "$PWD/patches/rune/proposed/command-switches.patch" "$PWD/patches/rune/proposed/control-letter-on-surfaces.patch" || exit 1
mkdir -p .cargo
{ echo '[patch."https://github.com/rougeos/rune"]'
  for c in rune rune-core rune-dbus rune-edit rune-gpu rune-image rune-kit-core rune-media-av rune-media-surface \
           rune-present rune-render-core rune-render-fx rune-text rune-transfer rune-window; do
    echo "$c = { path = \"$R/crates/$c\" }"; done; } >> .cargo/config.toml
build() { CARGO_BUILD_JOBS=4 crates/node-host/build-addon.sh > ../build/switch.log 2>&1 || { grep -E "^error" -A 16 ../build/switch.log | head -80; exit 1; }; }
trial() { (eval "$(tests/lib/session.sh start 1)" >/dev/null 2>&1; timeout 500 python3 trial-t1796/switch.py) 2>&1 | grep -E "PASS|FAIL|Traceback|Error|error|^ " | grep -v environ | head -100; }
section "build"
build
(cd packages/components/test/app && node ../../../cli/node/cli.mjs build --entry keySwitch.tsx --css app.css --out dist/keySwitch.mjs) | tail -1
section "the switch turned while they run"
trial
section "fault: without the patch for Control on popups and layer surfaces"
git -C "$R" apply -R "$PWD/patches/rune/proposed/control-letter-on-surfaces.patch" || exit 1
build
trial
git -C "$R" apply "$PWD/patches/rune/proposed/control-letter-on-surfaces.patch" || exit 1
section "fault: each runtime keeps the keys it was made with"
sed -i 's/key_platform_set: None,/key_platform_set: Some(crate::KeyPlatform::current()),/' "$R/crates/rune-runtime/src/runtime/input/focus_machine.rs"
git -C "$R" diff | grep -c "key_platform_set: Some(crate::KeyPlatform::current())"
build
trial
