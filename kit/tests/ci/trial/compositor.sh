#!/usr/bin/env bash
# Trial only (T1111): our compositor, built in the check container.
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
( cd "$T/desktop/compositor"; s=$(date +%s); cargo build --locked --profile checked --bin rouge-compositor >/tmp/c.log 2>&1 || { tail -30 /tmp/c.log; exit 1; }; echo "== compositor built in $(( $(date +%s) - s )) s" )
mkdir -p "$T/kit/target/compositor"; cp "$T/desktop/compositor/target/checked/rouge-compositor" "$T/kit/target/compositor/"; touch "$T/kit/target/compositor/required"
unset LD_LIBRARY_PATH LIBRARY_PATH PKG_CONFIG_PATH; cd "$T/kit"; ldd target/compositor/rouge-compositor | grep "not found" || echo "== all its libraries are in the container"
