#!/bin/bash
# T1543, a trial that never lands: builds the module and the compositor, and runs long_menus.py.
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

(cd "$T/desktop/compositor" && cargo build --release --locked 2>&1 | tail -3)
export KIT_COMPOSITOR=$(cd "$T/desktop/compositor" && cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')/release/rouge-compositor
unset LD_LIBRARY_PATH_SAVED
cd "$T/kit"
crates/node-host/build-addon.sh 2>&1 | tail -3
(cd packages/components/test/app && timeout 120 node ../../../cli/node/cli.mjs build --entry longMenus.tsx --css app.css --out dist/long_menus.mjs)
eval "$(tests/lib/session.sh start 1)"
trap "tests/lib/session.sh stop" EXIT
rc=0
KIT_T1543_WIRE=1 OS_PAINTER=cpu timeout 900 python3 packages/components/test/long_menus.py || rc=$?
cp -r tests/results/overlay-surfaces "$KIT_JOB_FILES/logs"
exit $rc
