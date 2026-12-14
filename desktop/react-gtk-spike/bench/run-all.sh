#!/usr/bin/env bash
# desktop/bench/run-all.sh for this proof's candidates. Run inside the machine, after
# `gtkx build` in the app's working copy. Each phase has a hard timeout.
#   bench/run-all.sh [phases...]    phases: memory rows startup (default: all)
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bench=$(cd "$here/../../bench" && pwd)
export BENCH_STATE=/tmp/rgtk-bench-sess BENCH_SCRATCH=/tmp/rgtk-bench-scratch
phases=${*:-memory rows startup}
res=$here/../results/bench
mkdir -p "$res"
for size in 800x600 1920x1080; do
  eval "$("$bench/session.sh" start "${size%x*}" "${size#*x}")"
  timeout 300 python3 "$here/bench_gtkx.py" prep --out "$res/prep-$size.jsonl" >/dev/null 2>"$res/prep-$size.err"
  for ph in $phases; do
    [ "$ph" = startup ] && [ "$size" != 800x600 ] && continue
    extra=()
    # The one-row change also runs the non-virtualised task list.
    [ "$ph" = rows ] && extra=(--apps react-gtkx-node-tasks,react-gtkx-node-tasks-plain,react-gtkx-bun-tasks,react-gtkx-bun-tasks-plain)
    echo "== $ph $size $(cut -d' ' -f1-3 /proc/loadavg) $(date +%T)"
    timeout 3600 python3 "$here/bench_gtkx.py" "$ph" --size "$size" "${extra[@]}" --out "$res/$ph-$size.jsonl" >/dev/null 2>"$res/$ph-$size.err"
    echo "   exit $? $(date +%T)"
  done
  "$bench/session.sh" stop
done
