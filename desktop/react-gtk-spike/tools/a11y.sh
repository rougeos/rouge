#!/usr/bin/env bash
# Step 5: the accessibility tree over AT-SPI, stable ids, and acting on controls by id from
# another process with no pointer or keyboard input. Needs the app running (tools/dev.sh).
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
res=$(cd "$here/.." && pwd)/results
A="$here/run.sh -t 30 -- python3 -W ignore $here/atspi.py"
shot() { "$here/run.sh" -t 20 -- grim -g "0,0 800x600" "$res/$1.png"; }
log() { echo "$*" | tee -a "$res/step5.log"; }
: >"$res/step5.log"

log "== act by id: switch to the Tasks tab, type a task, add it, toggle task 1"
log "$($A act tab-tasks)"; sleep 0.6
shot step5-before-act
log "$($A settext task-new 'Added by an agent over AT-SPI')"; sleep 0.3
log "$($A act task-add)"; sleep 0.6
log "$($A act task-1-toggle)"; sleep 0.6
shot step5-after-act
$A tree >"$res/step5-a11y-tree.json"
log "ids in tree: $(grep -c '"id":' "$res/step5-a11y-tree.json")"
log "$($A find task-5-title)"
log "$($A find task-1-toggle)"

log "== timing: 10 round trips of find + act on counter-inc (the click itself lands ~250 ms later, GTK's activate animation)"
$A act tab-counter >/dev/null; sleep 0.6
for i in $(seq 10); do $A act counter-inc; sleep 0.35; done | tee -a "$res/step5.log" >/dev/null
log "$($A find counter-inc)"

log "== 1,000 rows: what the tree holds for a virtualised list"
$A act tab-bench >/dev/null; sleep 0.5
$A act bench-fill >/dev/null; sleep 1.5
$A tree >/tmp/rgtk-tree-bench.json
log "nodes in tree: $(grep -c '"role":' /tmp/rgtk-tree-bench.json); rows with text 'Row number': $(grep -c '"name": "Row number' /tmp/rgtk-tree-bench.json)"
