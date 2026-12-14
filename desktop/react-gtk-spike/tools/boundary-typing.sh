#!/usr/bin/env bash
# Step 8, typing case, with a control. One wtype session sets up its keyboard first, then types
# "hello" with 300 ms between keys; JavaScript goes busy for 2 s after the first key.
# Results appended to results/step8.log.
set -u
here=$(cd "$(dirname "$0")" && pwd)
res=$(cd "$here/.." && pwd)/results
A="$here/run.sh -t 30 -- python3 -W ignore $here/atspi.py"
log() { echo "$*" | tee -a "$res/step8.log"; }
gettext() { $A find fruit-filter 2>/dev/null | python3 -c 'import json,sys; d=json.load(sys.stdin); print((d or {}).get("text",""))'; }
FRAME_TIMES=1 "$here/dev.sh" >/dev/null
sleep 1
pid=$(pgrep -f gtkx-dev-runner | head -1)
$A act tab-list >/dev/null; sleep 0.5
$A clickxy 300 140; sleep 0.3
log "== B2: typing, control then busy"
"$here/run.sh" -t 20 -- wtype -s 300 -d 80 abc; sleep 0.3
log "control, no busy: text=[$(gettext)]"
"$here/run.sh" -t 20 -- wtype -s 300 -k BackSpace -k BackSpace -k BackSpace; sleep 0.3
"$here/run.sh" -t 20 -- wtype -s 400 -d 300 hello &
wt=$!
sleep 0.75; kill -USR2 "$pid"
sleep 0.5; "$here/run.sh" -t 20 -- grim -g "0,0 800x600" "$res/step8-typing-during-busy.png"
log "during busy (AT-SPI answers only after it ends): text=[$(gettext)]"
wait "$wt"
sleep 1.5
log "after busy: text=[$(gettext)]"
"$here/run.sh" -t 20 -- grim -g "0,0 800x600" "$res/step8-typing-after-busy.png"
grep -E '"busy-(start|end)"' /tmp/rgtk-dev.log | tail -2 | tee -a "$res/step8.log"
"$here/kill.sh"
