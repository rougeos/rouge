# TEMPORARY (T2623): the checks the change touches, then the new ones without it. From kit/.
parts=assistive,lists,tables,icon-grid,row-menu,table-open,initial-selection,given-selection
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
echo "== types"; npm run typecheck 2>&1 | tail -15; echo "types exit ${PIPESTATUS[0]}"
echo "== translations"; node packages/cli/node/cli.mjs intl check --all 2>&1 | grep -E "components|broken: [1-9]| [1-9][0-9]* (broken|missing|stale)" | head; echo "intl exit ${PIPESTATUS[0]}"
echo "== package tests"; (cd packages/components && node --test test/*.test.mjs 2>&1 | grep -E "^ℹ (tests|pass|fail)|^✖" | head -20)
echo "== behaviour"; eval "$(tests/lib/session.sh start 1 pixman)"
bash packages/components/test/behaviour.sh --only $parts > /tmp/b.log 2>&1; echo "behaviour exit $?"
echo "PASS $(grep -cE '^PASS' /tmp/b.log) FAIL $(grep -cE '^FAIL' /tmp/b.log) UNJUDGED $(grep -cE '^UNJUDGED' /tmp/b.log)"
grep -E "^(FAIL|UNJUDGED)|assistive\.choice" /tmp/b.log | cut -c1-600 | head -30; grep -iE "parts?\b.*(ran|run|pass|fail)|^== " /tmp/b.log | tail -15 | cut -c1-200; tail -4 /tmp/b.log | cut -c1-300
echo "== WITHOUT THE CHANGE"
git fetch -q --depth 1 origin kit/joint-73 && git show FETCH_HEAD:kit/packages/components/src/selectable.ts > packages/components/src/selectable.ts
(cd packages/components && node --test test/selectable.test.mjs 2>&1 | grep -E "^ℹ (tests|pass|fail)|^✖" | head -12)
bash packages/components/test/behaviour.sh --only assistive 2>&1 | grep -E "^(FAIL|PASS)|UNJUDGED" | grep -E "assistive\.choice|UNJUDGED|FAIL" | cut -c1-600
git checkout -q packages/components/src/selectable.ts; tests/lib/session.sh stop
