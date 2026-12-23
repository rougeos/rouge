# T490, a trial: a window that is all material on our compositor, with its shadow, against the canvas's drawing of it: with no shadow, with the shadow under it (before), and outside only (after).
K=$PWD
[ "${KIT_BUILT:-no}" = yes ] || crates/node-host/build-addon.sh > /tmp/b.log 2>&1 || { tail -20 /tmp/b.log; exit 1; }
for v in match:"Material: the compositor's match" before:"Material: before" after:"Material: after"; do
  timeout 300 node packages/canvas/node/cli.mjs snapshot apps/prototypes --only "${v#*:}" --scale 1 --out /tmp/snap-${v%%:*} | tail -1
done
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
cd "$T/desktop/compositor"
cargo build --locked --profile checked --bins --examples > /tmp/comp.log 2>&1 || { grep -E '^error' -A 12 /tmp/comp.log | head -40; exit 1; }
for v in match before after; do echo "== canvas: $v"; timeout 200 python3 -I test/material-look.py --out /tmp/out-$v --match /tmp/snap-$v --renderer gles,pixman 2>&1 | grep -E 'MATCH|FAIL|Error|error' ; mkdir -p "$KIT_JOB_FILES"; cp -r /tmp/out-$v "$KIT_JOB_FILES/"; done
