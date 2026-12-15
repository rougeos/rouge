#!/usr/bin/env bash
# Run inside the Linux machine: every benchmark phase for the Rune apps, at both window sizes,
# in desktop/bench's own headless sway session. Raw data: results/bench-<phase>-<size>.jsonl.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../.." && pwd)
res=$here/../results
phases=${PHASES:-prep startup memory rows anim}
for size in ${SIZES:-800x600 1920x1080}; do
  w=${size%x*}; h=${size#*x}
  eval "$("$repo/desktop/bench/session.sh" start "$w" "$h")"
  for p in $phases; do
    [ "$p" = prep ] && [ "$size" != 800x600 ] && continue
    timeout 3000 python3 "$here/bench_rune.py" "$p" --size "$size" --out "$res/bench-$p-$size.jsonl" ${BENCH_ARGS:-} >/dev/null || echo "phase $p $size failed" >&2
  done
  "$repo/desktop/bench/session.sh" stop
done
