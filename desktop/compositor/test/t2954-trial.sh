#!/usr/bin/env bash
# TEMPORARY (T2954): the step alone, many times. Run from kit/ in a hosted job.
set -e
cd "$(git rev-parse --show-toplevel)"
T=$PWD; D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" \
  libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm \
  libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
(cd "$D/root"; for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
 for l in usr/lib64/*.so*; do
   if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
 done
 sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
   usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true)
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
cd desktop/compositor
cargo build --locked --profile checked --features test-hooks --bins --examples 2>&1 | tail -3
