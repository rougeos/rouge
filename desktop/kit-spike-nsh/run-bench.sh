#!/usr/bin/env bash
# Runs desktop/bench's measurements on the packaged NSH apps (through bench-nsh.py), in a fresh
# headless session per window size. Inside the machine, with the packages staged in ~/nsh/pkg
# (min/nshmin, demo/nshdemo). Output: results/bench-<size>.jsonl.
#   run-bench.sh [800x600|1920x1080 ...]
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
export BENCH_STATE=$HOME/nsh/session BENCH_SCRATCH=$HOME/nsh/scratch
apps=nsh-min,nsh-tasks,nsh-tasks-each
"$here/tools/stop.sh" all
python3 "$here/bench-nsh.py" prep
sizes=("$@"); [ ${#sizes[@]} -eq 0 ] && sizes=(800x600 1920x1080)
for size in "${sizes[@]}"; do
  out=$here/results/bench-$size.jsonl
  "$here/../bench/session.sh" stop >/dev/null 2>&1
  eval "$("$here/../bench/session.sh" start "${size%x*}" "${size#*x}")"
  B="timeout 900 python3 $here/bench-nsh.py"
  $B startup --apps $apps --runs 10 --size "$size" --out "$out"
  $B memory --apps $apps --size "$size" --out "$out"
  $B rows --apps nsh-tasks,nsh-tasks-each --size "$size" --out "$out"
  # GTK's default renderer (no GPU here: what GTK picks without one) for the minimal app
  NSH_GSK= $B memory --apps nsh-min --configs default --size "$size" --out "$here/results/bench-$size-gsk-default.jsonl"
done
"$here/../bench/session.sh" stop >/dev/null 2>&1
