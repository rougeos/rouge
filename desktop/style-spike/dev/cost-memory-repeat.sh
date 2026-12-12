#!/usr/bin/env bash
# Repeat the memory measurement (which also records CPU at 3 s) REPS more times per
# stylesheet, so medians are possible. Same setup as dev/cost.sh, which must have run first.
#   dev/cost-memory-repeat.sh OUTDIR [reps]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
repo=$(cd "$here/../.." && pwd)
out=$1 reps=${2:-3}
export BENCH_BUILD=$repo/build/style-spike/bench
eval "$("$repo/desktop/bench/session.sh" start 800 600)"
trap '"$repo/desktop/bench/session.sh" stop >/dev/null 2>&1 || true' EXIT
for r in $(seq "$reps"); do
  for style in none used full full-palette; do
    STYLE=$style python3 "$repo/desktop/bench/bench.py" memory --apps dioxus-min --configs default,single \
      --size 800x600 --out "$out/memory-$style-rep$r.jsonl" > /dev/null
  done
  echo "rep $r done, load $(cut -d' ' -f1-3 /proc/loadavg)"
done
