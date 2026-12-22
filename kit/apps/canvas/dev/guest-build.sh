#!/usr/bin/env bash
# Runs inside the GPU VM (piped in by `open`): builds what is stale in the guest's copy of kit/.
#   guest-build.sh <kit dir> [renderer inputs stamp]
# - the JavaScript workspace (the folder above kit/): `npm ci` when its package-lock.json changed
#   since the last install;
# - the native module: cargo decides what is stale (a no-op build takes about a second). The
#   stamp, when given, is the hash of what decides whether the renderer is rebuilt (lib.sh,
#   guest_build); it is written next to the build once the build has passed, so the next `open`
#   knows it needs no shared build slot. The build's time and the guest's peak memory use are
#   printed;
# - the fonts: fetched once, if missing.
set -euo pipefail
kit=$1 stamp_want=${2:-}
cd "$kit"
export PATH=$HOME/.cargo/bin:$PATH

# The workspace is the folder above kit/ (T244): its lock, and its node_modules. One left in kit/
# from before would be found first.
rm -rf node_modules
stamp=../node_modules/.lock-hash
want=$(sha256sum ../package-lock.json | cut -c1-64)
if [[ ! -f $stamp || $(cat "$stamp") != "$want" ]]; then
  echo "[guest] npm ci" >&2
  (cd .. && npm ci --no-audit --no-fund --loglevel=error)
  echo "$want" > "$stamp"
fi

t0=$(date +%s)
echo "[guest] building the native module (cargo skips it when nothing changed)" >&2
# The lowest memory available while it builds, sampled every 2 s (MemAvailable, and the swap,
# which is compressed memory in the guest).
( low=999999999; lowswap=999999999
  while sleep 2; do
    a=$(awk '/^MemAvailable/ {print $2}' /proc/meminfo); s=$(awk '/^SwapFree/ {print $2}' /proc/meminfo)
    (( a < low )) && low=$a; (( s < lowswap )) && lowswap=$s
    echo "$low $lowswap" > /tmp/kit-build-mem
  done ) &
mon=$!
rc=0
CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6} nice crates/node-host/build-addon.sh >/dev/null || rc=$?
kill $mon 2>/dev/null || true
if [[ -f /tmp/kit-build-mem ]]; then
  read -r low lowswap < /tmp/kit-build-mem
  total=$(awk '/^MemTotal/ {print $2}' /proc/meminfo); swap=$(awk '/^SwapTotal/ {print $2}' /proc/meminfo)
  echo "[guest] memory while building: at most $(( (total - low) / 1024 )) of $(( total / 1024 )) MiB in use, $(( (swap - lowswap) / 1024 )) of $(( swap / 1024 )) MiB of swap" >&2
  rm -f /tmp/kit-build-mem
fi
(( rc == 0 )) || { echo "[guest] the native module failed to build ($rc)" >&2; exit "$rc"; }
[[ -n $stamp_want ]] && echo "$stamp_want" > target/.renderer-inputs
echo "[guest] native module ready in $(( $(date +%s) - t0 )) s" >&2
