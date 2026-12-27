#!/bin/bash
# T1927's trial on a hosted runner (never on main): the libraries the compositor links, the compositor
# with the trial's switches, the toolkits' packages, then away.py. The exit code is away.py's.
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
cargo build --locked --profile checked --bin rouge-compositor --example probe-client 2>&1 | tail -5
[ "${PIPESTATUS[0]}" = 0 ] || { echo "FAIL: the build"; exit 1; }
K=$T/build/toolkits
bash test/toolkits/fetch.sh "$K"
code=0
run() { dbus-run-session -- python3 test/toolkits/away.py --root "$K/root" --target target/checked "$@" 2>&1 | grep -v "^dbus-daemon\|^SpiRegistry"; [ "${PIPESTATUS[0]}" = 0 ] || code=1; }
if [ "${1:-}" = more ]; then
  for m in menu-kept menu-refused menu-kept-front menu-refused-front; do run --only gtk4,qt-widgets,firefox --more "$m"; done
  run --only gtk4,gtk3,qt-widgets,firefox,chromium --more typed
else
  run "$@"
fi
exit $code
