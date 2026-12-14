#!/usr/bin/env bash
# Steps 2a to 2e of the proof with real input: pointer clicks through sway's seat (the same path
# as a mouse), keys through the Wayland virtual keyboard (wtype). Needs the app running in the
# 800x600 session (tools/dev.sh) with a fresh database. Screenshots and AT-SPI reads go to
# results/. Coordinates are window coordinates; the window sits at 0,0 (session.sh).
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
res=$(cd "$here/.." && pwd)/results
A="$here/run.sh -t 30 -- python3 -W ignore $here/atspi.py"
shot() { "$here/run.sh" -t 20 -- grim -g "0,0 800x600" "$res/$1.png"; }
click() { $A clickxy "$1" "$2"; sleep "${3:-0.4}"; }
log() { echo "$*" | tee -a "$res/steps.log"; }
: >"$res/steps.log"

log "== counter: three real clicks"
click 57 35
for _ in 1 2 3; do click 96 170 0.3; done
sleep 0.4; shot step2a-counter
log "$($A find counter-inc)"

log "== text field filtering a list"
click 145 35
click 300 140
$A type "an"; sleep 0.6; shot step2b-filter-an
log "$($A find fruit-filter)"
$A key BackSpace; $A key BackSpace; sleep 0.4
log "scroll the list down with the wheel"
$A scroll 300 350 12
sleep 0.6; shot step2b-scrolled

log "== tasks"
click 223 35
click 360 140
$A type "Buy oat milk"; $A key Return; sleep 0.6
shot step2c-added
click 53 228; sleep 0.5          # toggle the first task
shot step2c-toggled
click 159 183; sleep 0.5         # filter: done
shot step2c-filter-done
click 50 183; sleep 0.5          # filter: all
click 667 308; sleep 0.5         # edit the third task
$A key End
$A type " (renamed)"; $A key Return; sleep 0.8
shot step2c-renamed
click 727 348; sleep 0.6         # delete the fourth task
shot step2c-deleted
$A tree > "$res/step2c-tasks-tree.json"

log "== 1,000 rows"
click 305 35
click 594 102; sleep 1.5         # Fill 1,000
shot step2d-1000-rows
$A scroll 300 350 60
sleep 0.6; shot step2d-1000-rows-scrolled

log "== theme"
click 391 35; sleep 0.5
shot step2f-theme
click 56 334 0.1; shot step2f-theme-lift-midway
sleep 0.5; shot step2f-theme-lifted
click 146 334 0.6; shot step2f-theme-revealed
click 244 334 0.5; shot step2f-theme-pulse
click 244 334 0.3
log "done"
