#!/usr/bin/env bash
# The host's load changes this machine's speed by up to four times over minutes, so runs taken at
# different times do not compare. This runs the main variants in alternating rounds (start-up,
# interactions, heavier interactions), so each round compares variants under the same conditions;
# opt/dev/interleaved.py takes the median over rounds. Inside with-session.sh, from ~/rr-opt.
#   opt/dev/run-interleaved.sh ROUNDS CONFIG VARIANT...
set -uo pipefail
rounds=$1 cfg=$2; shift 2
mkdir -p opt/results/il
for r in $(seq 1 "$rounds"); do
  for v in "$@"; do
    timeout 600 python3 opt/dev/bench_opt.py --variant "$v" --config "$cfg" --tests startup,interact,heavy --repeat 5 --n-interact 12 \
      --out "opt/results/il/$v-$cfg-r$r.json" 2>/dev/null | tail -1 | cut -c1-120 || echo "bench $v $cfg r$r failed" >&2
  done
done
echo interleaved done
