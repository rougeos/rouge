#!/usr/bin/env bash
# D54 performance: CPU per frame while scrolling the 10,000-row list and while the Visual tab
# animates, in the scale-1.5 session (window 1280x720 logical = 1920x1080 pixels), on the CPU
# painter and on Vello (GPU path, lavapipe here). Frames are wl_surface.commit requests in the
# Wayland protocol log. Scrolling: 4 wheel steps every 50 ms for 6 s through the virtual pointer.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/exact-session/env
I=$here/input.sh
out=$here/../results/perf-scroll-anim.txt
: > "$out"
log=/tmp/exact-session/demo.log
ns() { cat /proc/$1/task/*/schedstat 2>/dev/null | awk '{s+=$1} END {print s}'; }
commits() { grep -c '\.commit()' "$log"; }
measure() { # label pid secs
  local f0 c0 t0 f1 c1 t1
  f0=$(commits); c0=$(ns $2); t0=$(date +%s%N)
  "${@:4}"
  f1=$(commits); c1=$(ns $2); t1=$(date +%s%N)
  python3 -c "
f=$f1-$f0; c=($c1-$c0)/1e6; t=($t1-$t0)/1e9
print(f'$1: {t:.1f} s, {f} frames ({f/t:.1f}/s), CPU {c/t/10:.0f}% of one core, {c/f if f else 0:.2f} ms CPU per frame')" >> "$out"
}
scroll_for() { local end=$(( $(date +%s) + $1 )); while [ "$(date +%s)" -lt "$end" ]; do $I scroll 120; sleep 0.05; done; }
for p in cpu gpu; do
  for cfg in default single; do
    "$here/run.sh" stop; sleep 0.5
    if [ $cfg = single ]; then
      RUN_PREFIX="taskset -c 3" "$here/run.sh" demo EXACT_PAINTER=$p WAYLAND_DEBUG=client MALLOC_ARENA_MAX=1 LP_NUM_THREADS=0 >/dev/null
    else
      "$here/run.sh" demo EXACT_PAINTER=$p WAYLAND_DEBUG=client >/dev/null
    fi
    sleep 4
    pid=$(pgrep -f 'host-dev/demo-linux' | head -1)
    echo "== painter $p, $cfg, threads $(grep Threads /proc/$pid/status | cut -f2)" >> "$out"
    $I click 196 24; sleep 1.5; $I move 640 400; sleep 0.3
    measure "scroll 10,000 rows" "$pid" 6 scroll_for 6
    $I click 337 24; sleep 1; $I click 347 99; sleep 1
    measure "pulse animation (Visual tab)" "$pid" 6 sleep 6
    $I click 246 99; sleep 0.05
    measure "layout transition (one 300 ms width change)" "$pid" 1 sleep 1
  done
done
"$here/run.sh" stop
cat "$out"
