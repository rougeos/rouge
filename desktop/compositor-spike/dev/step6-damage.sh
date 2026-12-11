#!/usr/bin/env bash
# Step 6: damage-driven rendering. Usage: dev/step6-damage.sh [llvmpipe|pixman]
#  1. an idle desktop renders no frames (render counters and the frame stream);
#  2. typing one character repaints only the damaged region (the damage
#     rectangles reported by Smithay's damage tracker, and a screenshot taken
#     with Smithay's TINT debug flag on, which tints only what gets repainted).
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"
OUT="$RES/step6-$R"; rm -rf "$OUT"; mkdir -p "$OUT"
N="spike-s6-$R"
start_comp "$N" "$OUT/compositor.log" --renderer "$R"
ctl "$N" spawn "exec foot --app-id=foot" >/dev/null
wait_window "$N" foot
sleep 3
{
echo "== idle: 5 s with a terminal open =="
ctl "$N" stats > "$OUT/idle-0.json"
timeout 5 "$BIN/spikectl" --control "$XDG_RUNTIME_DIR/$N.ctl" subscribe > "$OUT/idle-stream.txt" || true
ctl "$N" stats > "$OUT/idle-1.json"
python3 -c "
import json
a=json.load(open('$OUT/idle-0.json'))['stats']; b=json.load(open('$OUT/idle-1.json'))['stats']
print('repaints:', b['repaints']-a['repaints'], ' frames drawn:', b['frames_drawn']-a['frames_drawn'])"
echo "frame events on the stream during idle: $(grep -c '"event"' "$OUT/idle-stream.txt" || true)"

echo "== one character typed into the terminal =="
ctl "$N" tint on >/dev/null
( timeout 3 "$BIN/spikectl" --control "$XDG_RUNTIME_DIR/$N.ctl" subscribe > "$OUT/type-stream.txt" || true ) &
sleep 1
ctl "$N" stats > "$OUT/type-0.json"
ctl "$N" type 'x' >/dev/null
sleep 1
ctl "$N" stats > "$OUT/type-1.json"
ctl "$N" screenshot "$OUT/tinted-after-typing.png" >/dev/null
ctl "$N" tint off >/dev/null
wait
python3 -c "
import json
a=json.load(open('$OUT/type-0.json'))['stats']; b=json.load(open('$OUT/type-1.json'))['stats']
px=b['damaged_pixels_total']-a['damaged_pixels_total']; f=b['frames_drawn']-a['frames_drawn']
print('frames drawn:', f, ' damaged pixels (all frames):', px, ' = %.3f%% of a 1920x1080 frame per frame' % (100*px/max(f,1)/(1920*1080)))
print('last damage rects [x,y,w,h]:', b['last_damage'])"
echo "frame stream events while typing:"; grep '"event"' "$OUT/type-stream.txt" || true
} 2>&1 | tee "$OUT/damage.txt"
stop_comp "$N"
