# TEMPORARY (T3023): run from kit/ in a hosted job.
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
cd "$T/desktop/compositor"   # then: cargo build --release, or its checks (with `--features test-hooks`)
cargo build --locked --profile checked --features test-hooks --bin rouge-compositor --example probe-client 2>&1 | tail -3
set +e
export KIT_COMPOSITOR=$T/desktop/compositor/target/checked/rouge-compositor
cd "$T/kit"
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { tail -30 /tmp/addon.log; exit 1; }
mkdir -p target/addon; (cd ../desktop/system && cargo build --release --locked -q --bin kit-system) && install -m 755 ../desktop/system/target/release/kit-system target/addon/ || echo "FAIL no system helper"
packages/components/test/behaviour.sh --only link-question > /tmp/b.log 2>&1 || true
grep -E "^(PASS|FAIL|UNJUDGED)" /tmp/b.log | cut -c1-600; tail -25 /tmp/b.log | cut -c1-300
eval "$(tests/lib/session.sh start 1)"
python3 ../desktop/apps/shell-questions/test/repro_3023.py
