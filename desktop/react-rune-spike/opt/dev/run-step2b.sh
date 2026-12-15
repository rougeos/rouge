#!/usr/bin/env bash
# The second measurement queue: JavaScriptCore, the start-up snapshot, Deno, the Bun executable,
# the runtime floor and the shared runtime. Run inside the machine from ~/rr-opt (opt/dev/m.sh),
# inside opt/dev/with-session.sh, after run-step12.sh.
set -uo pipefail
mkdir -p opt/results
timeout 120 node opt/dev/build-opt.mjs >/dev/null 2>&1
timeout 120 node opt/dev/build-opt.mjs --target qjs --out dist-opt/app-qjs.mjs >/dev/null 2>&1
timeout 120 node opt/dev/build-opt.mjs --target qjs --format iife --out dist-opt/app-jsc.js >/dev/null 2>&1
timeout 120 node opt/snapshot/build.mjs >/dev/null 2>&1
timeout 120 node --snapshot-blob dist-opt/snap.blob --build-snapshot dist-opt/snap-entry.cjs >/dev/null 2>&1
t=startup,memory,interact,heavy,idle,sizes
for v in jsc node-snapshot; do
  for cfg in default single; do
    timeout 900 python3 opt/dev/bench_opt.py --variant "$v" --config "$cfg" --tests "$t" --sizes 800x600,1920x1080 \
      --out "opt/results/s2-$v-$cfg.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v $cfg failed" >&2
  done
done
for v in deno bun-exe; do
  timeout 900 python3 opt/dev/bench_opt.py --variant "$v" --config default --tests "$t" --sizes 800x600 \
    --out "opt/results/s2-$v-default.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v failed" >&2
done
for cfg in default single; do
  timeout 600 python3 opt/dev/floor.py --config "$cfg" --out "opt/results/floor-$cfg.json" 2>&1 | tail -3
  timeout 900 python3 opt/shared/measure.py --config "$cfg" --out "opt/results/shared-$cfg.json" 2>&1 | tail -3
done
for cfg in default single; do
  timeout 120 python3 opt/dev/pure_rune.py --bin "$HOME/rune-spike/target/release/rune-demo" --config "$cfg" --out "opt/results/pure-rune-$cfg.json"
done
"$(dirname "$0")/run-wakeups.sh"
"$(dirname "$0")/run-interleaved.sh" 3 default node bun node-anythread bun-anythread node-at-lite bun-at-arena1 libnode node-snapshot jsc qjs qjs-preact node-at-preact
# Step 4: the candidate combinations in full, 800x600 and 1920x1080, then with Rune's shipped
# painter (start-up and memory).
for v in node-at-lite bun-at-arena1 qjs qjs-preact; do
  timeout 900 python3 opt/dev/bench_opt.py --variant "$v" --config default --tests "$t" --sizes 800x600,1920x1080 \
    --out "opt/results/s4-$v-default.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v failed" >&2
  timeout 600 python3 opt/dev/bench_opt.py --variant "$v" --config default --painter shipped --tests startup,memory --sizes 800x600,1920x1080 \
    --out "opt/results/s4-$v-shipped.json" 2>/dev/null | tail -1 | cut -c1-200 || echo "bench $v shipped failed" >&2
done
echo step2b done
