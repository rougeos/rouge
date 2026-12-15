#!/usr/bin/env bash
# Steps 0 to 2 with the optimisation round's driver: the proof's runtimes, then the structural
# variants (any-thread, libnode, QuickJS-ng embedded), each in both configurations; then the
# flags (run-step1.sh). Run inside the machine from ~/rr-opt (opt/dev/m.sh), inside
# opt/dev/with-session.sh.
set -uo pipefail
mkdir -p opt/results
timeout 120 node opt/dev/build-opt.mjs >/dev/null 2>&1
timeout 120 node opt/dev/build-opt.mjs --target qjs --out dist-opt/app-qjs.mjs >/dev/null 2>&1
t=startup,memory,interact,heavy,idle,sizes
for v in node bun qjs node-anythread bun-anythread libnode node24; do
  for cfg in default single; do
    p=s12; case $v in node|bun) p=s0;; esac
    timeout 900 python3 opt/dev/bench_opt.py --variant "$v" --config "$cfg" --tests "$t" --sizes 800x600,1920x1080 \
      --out "opt/results/$p-$v-$cfg.json" 2>/dev/null | tail -1 | cut -c1-300 || echo "bench $v $cfg failed" >&2
  done
done
"$(dirname "$0")/run-step1.sh"
