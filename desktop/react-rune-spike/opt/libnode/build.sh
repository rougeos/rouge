#!/usr/bin/env bash
# Run inside the Linux machine from ~/rr-opt (through opt/dev/m.sh): the unpatched addon with the
# C entry point (addons/main.node) and the libnode launcher (bin/rr-node). Needs nodejs24-devel.
set -euo pipefail
root=$(pwd)
mkdir -p addons bin
cd host
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/rune-spike/target}
timeout 1800 cargo build --release 2>&1 | grep -v -E "^\s*Compiling" | grep -E -A12 "^error|Finished" | head -60
cp "$CARGO_TARGET_DIR/release/librune_react_host.so" "$root/addons/main.node.new" && mv "$root/addons/main.node.new" "$root/addons/main.node"
cd "$root"
timeout 600 g++ -O2 -std=c++20 -I/usr/include/node opt/libnode/launcher.cc -o bin/rr-node -lnode -luv -ldl -lpthread
strip bin/rr-node
ls -la addons/main.node bin/rr-node
