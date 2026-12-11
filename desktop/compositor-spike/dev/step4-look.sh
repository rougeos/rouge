#!/usr/bin/env bash
# Step 4: rounded corners, soft shadow, open and close animations.
# Records every frame drawn during the animations. Usage: dev/step4-look.sh [llvmpipe|pixman] [slowmo]
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"; SLOW="${2:-1}"
OUT="$RES/step4-$R"; rm -rf "$OUT"; mkdir -p "$OUT"
N="spike-s4-$R"
SPIKE_ANIM_SLOWMO="$SLOW" start_comp "$N" "$OUT/compositor.log" --renderer "$R"

# Open animation: record the frames drawn while a terminal opens.
ctl "$N" record "$OUT/open" 60 >/dev/null
ctl "$N" spawn "foot --app-id=foot sh -c 'printf \"rounded corners + soft shadow\\n\"; sleep 600'" >/dev/null
wait_window "$N" foot
sleep 1.5
ctl "$N" spawn gnome-calculator >/dev/null
wait_window "$N" org.gnome.Calculator 30
sleep 1.5
ctl "$N" screenshot "$OUT/still.png" >/dev/null

# Close animation of the calculator.
CALC=$(window_id "$N" org.gnome.Calculator)
ctl "$N" record "$OUT/close" 60 >/dev/null
ctl "$N" close "$CALC" >/dev/null
sleep 2
ctl "$N" stats > "$OUT/stats.json"
stop_comp "$N"
ls "$OUT/open" | wc -l | xargs echo "open frames:" | tee "$OUT/frames.txt"
ls "$OUT/close" 2>/dev/null | wc -l | xargs echo "close frames:" | tee -a "$OUT/frames.txt"
python3 "$HERE/dev/contact_sheet.py" "$OUT/open-sheet.png" 100,40,1000,800 5 $(ls "$OUT"/open/*.png | head -20)
python3 "$HERE/dev/contact_sheet.py" "$OUT/close-sheet.png" 140,60,560,780 6 $(ls "$OUT"/close/*.png | head -24)
# Zoomed crops of window corners from the still (nearest-neighbour x6).
python3 - "$OUT/still.png" "$OUT/corner-zoom.png" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB")
a = im.crop((210, 724, 290, 804)).resize((480, 480), Image.NEAREST)   # calculator bottom-left
b = im.crop((850, 80, 930, 160)).resize((480, 480), Image.NEAREST)    # terminal top-right
out = Image.new("RGB", (970, 480), (0, 0, 0)); out.paste(a, (0, 0)); out.paste(b, (490, 0)); out.save(sys.argv[2])
PY
