#!/usr/bin/env bash
# Single-app mode: is the app sized to the output? Runs --app with GNOME
# Calculator and GNOME Text Editor, records the window list, a screenshot and
# the client's configure/size protocol traffic.
# Usage: dev/single-app-check.sh [gpu|llvmpipe|pixman]
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"
OUT="$RES/single-app-$R"; rm -rf "$OUT"; mkdir -p "$OUT"

check() {
  local label="$1"; shift
  local N="spike-single-$label"
  rm -f "$XDG_RUNTIME_DIR/$N" "$XDG_RUNTIME_DIR/$N.ctl"
  WAYLAND_DEBUG=1 dbus-run-session -- "$BIN/compositor-spike" --socket "$N" --renderer "$R" --size 1920x1080 \
    --app "$@" >"$OUT/$label.log" 2>&1 &
  for _ in $(seq 1 300); do
    ctl "$N" list 2>/dev/null | python3 -c "import json,sys; w=json.load(sys.stdin)['windows']; sys.exit(0 if w and w[0]['width']>0 else 1)" && break
    sleep 0.1
  done
  sleep 2
  ctl "$N" list > "$OUT/$label-list.json"
  ctl "$N" screenshot "$OUT/$label.png" >/dev/null
  ctl "$N" quit >/dev/null 2>&1 || true
  sleep 1
  pkill -f "$1" 2>/dev/null || true
  python3 - "$label" "$OUT/$label-list.json" <<'PY' | tee -a "$OUT/single-app.txt"
import json, sys
w = json.load(open(sys.argv[2]))["windows"][0]
print(f"{sys.argv[1]}: window at {w['x']},{w['y']} size {w['width']}x{w['height']} (output 1920x1080)")
PY
  grep -E "xdg_toplevel#[0-9]+\.(configure|set_min_size|set_max_size)|xdg_surface#[0-9]+\.set_window_geometry" "$OUT/$label.log" \
    | sed 's/^\[[^]]*\] *//' | head -12 > "$OUT/$label-protocol.txt" || true
  rm -f "$OUT/$label.log"
}

check calculator gnome-calculator
check text-editor gnome-text-editor
echo "results in $OUT"
