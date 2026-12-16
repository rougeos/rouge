#!/usr/bin/env bash
# Builds the Node-API module (release, the renderer's own profile) and copies it to
# target/addon/kit_node_host.node, where the React package looks for it (or set KIT_ADDON).
#   crates/node-host/build-addon.sh [check]
# Builds against the pinned renderer, or against the patched checkout when
# patches/rune/apply.sh has made one (see patches/rune/README.md).
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cd "$kit"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
target=${CARGO_TARGET_DIR:-$kit/target}
if [ "${1:-}" = check ]; then
  cargo check --release -p kit-node-host
  exit
fi
cargo build --release -p kit-node-host
mkdir -p "$target/addon"
case "$(uname -s)" in
  Darwin) lib=libkit_node_host.dylib ;;
  *) lib=libkit_node_host.so ;;
esac
cp "$target/release/$lib" "$target/addon/kit_node_host.node"
ls -la "$target/addon/kit_node_host.node"
