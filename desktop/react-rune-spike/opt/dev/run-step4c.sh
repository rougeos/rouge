#!/usr/bin/env bash
# Step 4, third part: QuickJS-ng with one malloc arena, as the Node and Bun combinations have it.
# Inside with-session.sh, from ~/rr-opt.
set -uo pipefail
t=startup,memory,interact,heavy,idle,sizes
v=qjs-arena1
timeout 900 python3 opt/dev/bench_opt.py --variant "$v" --config default --tests "$t" --sizes 800x600,1920x1080 \
  --out "opt/results/s4-$v-default.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v failed" >&2
timeout 600 python3 opt/dev/bench_opt.py --variant "$v" --config default --painter shipped --tests startup,memory --sizes 800x600,1920x1080 \
  --out "opt/results/s4-$v-shipped.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v shipped failed" >&2
echo step4c done
