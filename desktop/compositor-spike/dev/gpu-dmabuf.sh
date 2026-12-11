#!/usr/bin/env bash
# GPU path: dmabuf import from GL and Vulkan clients, and GTK4's renderers.
# Needs a machine with /dev/dri (the GPU VM). Usage: dev/gpu-dmabuf.sh [gpu|llvmpipe]
source "$(dirname "$0")/lib.sh"
R="${1:-gpu}"
OUT="$RES/gpu-dmabuf-$R"; rm -rf "$OUT"; mkdir -p "$OUT"
N="spike-dmabuf-$R"
start_comp "$N" "$OUT/compositor.log" --renderer "$R"
ctl "$N" info > "$OUT/info.json"

stats() { ctl "$N" stats | python3 -c "import json,sys; s=json.load(sys.stdin)['stats']; print(json.dumps({k: s[k] for k in ('commits','commits_dmabuf','commits_shm','commits_single_pixel','dmabuf_imports_ok','dmabuf_imports_failed','frames_drawn')}))"; }

# newest_window : id and app id of the newest window with content
newest_window() { ctl "$N" list | python3 -c "import json,sys; w=[x for x in json.load(sys.stdin)['windows'] if x['width']>0]; w and print(max(w, key=lambda x: x['id'])['id'], max(w, key=lambda x: x['id'])['app_id'])"; }

# run_client LABEL PROCESS COMMAND : start a client, screenshot its window,
# stop it, and record how its buffers reached the compositor.
run_client() {
  local label="$1" proc="$2" cmd="$3" W="" APP=""
  local before; before=$(stats)
  ctl "$N" spawn "$cmd > $OUT/$label.client.log 2>&1" >/dev/null
  for _ in $(seq 1 300); do read W APP < <(newest_window) || true; [ -n "$W" ] && break; sleep 0.1; done
  [ -n "$W" ] || { echo "$label: no window" | tee -a "$OUT/dmabuf.txt"; pkill -x "$proc" || true; return 0; }
  sleep 2
  ctl "$N" screenshot "$OUT/$label.png" "$W" >/dev/null
  local after; after=$(stats)
  ctl "$N" close "$W" >/dev/null; sleep 1
  pkill -x "$proc" 2>/dev/null || true
  for _ in $(seq 1 50); do [ -z "$(newest_window)" ] && break; sleep 0.1; done
  python3 - "$label" "$before" "$after" "$APP" <<'PY' | tee -a "$OUT/dmabuf.txt"
import json, sys
a, b = json.loads(sys.argv[2]), json.loads(sys.argv[3])
print(sys.argv[1] + " (app_id " + sys.argv[4] + "): " + json.dumps({k: b[k] - a[k] for k in b}))
PY
}

echo "# renderer: $(python3 -c "import json; print(json.load(open('$OUT/info.json'))['renderer'])")" | tee "$OUT/dmabuf.txt"
echo "# counters are deltas while each client ran" | tee -a "$OUT/dmabuf.txt"
run_client weston-simple-egl weston-simple-e "exec weston-simple-egl"
run_client weston-simple-dmabuf-egl weston-simple-d "exec weston-simple-dmabuf-egl"
run_client gtk4-calculator-default gnome-calculato "exec gnome-calculator"
run_client gtk4-calculator-ngl gnome-calculato "GSK_RENDERER=ngl exec gnome-calculator"
run_client gtk4-calculator-vulkan gnome-calculato "GSK_RENDERER=vulkan exec gnome-calculator"
run_client gtk4-calculator-cairo gnome-calculato "GSK_RENDERER=cairo exec gnome-calculator"
run_client vkcube vkcube "exec vkcube --wsi wayland"
ctl "$N" stats > "$OUT/stats.json"
stop_comp "$N"
grep -i "dmabuf\|error" "$OUT/compositor.log" | grep -v "^dbus" | head -20 > "$OUT/compositor-errors.txt" || true
echo "results in $OUT"
