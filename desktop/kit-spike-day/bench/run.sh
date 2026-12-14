#!/usr/bin/env bash
# The uniform benchmark (desktop/bench) for Day, inside the Linux machine.
#   desktop/kit-spike-day/bench/run.sh [phases...]   phases: memory rows startup (default: all)
# Results: desktop/kit-spike-day/results/bench/<phase>-<size>.jsonl
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
spike=$(cd "$here/.." && pwd)
bin=${DAY_BENCH_BIN:-$HOME/day-spike/bin}
export DAY_BENCH_BIN=$bin BENCH_SCRATCH=${BENCH_SCRATCH:-$HOME/day-spike/bench-scratch}
target=${DAY_SPIKE_TARGET:-$HOME/day-spike/target}
mkdir -p "$bin"
strip -o "$bin/day-demo" "$target/release/day-demo"
strip -o "$bin/day-min" "$target/release/day-min"
gcc -O2 -o "$bin/gtk-min" "$spike/../bench/apps/gtk-min.c" $(pkg-config --cflags --libs gtk4) && strip "$bin/gtk-min"
ls -l "$bin"
phases=${*:-memory rows startup}
res=$spike/results/bench
mkdir -p "$res"
apps=${APPS:-gtk-min,day-min,day-tasks}
for size in 800x600 1920x1080; do
  eval "$(BENCH_STATE=$HOME/day-spike/bench-session "$spike/../bench/session.sh" start "${size%x*}" "${size#*x}")"
  timeout 300 python3 "$here/day_bench.py" prep --out "$res/prep-$size.jsonl" >/dev/null
  for ph in $phases; do
    [ "$ph" = startup ] && [ "$size" != 800x600 ] && continue
    echo "== $ph $size $(cut -d' ' -f1-3 /proc/loadavg)"
    a=$apps; [ "$ph" = rows ] && a=day-tasks
    timeout 1800 python3 "$here/day_bench.py" "$ph" --apps "$a" --size "$size" --out "$res/$ph-$size.jsonl" >/dev/null 2>"$res/$ph-$size.err"
    echo "   exit $? $(date +%T)"
  done
  BENCH_STATE=$HOME/day-spike/bench-session "$spike/../bench/session.sh" stop
done
