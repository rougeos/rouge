#!/usr/bin/env bash
# Screenshots of interactive states in the running demo (inside the machine, in the
# session, run from the build workspace): hover, pressed (active), keyboard focus
# (focus-visible), the hover transition, and the dark theme.
#   dev/states.sh PREFIX OUTDIR
set -euo pipefail
prefix=$1 out=$2
. /tmp/dx-session/env
P=/tmp/dx-session/vinput
send() { echo "$*" > "$P"; sleep 0.05; }
crop() { grim -g "$1" "$out/$prefix-$2.png"; }
card="384,100 372x200"
send move 1000 1000; sleep 0.5
crop "$card" card-rest
send move 445 260; sleep 0.6
crop "$card" hover-primary
send down; sleep 0.3
crop "$card" active-primary
send up; send move 1000 1000; sleep 0.5
# Keyboard focus: click on empty card area, then Tab to the first button.
send move 600 150; send click; sleep 0.2
wtype -k Tab; sleep 0.4
crop "$card" focus-visible-1
wtype -k Tab; sleep 0.4
crop "$card" focus-visible-2
wtype -k Tab; sleep 0.4
crop "784,100 372x200" focus-input
send move 1000 1000; sleep 0.5
# Hover transition: shots at 100 ms and after it settles.
send move 560 660; sleep 0.1
crop "384,580 372x240" lift-100ms
sleep 0.8
crop "384,580 372x240" lift-settled
send move 1000 1000; sleep 0.5
# Dark theme via the toggle.
send move 1480 52; send click; send move 1000 1050; sleep 0.8
grim "$out/$prefix-dark.png"
send move 1480 52; send click; send move 1000 1050; sleep 0.5
echo done
