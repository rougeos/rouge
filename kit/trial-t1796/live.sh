#!/usr/bin/env bash
# Trial (T1796), from kit/: the command-key check with three faults put in one by one, and the first
# frame with and without the watch of the desktop's key.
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
  (cd ../desktop/compositor && CARGO_BUILD_JOBS=4 cargo build --release --features test-hooks > ../../build/compositor.log 2>&1) || { grep -E "^error" -A 16 ../build/compositor.log | head -60; exit 1; }
  export KIT_COMPOSITOR=$(cd ../desktop/compositor && cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')/release/rouge-compositor
fi
ls -l "$KIT_COMPOSITOR" | wc -l
build() { CARGO_BUILD_JOBS=4 crates/node-host/build-addon.sh > ../build/live.log 2>&1 || { grep -E "^error" -A 16 ../build/live.log | head -80; exit 1; }; }
bundles() { (cd packages/components/test/app && for e in commandKey controlChords; do node ../../../cli/node/cli.mjs build --entry $e.tsx --css app.css --out dist/$e.mjs | tail -1; done); }
judge() { (eval "$(tests/lib/session.sh start 1)" >/dev/null 2>&1; timeout 600 python3 packages/components/test/command_key.py) > ../build/judge.log 2>&1; grep -E "^FAIL|^PASS: |Traceback" ../build/judge.log | head -30; echo "passed lines: $(grep -c ^PASS\  ../build/judge.log)"; }
section "build"
build; bundles
cp target/addon/kit_node_host.node ../build/with.node
section "clean"
judge
section "fault: the app's code is not told of a change"
sed -i 's/if (m.t === "commandkey") return commandLogoChanged();/if (m.t === "commandkey") return;/' packages/react/src/reconciler.ts
git diff --stat; bundles; judge
git checkout -q packages/react/src/reconciler.ts; bundles
section "fault: the renderer is not told"
sed -i 's/rune_core::keys::set_command_is_logo(!is_control);/let _ = 0;/' crates/backend-rune/src/shortcut_key.rs
git diff --stat; build; judge
git checkout -q crates/backend-rune/src/shortcut_key.rs
section "fault: the start waits for the portal"
python3 - <<'PY'
p="crates/backend-rune/src/shortcut_key.rs"; s=open(p).read()
a="    let mut was_control = false;"
assert a in s
open(p,"w").write(s.replace(a,"    std::thread::sleep(std::time::Duration::from_secs(5));\n"+a))
PY
git diff --stat; build; judge
git checkout -q crates/backend-rune/src/shortcut_key.rs
section "first frame, with the watch and without it"
sed -i 's/let _shortcut_key = w.is_command_logo.then(|| shortcut_key::follow(app.handle()));/let _ = shortcut_key::follow;/' crates/backend-rune/src/lib.rs
git diff --stat; build
cp target/addon/kit_node_host.node ../build/without.node
git checkout -q crates/backend-rune/src/lib.rs
(eval "$(tests/lib/session.sh start 1)" >/dev/null 2>&1; timeout 600 python3 trial-t1796/first_frame.py)
