#!/usr/bin/env bash
# T042, temporary (removed before landing): shape's zoom at the tree's pin, with the window as the
# compositor reports it just before the double press and after it, and the app's ping, pong,
# button and configure traffic with its times.
# Run from kit/ in the workflow's container.
set -u
cd "$(dirname "$0")/.."
echo "pin: $(grep -m1 -oE 'rev = "[0-9a-f]{12}' Cargo.toml)"
npm ci --no-audit --no-fund >/dev/null 2>&1
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; tail -20 /tmp/addon.log; exit 1; }
if [ ! -x target/compositor/rouge-compositor ]; then
  export PKG_CONFIG_PATH=$(bash t042-port/pc-shim.sh /tmp/pcshim | tail -1)
  (cd ../desktop/compositor && cargo build -q --locked --profile checked --bin rouge-compositor 2>&1 | grep -E "^error" | head -8)
  mkdir -p target/compositor && cp ../desktop/compositor/target/checked/rouge-compositor target/compositor/ 2>/dev/null
fi
(cd apps/demo && timeout 120 node ../../packages/cli/node/cli.mjs build >/dev/null 2>&1)
eval "$(tests/lib/session.sh start 1)"
tests/lib/session.sh assistive on >/dev/null
echo "== mango"; timeout 120 python3 t042-port/mango.py 2>&1 | tail -30
tests/lib/session.sh stop >/dev/null 2>&1
eval "$(tests/lib/session.sh start 2)"
RUNDIR=$(python3 -c "import sys; sys.path.insert(0,'tests/lib'); import kitapp; print(kitapp.RUN)")
rm -f "$RUNDIR"/app-*.err
cp packages/components/test/shape.py /tmp/shape.py.orig
python3 - <<'EOF'
p = "packages/components/test/shape.py"
s = open(p).read()
s = s.replace('env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=display, **(extra_env or {}))',
              'env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=display, WAYLAND_DEBUG="1", **(extra_env or {}))')
a = '            x, y = w["x"] + at[0], w["y"] + at[1]\n'
assert a in s
s = s.replace(a, a + '            print("ZOOM-BEFORE", time.monotonic(), json.dumps(w), flush=True)\n')
b = '            tree = settled(a, ctl, "regular", want_width=OUTPUT[0], timeout=15)\n'
assert b in s
s = s.replace(b, '            print("ZOOM-CLICKED", time.monotonic(), flush=True)\n' + b + '            print("ZOOM-AFTER", time.monotonic(), json.dumps(the_window(ctl)), flush=True)\n')
open(p, "w").write(s)
EOF
timeout 400 python3 packages/components/test/shape.py > /tmp/shape.out 2>&1
cp /tmp/shape.py.orig packages/components/test/shape.py
grep -E '^(FAIL|ZOOM-)' /tmp/shape.out | cut -c1-600
for f in $(ls -tr "$RUNDIR"/app-*.err | head -2); do
  echo "== $(basename "$f")"
  grep -E 'ping|pong|\.button\(|toplevel[^ ]*\.configure|ack_configure|set_window_geometry|wl_pointer[^ ]*\.(enter|leave)' "$f" | cut -c1-160 | tail -40
done
ls tests/results/shape/ 2>/dev/null
tests/lib/session.sh stop >/dev/null 2>&1
