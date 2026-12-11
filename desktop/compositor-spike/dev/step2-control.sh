#!/usr/bin/env bash
# Step 2: drive a terminal and a GTK4 app through the control channel and
# capture PNGs. Usage: dev/step2-control.sh [llvmpipe|pixman]
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"
OUT="$RES/step2-$R"; mkdir -p "$OUT"
N="spike-s2-$R"

start_comp "$N" "$OUT/compositor.log" --renderer "$R" --size 1920x1080
ctl "$N" info > "$OUT/info.json"

ctl "$N" spawn foot --app-id=foot >/dev/null
wait_window "$N" foot
ctl "$N" spawn gnome-calculator >/dev/null
wait_window "$N" org.gnome.Calculator 30
sleep 1.5
ctl "$N" list > "$OUT/list-before.json"

FOOT=$(window_id "$N" foot)
CALC=$(window_id "$N" org.gnome.Calculator)

# Type into the terminal.
ctl "$N" focus "$FOOT" >/dev/null
ctl "$N" type 'echo "typed through the control channel: $((6*7))"' >/dev/null
ctl "$N" key enter >/dev/null
sleep 0.5

# Type a calculation into the calculator (keyboard), then Enter.
ctl "$N" focus "$CALC" >/dev/null
ctl "$N" type '12*34' >/dev/null
ctl "$N" key enter >/dev/null
sleep 0.8

ctl "$N" screenshot "$OUT/output.png" >/dev/null
ctl "$N" screenshot "$OUT/window-foot.png" "$FOOT" >/dev/null
ctl "$N" screenshot "$OUT/window-calculator.png" "$CALC" >/dev/null
ctl "$N" list > "$OUT/list-after.json"

# Pointer: click calculator buttons (7 x 6 =) at positions relative to the
# window (measured from output.png for this calculator version and size).
read CX CY < <(ctl "$N" list | python3 -c "import json,sys; w=[x for x in json.load(sys.stdin)['windows'] if x['app_id']=='org.gnome.Calculator'][0]; print(w['x'], w['y'])")
for xy in "43 438" "247 438" "179 486" "315 558"; do
  set -- $xy; ctl "$N" click $((CX + $1)) $((CY + $2)) >/dev/null; sleep 0.2
done
sleep 0.5
ctl "$N" screenshot "$OUT/window-calculator-clicked.png" "$CALC" >/dev/null

# Pointer focus: click a visible part of the terminal.
read FX FY < <(ctl "$N" list | python3 -c "import json,sys; w=[x for x in json.load(sys.stdin)['windows'] if x['app_id']=='foot'][0]; print(w['x']+w['width']-60, w['y']+w['height']-60)")
ctl "$N" click "$FX" "$FY" >/dev/null
ctl "$N" list | python3 -c "import json,sys; print('focused after clicking the terminal:', [x['app_id'] for x in json.load(sys.stdin)['windows'] if x['focused']])" | tee "$OUT/click-focus.txt"

# Close the calculator through the control channel.
ctl "$N" close "$CALC" >/dev/null
sleep 1
ctl "$N" list > "$OUT/list-after-close.json"
ctl "$N" screenshot "$OUT/output-after-close.png" >/dev/null
stop_comp "$N"
echo "results in $OUT"
