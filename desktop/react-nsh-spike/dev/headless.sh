#!/usr/bin/env bash
# Builds the React bundle and runs the headless tests with Native Shell's trace, inside the Linux
# machine. Writes results/<mode>-<test>.log and prints per-press JS time, ops and live nodes.
#   headless.sh [replace|signal] [TEST...]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
mode=${1:-replace}; shift || true
tests=${*:-App.test.tsx Big.test.tsx Virtual.test.tsx Churn.test.tsx}
export PATH=$HOME/nsh/x/nsh/bin:$PATH
cd "$here"
NSH_REACT_TEXT=$mode node dev/build.mjs >/dev/null 2>&1
mkdir -p results
for t in $tests; do
  log=results/$mode-${t%.test.tsx}.log
  (cd app && nsh test "$t" --trace) >"$log" 2>&1 || true
  echo "== $mode $t: $(grep -E '^(✓|✗) [0-9]+ test' "$log" || tail -3 "$log")"
  echo "   js µs: $(grep 'perf event js' "$log" | sed 's/.*js: //; s/µs//' | tr '\n' ' ')"
  echo "   ops:   $(grep 'perf commit' "$log" | sed 's/perf commit: \([0-9]*\) ops.*/\1/' | tr '\n' ' ')"
  echo "   nodes: $(grep 'perf commit' "$log" | sed 's/.* \([0-9]*\) nodes/\1/' | tr '\n' ' ')"
done
