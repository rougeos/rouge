T=$(git rev-parse --show-toplevel); uname -m; nproc; s=$SECONDS
D=$T/build/compositor-libs; mkdir -p "$D/rpms" "$D/root"
( set -e; dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
cd "$D/root"; for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
for l in usr/lib64/*.so*; do if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi; done
sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
cd "$T/desktop/compositor"; CARGO_TARGET_DIR=$T/build/ct cargo build --locked --release --features test-hooks --bin rouge-compositor --example probe-client ) > /tmp/comp.log 2>&1 && echo "PASS build of the compositor, $((SECONDS - s)) s" || { grep -E "^error" -A8 /tmp/comp.log | head -40; tail -5 /tmp/comp.log; echo "FAIL build of the compositor"; exit 1; }
export LD_LIBRARY_PATH=$D/root/usr/lib64 CARGO_TARGET_DIR=$T/build/ct
cd "$T/desktop/compositor"; one=0
for t in banner-cost; do python3 -I test/$t.py --target $T/build/ct/release > /tmp/$t.log 2>&1 || { one=1; echo "FAIL $t"; }; tail -40 /tmp/$t.log | cut -c1-500; done
[ $one = 0 ] && echo "PASS read, 1 passed, 0 failed" || exit 1
