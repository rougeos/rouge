#!/usr/bin/env bash
# Step 3: the SQLite task list, driven through the UI and by a separate process.
# Prints, for each action, how many views re-rendered and what the data layer did.
# Needs: dev/session.sh start 1280x800 1
set -uo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
DEMO="${DEMO:-$CARGO_TARGET_DIR/debug/demo}"
DB="$XDG_RUNTIME_DIR/gpui-spike-tasks.db"
I=dev/input.sh
pkill -f "$DEMO" 2>/dev/null; sleep 0.3
rm -f "$DB"*
# Re-create the virtual keyboard: after wtype exits sway can send new clients "no keymap",
# and GPUI 0.3.0 then panics on the next modifiers event (client.rs:2122, unwrap on None).
dev/input.sh start >/dev/null
SPIKE_TAB=tasks SPIKE_SEED="${SEED:-12}" SPIKE_TRACE=1 "$DEMO" >.logs/step3.log 2>&1 &
until grep -q "first window ready" .logs/step3.log; do sleep 0.3; done
sleep 1.5
q() { sqlite3 "$DB" "$1"; }
stats() { python3 dev/a11yctl.py agent '{"op":"stats"}' | python3 -c 'import json,sys; d=json.load(sys.stdin); print(" ".join(f"{k}={v}" for k,v in d.items() if k!="ok"))'; }
step() { echo "== $1"; stats; }
step "start"
grim results/step3-tasks.png
$I move 600 86; $I click; sleep 0.3; wtype "Buy milk"; sleep 0.2; $I key 28; sleep 0.5
step "after adding a task (Enter in the field)"
$I move 222 210; $I click; sleep 0.4
step "after ticking one check box"
$I move 222 246; $I click; sleep 0.4
$I move 400 282; $I click; sleep 0.6
step "after ticking another and selecting a row"
grim results/step3-tasks-after-ui-writes.png
echo "db:"; q "select id, title, done from tasks where done = 1 or title = 'Buy milk'; select * from ui_state;"
$I move 1100 172; $I click; sleep 0.2; $I key 29 30; sleep 0.1; wtype "Renamed from the detail pane"; sleep 0.8
step "after typing a new title (debounced save)"
echo "title in db:"; q "select title from tasks where id = 5"
grim results/step3-tasks-renamed.png
q "update tasks set title = 'Changed by another process', done = 1 where id = 1; insert into tasks(title, position) values ('Inserted by sqlite3', 0.5);"
sleep 0.8
step "after a write by another process (sqlite3)"
grim results/step3-tasks-external-write.png
$I move 1100 354; $I click; sleep 0.6
step "after deleting the selected task"
grim results/step3-tasks-deleted.png
q "update tasks set notes = 'only notes changed' where id = 2;"
sleep 0.6
step "after an external write to a column no row shows"
grep "livedb: publish" .logs/step3.log | tail -12
