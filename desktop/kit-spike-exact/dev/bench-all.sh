#!/usr/bin/env bash
# The desktop/bench measurements for this spike, in desktop/bench's own headless sway session
# (scale 1, pixman), both window sizes. Results: results/bench/<phase>-[TAG-]<size>.jsonl.
# PHASES, APPS and TAG (a file-name tag for a partial re-run) may be set in the environment.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../.." && pwd)
source ~/exact-spike/env.sh
T=$CARGO_TARGET_DIR/host-dev
export BENCH_BIN=$HOME/exact-spike/bench-bin
export BENCH_SCRATCH=/tmp/bench-exact-scratch
export BENCH_STATE=/tmp/bench-exact-session
mkdir -p "$BENCH_BIN" "$here/../results/bench"
for b in min-linux tasks-linux demo-linux; do strip -o "$BENCH_BIN/$b" "$T/$b"; done
# The animation plan: the demo on its Visual tab with the pulse animation running.
export ANIM_PLAN=$HOME/exact-spike/hot/anim.plan
( cd ~/exact-spike/apps/demo
  cp app.contract /tmp/exact-anim-src.contract
  sed -i 's/state tab = "basics"/state tab = "visual"/; s/state animate = false/state animate = true/' app.contract
  bun exact.mjs contract build app.contract -o "$ANIM_PLAN" --errors-only >/dev/null 2>&1
  cp /tmp/exact-anim-src.contract app.contract )
ls -l "$BENCH_BIN" "$ANIM_PLAN"
res=$here/../results/bench
export BENCH_SHOTS=$res/shots
for size in 800x600 1920x1080; do
  eval "$("$repo/desktop/bench/session.sh" start "${size%x*}" "${size#*x}")"
  timeout 300 python3 "$here/bench-exact.py" prep --out "$res/prep-$size.jsonl" >/dev/null
  for ph in ${PHASES:-memory rows anim startup}; do
    [ "$ph" = startup ] && [ "$size" != 800x600 ] && continue
    echo "== $ph $size $(cut -d' ' -f1-3 /proc/loadavg) $(date +%T)"
    f=$ph-${TAG:+$TAG-}$size
    a=${APPS:-}
    [ "$ph" = anim ] && a=exact-anim,exact-anim-gpu
    [ "$ph" = startup ] && [ -z "$a" ] && a=exact-min,exact-min-gpu,exact-tasks,exact-tasks-gpu
    timeout 1800 python3 "$here/bench-exact.py" "$ph" --size "$size" ${a:+--apps $a} --out "$res/$f.jsonl" >/dev/null 2>"$res/$f.err"
    echo "   exit $?"
  done
  "$repo/desktop/bench/session.sh" stop
done
