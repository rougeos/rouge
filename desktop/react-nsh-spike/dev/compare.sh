#!/usr/bin/env bash
# Interleaved headless runs of the 1,000-row and 10,000-row tests: the signals baseline and React
# with each way of changing text and removing nodes. Inside the Linux machine.
#   compare.sh ROUNDS [PATCHED_NSH]
# PATCHED_NSH: an nsh CLI built with nsh-rt-remove-settext.patch (adds the "patched" variant).
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
rounds=${1:-3}; patched=${2:-}
export PATH=$HOME/nsh/x/nsh/bin:$PATH
cd "$here"; mkdir -p results/compare
summ() { # label log
  local js ops
  js=$(grep 'perf event js' "$2" | sed 's/.*js: //; s/µs//' | tr '\n' ' ')
  ops=$(grep 'perf commit' "$2" | sed 's/perf commit: \([0-9]*\) ops.*/\1/' | tr '\n' ' ')
  echo "$1 | js_us: $js | ops: $ops"
}
for r in $(seq "$rounds"); do
  (cd baseline && nsh test Big.test.tsx --trace) >results/compare/signals-big-$r.log 2>&1 || true
  summ "signals-baseline big r$r" results/compare/signals-big-$r.log
  for mode in replace signal; do
    NSH_REACT_TEXT=$mode node dev/build.mjs >/dev/null 2>&1
    for t in Big Virtual; do
      (cd app && nsh test $t.test.tsx --trace) >results/compare/react-$mode-$t-$r.log 2>&1 || true
      summ "react-$mode $t r$r" results/compare/react-$mode-$t-$r.log
    done
  done
  if [ -n "$patched" ]; then
    (cd baseline && "$patched" test Big.test.tsx --trace) >results/compare/signals-patchedcli-big-$r.log 2>&1 || true
    summ "signals-baseline (patched CLI) big r$r" results/compare/signals-patchedcli-big-$r.log
    node dev/build.mjs >/dev/null 2>&1
    for t in Big Virtual Churn App; do
      (cd app && "$patched" test $t.test.tsx --trace) >results/compare/react-patched-$t-$r.log 2>&1 || true
      summ "react-patched $t r$r" results/compare/react-patched-$t-$r.log
    done
  fi
done
