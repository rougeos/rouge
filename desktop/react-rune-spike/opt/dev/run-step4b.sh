#!/usr/bin/env bash
# Step 4, second part: Bun with the quiet GC settings, in full, and in interleaved rounds with the
# other React-on-Bun/Node candidates and QuickJS. Inside with-session.sh, from ~/rr-opt.
set -uo pipefail
t=startup,memory,interact,heavy,idle,sizes
for v in bun-at-quiet node-at-arena1; do
  timeout 900 python3 opt/dev/bench_opt.py --variant "$v" --config default --tests "$t" --sizes 800x600,1920x1080 \
    --out "opt/results/s4-$v-default.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v failed" >&2
  timeout 600 python3 opt/dev/bench_opt.py --variant "$v" --config default --painter shipped --tests startup,memory --sizes 800x600,1920x1080 \
    --out "opt/results/s4-$v-shipped.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v shipped failed" >&2
done
mkdir -p opt/results/il4
for r in 1 2 3; do
  for v in bun-at-quiet bun-at-arena1; do
    timeout 600 python3 opt/dev/bench_opt.py --variant "$v" --config default --tests startup,interact,heavy --repeat 5 --n-interact 12 \
      --out "opt/results/il4/$v-default-r$r.json" 2>/dev/null | tail -1 | cut -c1-120 || echo "bench $v r$r failed" >&2
  done
done
echo step4b done
