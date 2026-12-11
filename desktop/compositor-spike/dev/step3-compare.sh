#!/usr/bin/env bash
# Step 3: render the same scene with llvmpipe (GLES) and pixman and compare.
# Effects are turned off for the comparison, since pixman does not draw them.
source "$(dirname "$0")/lib.sh"
OUT="$RES/step3"; mkdir -p "$OUT"
for R in llvmpipe pixman; do
  N="spike-s3-$R"
  start_comp "$N" "$OUT/compositor-$R.log" --renderer "$R" --no-effects
  ctl "$N" spawn "foot --app-id=foot sh -c 'printf \"same picture test\\nrenderer independent text\\n\"; sleep 600'" >/dev/null
  wait_window "$N" foot
  ctl "$N" spawn gnome-calculator >/dev/null
  wait_window "$N" org.gnome.Calculator 30
  sleep 2
  ctl "$N" info | grep '"renderer"' > "$OUT/renderer-$R.txt"
  ctl "$N" screenshot "$OUT/output-$R.png" >/dev/null
  stop_comp "$N"
  sleep 0.5
done
python3 "$HERE/dev/imgdiff.py" "$OUT/output-llvmpipe.png" "$OUT/output-pixman.png" "$OUT/diff-x8.png" | tee "$OUT/compare.txt"
