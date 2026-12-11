#!/usr/bin/env bash
# Start-up and memory measurements. Run inside the build machine (starts the compositor if needed):
#   tools/measure.sh <runtime> <bundle> [instances]
# runtime: node | bun | deno | qjs ; bundle: dist/hello.mjs, dist/app.mjs, dist/l0-bare.mjs, ...
#          (for qjs use dist-qjs/...).
# Starts <instances> copies one after another, each left running. Per instance, one JSON line:
# time to first frame (from just before exec), and 2 s after it: RSS, PSS, USS (private), peak RSS
# (VmHWM), and idle CPU over the next 3 s. Then totals with all instances running.
# File caches are warm (binaries and bundles were just read), so this is a warm start.
set -euo pipefail
cd "$(dirname "$0")/.."
eval "$(dev/compositor.sh)"
rt="$1"; bundle="$2"; n="${3:-3}"
pids=()
mem() { # pid -> "rss_kb pss_kb uss_kb"
  awk '/^Rss:/{r=$2} /^Pss:/{p=$2} /^Private_Clean:/{u+=$2} /^Private_Dirty:/{u+=$2} END{print r, p, u}' "/proc/$1/smaps_rollup"
}
ticks() { awk '{print $14+$15}' "/proc/$1/stat"; }
cmd() {
  case "$rt" in
    node) echo "node $bundle" ;;
    bun) echo "bun $bundle" ;;
    deno) echo "deno run -A --quiet $bundle" ;;
    qjs) echo "$CARGO_TARGET_DIR/release/qjs-host $bundle" ;;
    llrt) echo "llrt $bundle" ;;
  esac
}
cleanup() { [ ${#pids[@]} -gt 0 ] && kill "${pids[@]}" 2>/dev/null || true; }
trap cleanup EXIT
for i in $(seq 1 "$n"); do
  log=$(mktemp)
  START_AT=$(date +%s%3N) APP_TITLE="m$i" APP_DB="/tmp/react-spike-measure-$i.db" NODE_ENV=production \
    setsid $(cmd) >"$log" 2>&1 &
  pid=$!
  pids+=("$pid")
  for _ in $(seq 300); do grep -q first-frame "$log" && break; sleep 0.05; done
  if ! grep -q first-frame "$log"; then echo "{\"error\":\"no first frame in 15 s\",\"log\":$(head -c 400 "$log" | python3 -c 'import json,sys;print(json.dumps(sys.stdin.read()))')}"; exit 1; fi
  ff=$(grep -o '"sinceExternalStartMs":[0-9]*' "$log" | head -1 | cut -d: -f2)
  sleep 2
  read -r rss pss uss < <(mem "$pid")
  hwm=$(awk '/^VmHWM:/{print $2}' "/proc/$pid/status")
  t0=$(ticks "$pid"); sleep 3; t1=$(ticks "$pid")
  cpu=$(python3 -c "print(round(($t1-$t0)/$(getconf CLK_TCK)/3*100,2))")
  echo "{\"runtime\":\"$rt\",\"bundle\":\"$bundle\",\"instance\":$i,\"firstFrameMs\":${ff:-null},\"rssMiB\":$((rss/1024)),\"pssMiB\":$((pss/1024)),\"ussMiB\":$((uss/1024)),\"peakRssMiB\":$((hwm/1024)),\"idleCpuPct\":$cpu}"
done
tot_pss=0; tot_uss=0; tot_rss=0
for p in "${pids[@]}"; do read -r rss pss uss < <(mem "$p"); tot_rss=$((tot_rss+rss)); tot_pss=$((tot_pss+pss)); tot_uss=$((tot_uss+uss)); done
echo "{\"runtime\":\"$rt\",\"bundle\":\"$bundle\",\"instances\":$n,\"totalRssMiB\":$((tot_rss/1024)),\"totalPssMiB\":$((tot_pss/1024)),\"totalUssMiB\":$((tot_uss/1024))}"
