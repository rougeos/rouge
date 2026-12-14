#!/usr/bin/env bash
# Build the spike inside the Linux machine: desktop/kit-spike-day/build.sh [release|debug] [cargo args...]
# Build outputs go to $DAY_SPIKE_TARGET (default: ~/day-spike/target in the machine).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
profile=${1:-release}; shift || true
export CARGO_TARGET_DIR=${DAY_SPIKE_TARGET:-$HOME/day-spike/target}
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
export DAY_NO_UPDATE_CHECK=1
cd "$here/app"
flag=--release; [ "$profile" = debug ] && flag=
exec cargo +1.100.1 build $flag --bins "$@"
