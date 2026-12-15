#!/usr/bin/env bash
# Run inside the Linux machine: sync, then build the Rune host addon (release, Rune's own profile)
# and copy it to ~/rr-spike/rune_react_host.node. Shares the earlier proof's target folder so Rune
# itself is not rebuilt.  Usage: dev/build-host.sh [check]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
"$here/dev/sync.sh"
cd "${RR_HOME:-$HOME/rr-spike}/host"
[ -f Cargo.lock ] || cp "$HOME/rune-spike/app/Cargo.lock" Cargo.lock
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/rune-spike/target}
if [ "${1:-}" = check ]; then
  timeout 1800 cargo check --release 2>&1 | grep -v -E "^\s*(Compiling|Checking)" | grep -E -A12 "^(error|warning)|Finished" | head -150
else
  timeout 1800 cargo build --release 2>&1 | grep -v -E "^\s*Compiling" | grep -E -A12 "^error|Finished" | head -150
  cp "$CARGO_TARGET_DIR/release/librune_react_host.so" "${RR_HOME:-$HOME/rr-spike}/rune_react_host.node"
  ls -la "${RR_HOME:-$HOME/rr-spike}/rune_react_host.node"
fi
