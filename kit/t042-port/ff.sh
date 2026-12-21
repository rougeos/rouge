#!/usr/bin/env bash
# T042, temporary (removed before landing): first-frame on the one entry that fails at the port,
# four times at the port as pinned, then four times with upstream's instant-pose span cap
# (4c426d10ea, MAX_INSTANT_POSE_SPAN_VP = 0.75 viewports) lifted, through use-fork.sh.
# Run from kit/ in the workflow's container.
set -u
cd "$(dirname "$0")/.."
ENTRY="Desktop: menus in the window and a taskbar (compare)"
npm ci --no-audit --no-fund >/dev/null 2>&1
round() {
  crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; tail -20 /tmp/addon.log; return 1; }
  eval "$(tests/lib/session.sh start 1)"
  for i in 1 2 3 4; do
    timeout 300 python3 tests/conformance/first_frame.py "$ENTRY" 2>&1 | grep -E '^(PASS|FAIL)' | cut -c1-400
  done
  tests/lib/session.sh stop >/dev/null 2>&1
}
if [ ! -x target/compositor/rouge-compositor ]; then
  export PKG_CONFIG_PATH=$(bash t042-port/pc-shim.sh /tmp/pcshim | tail -1)
  (cd ../desktop/compositor && cargo build -q --locked --profile checked --bin rouge-compositor 2>&1 | grep -E "^error" | head -8)
  mkdir -p target/compositor && cp ../desktop/compositor/target/checked/rouge-compositor target/compositor/ 2>/dev/null
fi
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; tail -20 /tmp/addon.log; }
echo "== shape, with the zoom waiting for the window's answer"
eval "$(tests/lib/session.sh start 2)"
timeout 400 python3 packages/components/test/shape.py 2>&1 | grep -E '^(FAIL|PASS) shape\.scale-[12]\.(zoomed|stopped)' | cut -c1-200
timeout 400 python3 packages/components/test/shape.py 2>&1 | grep -E '^(FAIL|PASS) shape\.scale-[12]\.zoomed' | cut -c1-200
tests/lib/session.sh stop >/dev/null 2>&1
echo "== as pinned"
round
echo "== cap lifted"
bash t042-port/use-fork.sh patched-2026-12-21 | tail -2
f=/src/build/t042-rune/crates/rune-el/src/el/virtual_list/mounted.rs
sed -i 's/^const MAX_INSTANT_POSE_SPAN_VP: f64 = 0.75;/const MAX_INSTANT_POSE_SPAN_VP: f64 = 1.0e9;/' "$f"
grep -n 'MAX_INSTANT_POSE_SPAN_VP: f64' "$f"
round
rm -f .cargo/config.toml
