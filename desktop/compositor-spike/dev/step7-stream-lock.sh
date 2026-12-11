#!/usr/bin/env bash
# Step 7 (stretch): frame stream over the control channel, and the take-over
# lock that refuses agent input while a human holds control.
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"
OUT="$RES/step7-$R"; rm -rf "$OUT"; mkdir -p "$OUT"
N="spike-s7-$R"
start_comp "$N" "$OUT/compositor.log" --renderer "$R"
ctl "$N" spawn "exec foot --app-id=foot" >/dev/null
wait_window "$N" foot
sleep 2
{
echo "== frame stream: a subscriber receives one event per drawn frame, with damage and a PNG =="
( timeout 4 "$BIN/spikectl" --control "$XDG_RUNTIME_DIR/$N.ctl" subscribe --png > "$OUT/stream.txt" || true ) &
sleep 1
ctl "$N" type 'echo watch me' >/dev/null
ctl "$N" key enter >/dev/null
wait
echo "events received: $(grep -c '"event"' "$OUT/stream.txt")"; head -3 "$OUT/stream.txt"

echo "== take-over lock =="
ctl "$N" lock
echo "agent input while locked (expect refusal):"
ctl "$N" type 'agent typing' || true
echo "human input while locked (expect ok):"
"$BIN/spikectl" --control "$XDG_RUNTIME_DIR/$N.ctl" --human type 'human typing'
ctl "$N" unlock
echo "agent input after unlock (expect ok):"
ctl "$N" type ' agent again'
sleep 0.5
ctl "$N" screenshot "$OUT/after-lock-test.png" >/dev/null
ctl "$N" stats | python3 -c "import json,sys; d=json.load(sys.stdin); print('input events accepted:', d['input_events'], ' refused:', d['refused_input'])"
} 2>&1 | tee "$OUT/stream-lock.txt"
stop_comp "$N"
