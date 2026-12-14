#!/usr/bin/env bash
# Step 8: what stalls while JavaScript is busy. GTK's main loop runs on the JavaScript thread,
# so a 2 s busy handler (SIGUSR2, see src/main.tsx) should stop animation, scrolling, typing
# and the accessibility bus until it returns. Needs the 800x600 session and the virtual
# pointer; starts the app itself with FRAME_TIMES=1. Results in results/step8-*.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
res=$(cd "$here/.." && pwd)/results
A="$here/run.sh -t 30 -- python3 -W ignore $here/atspi.py"
shot() { "$here/run.sh" -t 20 -- grim -g "0,0 800x600" "$res/$1.png"; }
log() { echo "$*" | tee -a "$res/step8.log"; }
now() { date +%s%3N; }
: >"$res/step8.log"
apppid() { pgrep -f gtkx-dev-runner | head -1; }

FRAME_TIMES=1 "$here/dev.sh" >/dev/null
sleep 1
pid=$(apppid)
log "app pid $pid"

log "== A: CSS animation while JavaScript is busy"
$A act tab-theme >/dev/null; sleep 0.6
$A act theme-pulse >/dev/null; sleep 1.5
t0=$(now); kill -USR2 "$pid"; sleep 3
python3 - "$t0" <<'EOF' | tee -a "$res/step8.log"
import json, sys
t0 = int(sys.argv[1])
ev = [json.loads(l) for l in open("/tmp/rgtk-dev.log") if l.startswith('{"event":')]
bs = [e["at"] for e in ev if e["event"] == "busy-start" and e["at"] >= t0 - 50]
be = [e["at"] for e in ev if e["event"] == "busy-end" and e["at"] >= t0 - 50]
fr = [e["at"] for e in ev if e["event"] == "frame" and e["at"] >= t0 - 1000]
b0, b1 = bs[0], be[0]
during = [f for f in fr if b0 < f < b1]
before = [f for f in fr if b0 - 1000 <= f <= b0]
gaps = [b - a for a, b in zip(fr, fr[1:])]
print(json.dumps({"busyMs": b1 - b0, "framesInSecondBefore": len(before), "framesDuringBusy": len(during),
                  "longestGapMs": max(gaps) if gaps else None, "signalToBusyStartMs": b0 - t0}))
EOF
$A act theme-pulse >/dev/null; sleep 0.5

log "== B: typing while JavaScript is busy"
$A act tab-list >/dev/null; sleep 0.5
$A clickxy 300 140; sleep 0.3
kill -USR2 "$pid"; sleep 0.2
t1=$(now)
"$here/run.sh" -t 20 -- wtype -s 100 hello &
wt=$!
sleep 0.5; shot step8-typing-during-busy
wait "$wt"
# Poll the text; each query waits while the main loop is blocked.
for i in $(seq 60); do
  txt=$($A find fruit-filter 2>/dev/null | python3 -c 'import json,sys; d=json.load(sys.stdin); print((d or {}).get("text",""))')
  [ "$txt" = hello ] && break
  sleep 0.05
done
t2=$(now)
busy_end=$(grep '"busy-end"' /tmp/rgtk-dev.log | tail -1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["at"])')
log "{\"typedAt\": $t1, \"textSeenAt\": $t2, \"busyEnd\": $busy_end, \"textSeenAfterTypingMs\": $((t2 - t1)), \"textSeenAfterBusyEndMs\": $((t2 - busy_end))}"
shot step8-typing-after-busy

log "== C: wheel scrolling while JavaScript is busy"
"$here/run.sh" -t 30 -- wtype -s 200 -k End $(for _ in $(seq 10); do printf -- '-k BackSpace '; done)
sleep 0.5; shot step8-scroll-before
kill -USR2 "$pid"; sleep 0.2
$A scroll 300 350 15
sleep 0.4; shot step8-scroll-during-busy
sleep 2; shot step8-scroll-after-busy
log "== D: an AT-SPI query while JavaScript is busy"
kill -USR2 "$pid"; sleep 0.2
t3=$(now); $A find counter-inc >/dev/null 2>&1; t4=$(now)
log "{\"atspiQueryDuringBusyMs\": $((t4 - t3))}"
sleep 2
"$here/kill.sh"
