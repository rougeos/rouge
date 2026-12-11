#!/usr/bin/env bash
# Step 5b: cost of an agent desktop, per rendering path. Release build,
# 1920x1080, scale 1. Usage: dev/step5-measure.sh [llvmpipe|pixman] [seconds]
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"; S="${2:-10}"
OUT="$RES/step5-measure-$R${TAG:+-$TAG}"; rm -rf "$OUT"; mkdir -p "$OUT"
M() { python3 "$HERE/dev/measure.py" "$@"; }
# Never leave desktops behind if a step fails.
trap 'for n in 1 2 3; do stop_comp "m-$n"; done' EXIT
app_pid() { ctl "$1" list | python3 -c "import json,sys; print([w['pid'] for w in json.load(sys.stdin)['windows'] if w['app_id']=='$2'][0])"; }

{
echo "# renderer: $R, sample window ${S}s, $(nproc) CPUs, $(uname -m), LP_NUM_THREADS=${LP_NUM_THREADS:-default}, extra args: ${EXTRA:-none}"
load() { echo "load average: $(cut -d" " -f1-3 /proc/loadavg)"; }
load

echo "## startup: time from process start to first frame (5 runs each)"
for i in 1 2 3 4 5; do
  start_comp "ttff-$i" "$OUT/ttff-$i.log" --renderer "$R" ${EXTRA:-} --spawn "exec foot --app-id=foot"
  wait_window "ttff-$i" foot
  sleep 0.5
  ctl "ttff-$i" stats | python3 -c "import json,sys; s=json.load(sys.stdin)['stats']; print(json.dumps({'run': $i, 'first_frame_ms': round(s['first_frame_ms'],1), 'first_window_frame_ms (foot spawned at start)': round(s['first_window_frame_ms'],1)}))"
  stop_comp "ttff-$i"; sleep 0.3
done

idle_frames() {
python3 - "$OUT" "$1" <<'PY'
import json, sys
for n in (1, 2, 3):
    a = json.load(open(f"{sys.argv[1]}/stats-{sys.argv[2]}-0-{n}.json"))["stats"]
    b = json.load(open(f"{sys.argv[1]}/stats-{sys.argv[2]}-1-{n}.json"))["stats"]
    print(json.dumps({"desktop": n, "frames_drawn": b["frames_drawn"] - a["frames_drawn"],
                      "repaints": b["repaints"] - a["repaints"], "client_commits": b["commits"] - a["commits"]}))
PY
}
echo "## three empty desktops, idle"
for n in 1 2 3; do start_comp "m-$n" "$OUT/m-$n.log" --renderer "$R" ${EXTRA:-}; done
sleep 2
for n in 1 2 3; do ctl "m-$n" stats > "$OUT/stats-empty-0-$n.json"; done
M "$S" "$(comp_pid m-1):compositor-1" "$(comp_pid m-2):compositor-2" "$(comp_pid m-3):compositor-3"
for n in 1 2 3; do ctl "m-$n" stats > "$OUT/stats-empty-1-$n.json"; done
idle_frames empty

echo "## the same three desktops, each running GNOME Calculator, idle (measured after GTK's 10 s caret-blink timeout)"
for n in 1 2 3; do
  ctl "m-$n" spawn 'exec gnome-calculator' >/dev/null
  wait_window "m-$n" org.gnome.Calculator 30
done
sleep 15
for n in 1 2 3; do ctl "m-$n" stats > "$OUT/stats-calc-0-$n.json"; done
M "$S" "$(comp_pid m-1):compositor-1" "$(comp_pid m-2):compositor-2" "$(comp_pid m-3):compositor-3" \
  "$(app_pid m-1 org.gnome.Calculator):calculator-1"
for n in 1 2 3; do ctl "m-$n" stats > "$OUT/stats-calc-1-$n.json"; done
idle_frames calc

load
echo "## desktop 1 while weston-simple-shm animates (60 fps, 250x250 shm client)"
ctl m-1 spawn 'exec weston-simple-shm' >/dev/null
sleep 2
SHM=$(pgrep -n weston-simple-s || true)
ctl m-1 stats > "$OUT/stats-shm-0.json"
M "$S" "$(comp_pid m-1):compositor-1" "$SHM:weston-simple-shm"
ctl m-1 stats > "$OUT/stats-shm-1.json"
python3 -c "import json; a=json.load(open('$OUT/stats-shm-0.json'))['stats']; b=json.load(open('$OUT/stats-shm-1.json'))['stats']; f=b['frames_drawn']-a['frames_drawn']; print(json.dumps({'frames_per_s': round(f/$S,1), 'avg_render_ms': round((b['total_render_us']-a['total_render_us'])/max(f,1)/1000,2), 'of_which_import_ms': round((b['total_build_us']-a['total_build_us'])/max(f,1)/1000,2)}))"
pkill -n weston-simple-s || true

load
echo "## desktop 2 while a 1600x900 terminal scrolls continuously (yes | foot)"
ctl m-2 spawn "exec foot --app-id=scroll --window-size-pixels=1600x900 sh -c 'yes \"scrolling text line for the measurement, scrolling text line for the measurement\"'" >/dev/null
wait_window m-2 scroll
sleep 2
ctl m-2 stats > "$OUT/stats-scroll-0.json"
M "$S" "$(comp_pid m-2):compositor-2" "$(app_pid m-2 scroll):foot-scrolling"
ctl m-2 stats > "$OUT/stats-scroll-1.json"
python3 -c "import json; a=json.load(open('$OUT/stats-scroll-0.json'))['stats']; b=json.load(open('$OUT/stats-scroll-1.json'))['stats']; f=b['frames_drawn']-a['frames_drawn']; print(json.dumps({'frames_per_s': round(f/$S,1), 'avg_render_ms': round((b['total_render_us']-a['total_render_us'])/max(f,1)/1000,2), 'of_which_import_ms': round((b['total_build_us']-a['total_build_us'])/max(f,1)/1000,2)}))"

echo "## memory of everything in one desktop (desktop 3): compositor, calculator, dbus-daemon"
C3=$(comp_pid m-3)
BUS3=$(ps -o pid=,args= --ppid "$(ps -o ppid= -p "$C3" | tr -d ' ')" | awk '/dbus-daemon/{print $1}' | head -1)
M 1 "$C3:compositor-3" "$(app_pid m-3 org.gnome.Calculator):calculator-3" ${BUS3:+"$BUS3:dbus-daemon-3"}

for n in 1 2 3; do stop_comp "m-$n"; done
} 2>&1 | tee "$OUT/measure.txt"
