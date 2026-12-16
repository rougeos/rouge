#!/usr/bin/env bash
# Run inside the Linux machine: copy host/ into $OH_HOME (default ~/own-host) and build the addon.
#   dev/build.sh [check|debug]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
dst=${OH_HOME:-$HOME/own-host}
mkdir -p "$dst"
rsync -a --exclude target --exclude Cargo.lock "$here/host/" "$dst/host/"
rsync -a "$here/dev/" "$dst/dev/"
cd "$dst/host"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
export CARGO_TARGET_DIR=$dst/target
case "${1:-release}" in
  check) timeout 1800 cargo check --release 2>&1 | grep -v -E "^\s*(Compiling|Checking|Downloaded|Downloading)" | grep -E -A14 "^(error|warning: unused)|Finished|^error" | head -${LINES_MAX:-200} ;;
  *) timeout 2400 cargo build --release 2>&1 | grep -v -E "^\s*(Compiling|Downloaded|Downloading)" | grep -E -A14 "^error|Finished" | head -${LINES_MAX:-200}
     cp "$CARGO_TARGET_DIR/release/libownhost.so" "$dst/ownhost.node"
     ls -la "$dst/ownhost.node" ;;
esac
