#!/usr/bin/env bash
# Run inside the Linux machine: the task list with 1,000 rows reacts to a write from another
# process. Shows which rows were rebuilt (DEMO_TRACE) and takes a screenshot before and after.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
bin=${DEMO_BIN:-$HOME/rune-spike/target/release/rune-demo}
work=$HOME/rune-spike/run/ext; rm -rf "$work"; mkdir -p "$work"; cd "$work"
eval "$("$here/dev/session.sh" start 1.5)"
cp /tmp/bench-scratch/templates/rune-1000.db x.db
DEMO_DB=x.db DEMO_TRACE=1 RUNE_GPU_LOG=1 timeout 60 "$bin" >x.log 2>&1 &
app=$!
sleep 3
grim -g '0,0 900x420' "$here/results/external-write-before.png"
n=$(wc -l <x.log); echo "task rows built at start: $(grep -c "build task-row" x.log)"
python3 - <<'EOF'
import sqlite3
c = sqlite3.connect("x.db"); c.execute("UPDATE tasks SET title = 'Changed by another process' WHERE id = 2"); c.commit()
EOF
sleep 1
grim -g '0,0 900x420' "$here/results/external-write-after.png"
echo "--- after the write:"; tail -n +$((n + 1)) x.log | sort | uniq -c
kill "$app" 2>/dev/null || true
"$here/dev/session.sh" stop
