#!/usr/bin/env bash
# Step 1: each runtime flag or environment setting alone (default configuration), on the
# optimisation bundle. Run inside the machine from ~/rr-opt (opt/dev/m.sh), inside
# opt/dev/with-session.sh.   opt/dev/run-step1.sh [VARIANTS...]
set -uo pipefail
mkdir -p opt/results
vs=${*:-node-arena1 bun-arena1 node-jitless node-lite node-maxlazy node-stgc node-pool0 node-semi1 node-uv1 node-cc node-trim node-mimalloc node-jemalloc node-lean node-lean-lite bun-smol bun-nojit bun-gc1}
for v in $vs; do
  timeout 600 python3 opt/dev/bench_opt.py --variant "$v" --config default --tests startup,memory,interact,heavy,idle,sizes \
    --out "opt/results/s1-$v-default.json" 2>/dev/null | tail -1 | cut -c1-400 || echo "bench $v failed" >&2
done
