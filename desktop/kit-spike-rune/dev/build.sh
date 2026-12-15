#!/usr/bin/env bash
# Run inside the Linux machine: sync sources and build. Usage: dev/build.sh [cargo args...]
# Defaults to a release build of every package. Three jobs, since the machine is shared.
set -euo pipefail
"$(dirname "$0")/sync.sh"
cd "${SPIKE_HOME:-$HOME/rune-spike/app}"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/rune-spike/target}
if [ $# -eq 0 ]; then set -- build --release; fi
timeout 1800 cargo "$@" 2>&1 | grep -v -E "^\s*Compiling" | grep -E -A14 "^error|^warning: unused|Finished" | grep -v "rune-spike/rune/" | head -150
