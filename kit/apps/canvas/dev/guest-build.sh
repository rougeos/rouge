#!/usr/bin/env bash
# Runs inside the GPU VM (piped in by `open`): builds what is stale in the guest's copy of kit/.
#   guest-build.sh <kit dir>
# - the JavaScript workspace: `npm ci` when package-lock.json changed since the last install;
# - the native module: cargo decides what is stale (a no-op build takes about a second);
# - the fonts: fetched once, if missing.
set -euo pipefail
kit=$1
cd "$kit"
export PATH=$HOME/.cargo/bin:$PATH

stamp=node_modules/.lock-hash
want=$(sha256sum package-lock.json | cut -c1-64)
if [[ ! -f $stamp || $(cat "$stamp") != "$want" ]]; then
  echo "[guest] npm ci" >&2
  npm ci --no-audit --no-fund --loglevel=error
  echo "$want" > "$stamp"
fi

if [[ ! -f fonts/files/.complete ]]; then
  echo "[guest] fetching fonts" >&2
  fonts/fetch.sh || echo "[guest] fonts not fetched; the canvas uses the platform's fonts" >&2
fi

t0=$(date +%s)
echo "[guest] building the native module (cargo skips it when nothing changed)" >&2
CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6} crates/node-host/build-addon.sh >/dev/null
echo "[guest] native module ready in $(( $(date +%s) - t0 )) s" >&2
