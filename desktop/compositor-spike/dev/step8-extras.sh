#!/usr/bin/env bash
# What the first spike did not exercise: a layer-shell client (waybar), a
# GTK popup menu, and clipboard copy and paste between clients.
# Usage: dev/step8-extras.sh [gpu|llvmpipe|pixman]
source "$(dirname "$0")/lib.sh"
R="${1:-gpu}"
OUT="$RES/step8-extras-$R"; rm -rf "$OUT"; mkdir -p "$OUT"
N="spike-s8-$R"
start_comp "$N" "$OUT/compositor.log" --renderer "$R" --size 1600x900
trap 'stop_comp "$N"' EXIT
export WAYLAND_DISPLAY="$N"
log() { echo "$*" | tee -a "$OUT/extras.txt"; }

# 1. Layer shell: waybar, a top bar with a clock and a label.
cat > "$OUT/waybar-config.json" <<'JSON'
{ "layer": "top", "position": "top", "height": 32,
  "modules-left": ["custom/label"], "modules-right": ["clock"],
  "custom/label": { "format": "layer-shell bar (waybar)" }, "clock": { "format": "{:%H:%M}" } }
JSON
ctl "$N" spawn "exec waybar -c $OUT/waybar-config.json > $OUT/waybar.log 2>&1" >/dev/null
ctl "$N" spawn "exec foot --app-id=foot" >/dev/null
wait_window "$N" foot
sleep 2
ctl "$N" screenshot "$OUT/layer-shell.png" >/dev/null
read FX FY < <(ctl "$N" list | python3 -c "import json,sys; w=[x for x in json.load(sys.stdin)['windows'] if x['app_id']=='foot'][0]; print(w['x'], w['y'])")
log "layer shell: waybar running: $(pgrep -x waybar >/dev/null && echo yes || echo no); foot placed at $FX,$FY (output 1600x900, bar 32 px)"

# 2. Popup: open GNOME Calculator's main menu (the hamburger button).
ctl "$N" spawn "exec gnome-calculator" >/dev/null
wait_window "$N" org.gnome.Calculator 30
sleep 1.5
read CX CY < <(ctl "$N" list | python3 -c "import json,sys; w=[x for x in json.load(sys.stdin)['windows'] if x['app_id']=='org.gnome.Calculator'][0]; print(w['x'], w['y'])")
ctl "$N" click $((CX + 223)) $((CY + 23)) >/dev/null
sleep 2
ctl "$N" screenshot "$OUT/popup.png" >/dev/null
log "popup: clicked the calculator's menu button at $((CX + 223)),$((CY + 23)); see popup.png"
# Dismiss it by clicking outside (needs the popup grab), then check it is gone.
ctl "$N" click 1500 800 >/dev/null; sleep 1
ctl "$N" screenshot "$OUT/popup-dismissed.png" >/dev/null
log "popup: clicked outside at 1500,800; see popup-dismissed.png" 

# 3. Clipboard between clients.
#    a) wl-copy (one client) -> wl-paste (another client)
wl-copy "copied by wl-copy" & sleep 0.5
log "clipboard a) wl-copy -> wl-paste: '$(timeout 5 wl-paste -n 2>&1)'"
#    b) GTK app (calculator) copies its result -> wl-paste
CALC=$(window_id "$N" org.gnome.Calculator)
ctl "$N" focus "$CALC" >/dev/null
# After a popover closes GTK gives focus back to the menu button: click the entry first.
ctl "$N" click $((CX + 180)) $((CY + 310)) >/dev/null; sleep 0.3
ctl "$N" type '6*7' >/dev/null; ctl "$N" key enter >/dev/null; sleep 0.5
ctl "$N" key ctrl+a >/dev/null; ctl "$N" key ctrl+c >/dev/null; sleep 0.5
ctl "$N" screenshot "$OUT/calculator-before-copy-check.png" "$CALC" >/dev/null
log "clipboard b) GTK calculator ctrl+c -> wl-paste: '$(timeout 5 wl-paste -n 2>&1)'"
#    c) wl-copy -> paste into the terminal (ctrl+shift+v), then run it
wl-copy "echo pasted-into-foot-\$((40+2))" & sleep 0.5
FOOT=$(window_id "$N" foot)
ctl "$N" focus "$FOOT" >/dev/null; sleep 0.3
ctl "$N" key ctrl+shift+v >/dev/null; sleep 0.3
ctl "$N" key enter >/dev/null; sleep 0.8
ctl "$N" screenshot "$OUT/paste-into-foot.png" "$FOOT" >/dev/null
log "clipboard c) wl-copy -> foot ctrl+shift+v: see paste-into-foot.png (expects 'pasted-into-foot-42')"
pkill -x wl-copy || true
pkill -x waybar || true
echo "results in $OUT"
