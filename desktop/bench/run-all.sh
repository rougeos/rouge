#!/usr/bin/env bash
# The whole benchmark, inside the benchmark machine. Each phase has a hard timeout.
#   desktop/bench/run-all.sh [phases...]     phases: memory rows anim startup (default: all)
# Results: desktop/bench/results/<phase>-<size>.jsonl. Screenshots: $BENCH_BUILD/shots.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
export BENCH_BUILD=${BENCH_BUILD:-$repo/build/bench}
export BENCH_SHOTS=${BENCH_SHOTS:-$BENCH_BUILD/shots}
phases=${*:-memory rows anim startup}
res=$here/results
mkdir -p "$res"
for size in 800x600 1920x1080; do
  eval "$("$here/session.sh" start "${size%x*}" "${size#*x}")"
  timeout 600 python3 "$here/bench.py" prep --out "$res/prep-$size.jsonl" >/dev/null
  for ph in $phases; do
    # Start-up is measured once: the first frame is drawn at each app's own initial size.
    [ "$ph" = startup ] && [ "$size" != 800x600 ] && continue
    echo "== $ph $size $(cut -d' ' -f1-3 /proc/loadavg)"
    timeout 3600 python3 "$here/bench.py" "$ph" --size "$size" --out "$res/$ph-$size.jsonl" >/dev/null 2>"$res/$ph-$size.err"
    echo "   exit $? $(date +%T)"
  done
  "$here/session.sh" stop
done
