#!/usr/bin/env bash
# Reactive-data scenario on the Tasks screen. Prints the stats line after each step.
# Needs kit-demo running on the Tasks screen, the virtual input devices (dev/input.sh start).
set -euo pipefail
K=${KITCTL:-./target/release/kitctl}
DB=${KIT_DB:-/tmp/kit-spike/tasks.db}
stats() { $K tree | jq -r '.. | objects | select(.id? == "db-stats") | .name'; }
titles() { $K tree | jq -r '[.. | objects | select((.id? // "") | test("^task-[0-9]+-done$")) | .name] | join(" | ")'; }
LOG=${KIT_LOG:-/dev/null}
step() { echo; echo "== $1"; echo "== $1" >> "$LOG"; }
step "initial";               titles; stats
step "select task 2 (UI state row)"; $K click task-2-select >/dev/null; titles; stats
step "toggle task 3 done";    $K click task-3-done >/dev/null; stats
step "add a task";            $K set new-task "Added from the UI" >/dev/null; $K click add-task >/dev/null; titles; stats
step "delete task 4";         $K click task-4-delete >/dev/null; titles; stats
step "external process renames task 1 (python sqlite3, separate process)"
python3 - "$DB" <<'PY'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1]); c.execute("UPDATE tasks SET title = 'Renamed by another process' WHERE id = 1"); c.commit()
PY
sleep 0.5; titles; stats
step "type in the editor for task 2 (held locally, saved after 400 ms idle)"
$K set task-title-editor "Measure vello_cpu (edited)" >/dev/null
echo "right after typing:  $(titles)"
sleep 1
echo "1 s later:           $(titles)"; stats
