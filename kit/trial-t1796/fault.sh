#!/usr/bin/env bash
# Trial (T1796), from kit/: the compositor's step with the file read at the start on the loop.
set -uo pipefail
mkdir -p ../build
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
cd "$T/desktop/compositor"; set -uo pipefail
python3 - <<'PY'
p="src/shortcut_key.rs"; s=open(p).read()
a='    thread::Builder::new().name("shortcut-key".into())'
assert s.count(a)==1
open(p,"w").write(s.replace(a,"    thread::sleep(wait);\n    if let Some(key) = chosen(&folder.join(NAME)) {\n        state.shortcut_key = key;\n    }\n"+a))
PY
git diff --stat
CARGO_BUILD_JOBS=4 cargo build --locked --profile checked --features test-hooks --bins --examples > "$T/build/fault-build.log" 2>&1 || { grep -E "^error" -A 16 "$T/build/fault-build.log" | head -60; exit 1; }
target=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
python3 -I test/headless-check.py --renderer pixman --only keyboard_layout --target "$target/checked" > "$T/build/fault.log" 2>&1; echo "exit $?"
grep -E "T1796|^FAIL|[0-9]+ failed|Traceback" "$T/build/fault.log" | tail -20
