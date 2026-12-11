#!/usr/bin/env bash
# Replays the sequence that produced the stale-width layout bug on the tasks
# screen (rows wrapping at min-content width). One screenshot per step, joined
# into results/bug-layout-repro.png.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
sqlite3 /tmp/rouge-dx-demo.sqlite "UPDATE ui_state SET tab = 'basics', selected_task = NULL"
dev/run.sh "${1:-cpu}" | tail -1
sleep 1
dev/input.sh click-id tab-tasks; sleep 0.4; dev/shot.sh r1
dev/input.sh click-id new-task-input; dev/input.sh type "Repro row"; dev/input.sh key Return; sleep 0.5; dev/shot.sh r2
dev/input.sh click-id task-2-done; sleep 0.5; dev/shot.sh r3
dev/input.sh click-id detail-title; dev/input.sh key End; dev/input.sh type " x"; sleep 0.9; dev/shot.sh r4
cd results
magick r1.png r2.png r3.png r4.png -crop 980x500+240+100 +repage +append -resize 50% bug-layout-repro.png
rm r1.png r2.png r3.png r4.png
