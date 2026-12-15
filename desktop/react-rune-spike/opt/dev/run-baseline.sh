#!/usr/bin/env bash
# Step 0: the proof's benchmark unchanged (dev/bench.py, CPU painter, its own bundle), then the
# optimisation round's driver on the same runtimes in both configurations of desktop/bench.
# Run inside the machine from ~/rr-opt (through opt/dev/m.sh), inside opt/dev/with-session.sh.
set -uo pipefail
mkdir -p opt/results results
for rt in node bun; do
  timeout 900 python3 dev/bench.py --runtime $rt --bundle dist/app.mjs --painter cpu --out opt/results/s0-proof-$rt-cpu.json >/dev/null || echo "proof bench $rt failed" >&2
done
for rt in node bun; do
  for cfg in default single; do
    timeout 900 python3 opt/dev/bench_opt.py --variant $rt --config $cfg --sizes 800x600,1920x1080 --out opt/results/s0-$rt-$cfg.json || echo "bench $rt $cfg failed" >&2
  done
done
