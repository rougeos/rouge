#!/usr/bin/env bash
# Step 7: the layer-shell panel, with a normal window beside it; keyboard through a real click and
# the virtual keyboard; the panel's AT-SPI tree and an action by id.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/gtk-session/env
A="$here/atctl.py"
"$here/run.sh" stop; sleep 0.3
"$here/run.sh" gtk-rs-panel GSK_RENDERER=cairo >/dev/null
sleep 2
"$here/run.sh" gtk-rs-demo GSK_RENDERER=cairo >/dev/null
sleep 3
echo "== layer surfaces (sway): $(swaymsg -t get_outputs | jq -c '.[0].rect')"
echo "== demo window placed below the panel's exclusive zone: $(swaymsg -t get_tree | jq -c '[.. | objects | select(.pid?) | {name, rect}]')"
echo "== keyboard: click into the panel's field and type"
# A real click on the panel's field (top edge, left part), so the compositor gives the panel
# keyboard focus (OnDemand mode).
"$A" get gtk-rs-panel panel-search | jq -c '{id, bounds}'
"$here/input.sh" click 300 25
"$here/input.sh" type "firefox"
"$here/input.sh" key Return
sleep 0.4
"$A" get gtk-rs-panel panel-status | jq -c '{id, text}'
echo "== AT-SPI: the panel's tree and a click by id"
"$A" tree gtk-rs-panel | grep -v '"id": ""' | jq -c '{id, role, name, states}'
"$A" click gtk-rs-panel panel-apps
sleep 0.3
"$A" get gtk-rs-panel panel-status | jq -c '{id, text}'
"$here/run.sh" shot step7-panel >/dev/null
"$here/run.sh" stop
pkill -f gtk-rs-panel || true
