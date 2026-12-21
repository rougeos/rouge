#!/usr/bin/env bash
# T042, temporary (removed before landing): first-frame on the one entry that fails at the port,
# four times at the port as pinned, then four times with upstream's instant-pose span cap
# (4c426d10ea, MAX_INSTANT_POSE_SPAN_VP = 0.75 viewports) lifted, through use-fork.sh.
# Run from kit/ in the workflow's container.
set -u
cd "$(dirname "$0")/.."
ENTRY="Prototypes/Desktop/"
npm ci --no-audit --no-fund >/dev/null 2>&1
round() {
  crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; tail -20 /tmp/addon.log; return 1; }
  eval "$(tests/lib/session.sh start 1)"
  for i in 1 2 3 4; do
    timeout 300 python3 tests/conformance/first_frame.py "$ENTRY" 2>&1 | grep -E '^(PASS|FAIL)|"entry"|bad_samples' | cut -c1-300
  done
  tests/lib/session.sh stop >/dev/null 2>&1
}
{
  export PKG_CONFIG_PATH=$(bash t042-port/pc-shim.sh /tmp/pcshim | tail -1)
  (cd ../desktop/compositor && cargo build -q --locked --profile checked --bin rouge-compositor 2>&1 | grep -E "^error" | head -8)
  mkdir -p target/compositor && cp ../desktop/compositor/target/checked/rouge-compositor target/compositor/ 2>/dev/null
}
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; tail -20 /tmp/addon.log; }
echo "== assistive at the port"
(cd packages/components/test/app && for e in main:app tables:tables; do timeout 120 node ../../../cli/node/cli.mjs build --entry ${e%%:*}.tsx --css app.css --out dist/${e##*:}.mjs >/dev/null 2>&1 || echo "build $e failed"; done)
eval "$(tests/lib/session.sh start 1)"
timeout 300 python3 packages/components/test/assistive.py 2>&1 | grep -E '^(PASS|FAIL)' | cut -c1-400
for n in controls tables; do echo "== diff $n"; diff -u tests/data/a11y/$n.txt tests/results/a11y-$n.txt; done
tests/lib/session.sh stop >/dev/null 2>&1
echo "== basics at the port"
KIT_SCROLL_TRACE=/bin/true timeout 900 tests/conformance/run.sh --only assistive 2>&1 | grep -E '^(PASS|FAIL) a11y' | cut -c1-200
echo "== idle overscan gate off (idle_overscan_covered always false)"
bash t042-port/use-fork.sh patched-2026-12-21 | tail -2
f=/src/build/t042-rune/crates/rune-el/src/el/virtual_list/window.rs
python3 - "$f" <<'PY'
import sys
p = sys.argv[1]
s = open(p).read()
a = "    #[doc(hidden)] pub fn idle_overscan_covered(&self, offset: f64, pinned: bool) -> bool {\n"
assert a in s
s = s.replace(a, a + "        if offset == offset || offset != offset { return false; }\n", 1)
open(p, "w").write(s)
print("gate off")
PY
round
rm -f .cargo/config.toml
