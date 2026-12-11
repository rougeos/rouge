#!/usr/bin/env bash
# Step 3 test: change the task database from a separate process (the sqlite3
# CLI) while the demo runs, and time how long until the app shows it.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
DB=${ROUGE_DB:-/tmp/rouge-dx-demo.sqlite}
L=/tmp/dx-session/demo.log
n0=$(wc -l < "$L")
t0=$(date +%s%N)
sqlite3 "$DB" "UPDATE tasks SET title = title || ' (edited externally)' WHERE id = 3;
               INSERT INTO tasks(title, done, position, notes) VALUES ('Added by the sqlite3 CLI', 0, 99, '');"
for _ in $(seq 500); do
  "$here/tools/dxa" get task-3-select | grep -q externally && break
  sleep 0.01
done
t1=$(date +%s%N)
echo "external change visible in the UI tree after $(( (t1 - t0) / 1000000 )) ms (upper bound: includes agent-socket polling)"
echo "renders caused:"
tail -n +$((n0 + 1)) "$L" | grep '^render' | sort | uniq -c || true
grep '^livedb' "$L" | tail -3 || true
