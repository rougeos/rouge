#!/usr/bin/env bash
# T042, temporary (removed before landing): at the tree's pin,
# 1. the accessibility tree an assistive client reads (conformance `assistive`), with the whole
#    difference against the stored tree and the new tree in full;
# 2. shape's zoom: each app's configure, ack and geometry traffic, by file.
# Run from kit/ in the workflow's container.
set -u
cd "$(dirname "$0")/.."
echo "pin: $(grep -m1 -oE 'rev = "[0-9a-f]{12}' Cargo.toml)"
npm ci --no-audit --no-fund >/dev/null 2>&1
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; tail -20 /tmp/addon.log; exit 1; }
export KIT_SCROLL_TRACE=/bin/true
timeout 900 tests/conformance/run.sh --only assistive 2>&1 | grep -E '^(PASS|FAIL|UNJUDGED|REPORT)' | cut -c1-200
echo "== diff stored -> now"
diff -u tests/data/a11y/basics.txt tests/results/a11y-basics.txt
echo "== now, in full"
cat tests/results/a11y-basics.txt

# The zoom: every app's traffic, file by file.
if [ ! -x target/compositor/rouge-compositor ]; then
  export PKG_CONFIG_PATH=$(bash t042-port/pc-shim.sh /tmp/pcshim | tail -1)
  (cd ../desktop/compositor && cargo build -q --locked --profile checked --bin rouge-compositor 2>&1 | grep -E "^error" | head -8)
  mkdir -p target/compositor && cp ../desktop/compositor/target/checked/rouge-compositor target/compositor/ 2>/dev/null
fi
eval "$(tests/lib/session.sh start 2)"
RUNDIR=$(python3 -c "import sys; sys.path.insert(0,'tests/lib'); import kitapp; print(kitapp.RUN)")
rm -f "$RUNDIR"/app-*.err
cp packages/components/test/shape.py /tmp/shape.py.orig
sed -i 's/env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=display, \*\*(extra_env or {}))/env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=display, WAYLAND_DEBUG="1", **(extra_env or {}))/' packages/components/test/shape.py
timeout 400 python3 packages/components/test/shape.py > /tmp/shape.out 2>&1
cp /tmp/shape.py.orig packages/components/test/shape.py
grep -E '^FAIL' /tmp/shape.out | cut -c1-200
for f in $(ls -tr "$RUNDIR"/app-*.err); do
  grep -q 'xdg_toplevel' "$f" || continue
  echo "== $(basename "$f")"
  grep -oE '(xdg_toplevel[^ ]*\.(configure|set_maximized|unset_maximized|set_min_size|set_max_size|move)|xdg_surface[^ ]*\.(configure|ack_configure|set_window_geometry)|wl_pointer[^ ]*\.button)\([^)]*\)' "$f" | uniq -c | tail -30
done
tests/lib/session.sh stop >/dev/null 2>&1
