# TEMPORARY (T2623): builds, fetches Orca and walks. From kit/: bash packages/components/test/choice_walk.sh
K=$(pwd); T=$(git rev-parse --show-toplevel)
[ "${KIT_BUILT:-}" = yes ] || KIT_ADDON_FEATURES="test-hooks" crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { tail -20 /tmp/addon.log; exit 1; }
[ -x target/release/vinput ] || cargo build -q --release -p vinput
D=$T/build/compositor-libs; mkdir -p "$D/rpms" "$D/root"
dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null 2>&1
( cd "$D/root"; for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null
  for l in usr/lib64/*.so*; do if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi; done )
export LD_LIBRARY_PATH=$D/root/usr/lib64
if [ ! -x target/compositor/rouge-compositor ]; then
  ( export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig LIBRARY_PATH=$D/root/usr/lib64
    cd "$T/desktop/compositor" && cargo build -q --locked --profile checked --features test-hooks --bin rouge-compositor && mkdir -p "$K/target/compositor" && cp target/checked/rouge-compositor "$K/target/compositor/" ) > /tmp/comp.log 2>&1 || { tail -20 /tmp/comp.log; exit 1; }
fi
if [ "${BEFORE:-}" = 1 ]; then git fetch -q --depth 1 origin kit/joint-73 && git show FETCH_HEAD:kit/packages/components/src/selectable.ts > packages/components/src/selectable.ts; echo "BEFORE: the selection as on kit/joint-73"; fi
(cd packages/components/test/app && node "$K/packages/cli/node/cli.mjs" build --entry readerChoice.tsx --css app.css --out dist/readerChoice.mjs) > /tmp/app.log 2>&1 || { tail -20 /tmp/app.log; exit 1; }
git fetch -q --depth 1 origin kit/reader-audit && git show FETCH_HEAD:kit/tests/tools/orca-walk.py > /tmp/orca_walk.py
git show FETCH_HEAD:kit/tests/tools/orca-walk.sh | sed -n '/^# Orca from Fedora/,/^echo "Orca:/p' > /tmp/orca.sh
. /tmp/orca.sh
eval "$(tests/lib/session.sh start 1 pixman assistive)"
ORCA_WALK=/tmp/orca_walk.py timeout 900 python3 packages/components/test/choice_walk.py table list grid 2>&1 | cut -c1-1500
tests/lib/session.sh stop
