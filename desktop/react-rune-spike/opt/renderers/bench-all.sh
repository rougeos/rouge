#!/usr/bin/env bash
# Step 3 measurements: every renderer bundle through the round's driver, on Node, one after the
# other. Run inside the machine copy, inside opt/dev/with-session.sh, after build-all.sh:
#   opt/dev/m.sh opt/dev/with-session.sh opt/renderers/bench-all.sh [name ...]
# Names: react react-nomemo react-rc react-rc-nomemo preact solid (default: all).
set -uo pipefail
mkdir -p opt/results
declare -A VAR=([react]=node [react-nomemo]=node-react-nomemo [react-rc]=node-react-rc [react-rc-nomemo]=node-react-rc-nomemo [preact]=node-preact [solid]=node-solid)
declare -A BUN=([react]=dist-opt/app.mjs [react-nomemo]=dist-opt/react-nomemo.mjs [react-rc]=dist-opt/react-rc.mjs [react-rc-nomemo]=dist-opt/react-rc-nomemo.mjs [preact]=dist-opt/preact.mjs [solid]=dist-opt/solid.mjs)
names=("$@"); [ ${#names[@]} -eq 0 ] && names=(react react-rc react-rc-nomemo react-nomemo preact solid)
for n in "${names[@]}"; do
  timeout 1500 python3 opt/dev/bench_opt.py --variant "${VAR[$n]}" --bundle "${BUN[$n]}" \
    --tests startup,memory,interact,heavy,idle,sizes --sizes 800x600 --repeat 7 --out "opt/results/s3-$n${S3_SUFFIX:-}.json" \
    || echo "bench $n failed" >&2
done
