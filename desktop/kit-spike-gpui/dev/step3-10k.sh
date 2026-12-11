#!/usr/bin/env bash
# Step 3, 10,000 rows: startup, a write's publish time, render counts, and scrolling.
# Needs: dev/session.sh start 1280x800 1
set -uo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
DEMO="${DEMO:-$CARGO_TARGET_DIR/debug/demo}"
DB="$XDG_RUNTIME_DIR/gpui-spike-tasks.db"
I=dev/input.sh
pkill -f "$DEMO" 2>/dev/null; sleep 0.3
rm -f "$DB"*
dev/input.sh start >/dev/null
SPIKE_TAB=tasks SPIKE_SEED=10000 SPIKE_TRACE=1 SPIKE_BENCH=1 "$DEMO" >.logs/step3-10k.log 2>&1 &
until grep -q "first window ready" .logs/step3-10k.log; do sleep 0.3; done
grep "first window ready" .logs/step3-10k.log
sleep 2
A() { python3 dev/a11yctl.py agent "$1"; }
stats() { A '{"op":"stats"}' | python3 -c 'import json,sys; d=json.load(sys.stdin); print("screen", d["screen_renders"], "rows", d["row_renders"], "publish_us", d["last_publish_us"])'; }
echo "== start"; stats
A '{"op":"click","id":"tasks.row.5.done"}' >/dev/null; sleep 0.6
echo "== agent toggles one row"; stats
A '{"op":"click","id":"tasks.row.6"}' >/dev/null; sleep 0.6
echo "== agent selects one row"; stats
sqlite3 "$DB" "update tasks set title = 'external edit' where id = 3"; sleep 0.8
echo "== external write to one row"; stats
$I move 560 400
t0=$(date +%s.%N)
for i in $(seq 1 40); do $I scroll 150; sleep 0.05; done
sleep 1
echo "== after 40 wheel scrolls"; stats
grim results/step3-10k-scrolled.png
grep -E "^bench|livedb: publish" .logs/step3-10k.log | tail -12
