#!/usr/bin/env bash
# Step 1 check: window, pointer input, scale changes, idle redraws.
# Needs: dev/session.sh start 1280x800 1 && dev/input.sh start
set -uo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
HELLO="${HELLO:-$CARGO_TARGET_DIR/debug/hello}"
LOG=.logs/step1.log
RUST_LOG=gpui_renderer_wgpu=info "$HELLO" >"$LOG" 2>&1 &
PID=$!
until grep -q "^render" "$LOG"; do sleep 0.2; done
sleep 2
echo "renders after start: $(grep -c '^render' "$LOG")"
sleep 5
echo "renders after 5 s idle: $(grep -c '^render' "$LOG")"
dev/input.sh move 640 418
sleep 0.5
echo "renders after pointer moved onto button (hover): $(grep -c '^render' "$LOG")"
dev/input.sh click
sleep 0.3
dev/input.sh click
sleep 0.7
grep '^render' "$LOG" | tail -1
grim results/step1-window-scale1.png
swaymsg output HEADLESS-1 scale 1.5 >/dev/null
sleep 1.5
grep '^render' "$LOG" | tail -1
grim results/step1-window-scale1.5.png
swaymsg output HEADLESS-1 scale 2 >/dev/null
sleep 1.5
grep '^render' "$LOG" | tail -1
grim results/step1-window-scale2.png
swaymsg output HEADLESS-1 scale 1 >/dev/null
sleep 1
kill $PID
grep -E 'Selected GPU|Found|  - ' "$LOG" | head
