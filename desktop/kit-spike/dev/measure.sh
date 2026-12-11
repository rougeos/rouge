#!/usr/bin/env bash
# Step 7 measurements. Run inside the test session (dev/session.sh start) after
# `cargo build --release`. For each renderer and output mode: idle and animating,
# frame times from the host's own counters, CPU from /proc, memory from VmHWM/VmRSS.
set -euo pipefail
B=${KIT_BIN:-./target/release}
K="$B/kitctl"
SECS=${SECS:-6}
cpu_ticks() { awk '{print $14 + $15}' /proc/$1/stat; }
measure() { # pid label
  local pid=$1 t0 t1 c0 c1
  $K stats >/dev/null
  c0=$(cpu_ticks $pid); t0=$(date +%s.%N)
  sleep "$SECS"
  c1=$(cpu_ticks $pid); t1=$(date +%s.%N)
  local cpu; cpu=$(awk -v a=$c0 -v b=$c1 -v s=$t0 -v e=$t1 -v hz=$(getconf CLK_TCK) 'BEGIN{print (b-a)/hz/(e-s)*100}')
  $K stats | jq -c --arg l "$2" --arg cpu "$(printf %.0f "$cpu")" \
    '{case:$l, cpu_pct:($cpu|tonumber), frames, fps:(.fps*10|round/10), size, scale,
      avg_ms:(.avg_ms|map_values(.*100|round/100)), max_ms:(.max_total_ms*100|round/100)}'
}
for mode in "1920x1080 1" "3840x2160 2"; do
  set -- $mode
  swaymsg output HEADLESS-1 resolution "$1" scale "$2" >/dev/null
  for r in cpu gpu; do
    pkill -x kit-demo || true; sleep 0.5
    KIT_NO_ATSPI=1 KIT_RENDERER=$r "$B/kit-demo" > /tmp/kit-measure-$r.log 2>&1 &
    pid=$!
    until $K ids >/dev/null 2>&1; do sleep 0.3; done
    $K click tab-effects >/dev/null; sleep 1
    echo "# renderer=$r output=$1 scale=$2 ($(grep 'kit: renderer' /tmp/kit-measure-$r.log | cut -c15-))"
    measure $pid "idle"
    $K click loop-toggle >/dev/null
    measure $pid "animating"
    $K click loop-toggle >/dev/null; sleep 0.5
    # Full repaints forced back to back: the renderer's cost for the whole window.
    $K stats >/dev/null; for i in $(seq 30); do $K redraw >/dev/null; sleep 0.05; done
    $K stats | jq -c '{case:"forced full redraw x30", avg_ms:(.avg_ms|map_values(.*100|round/100)), max_ms:(.max_total_ms*100|round/100)}'
    grep -E 'VmHWM|VmRSS' /proc/$pid/status | tr -s ' \n' ' '; echo
    kill $pid; wait $pid 2>/dev/null || true
  done
done
swaymsg output HEADLESS-1 resolution 1920x1080 scale 1 >/dev/null
