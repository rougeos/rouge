#!/usr/bin/env bash
# Builds the Node-API module (release, the renderer's own profile) and copies it to
# target/addon/kit_node_host.node, where the React package looks for it (or set KIT_ADDON).
#   crates/node-host/build-addon.sh [check]
# KIT_ADDON_FEATURES names cargo features to add (the behaviour checks' build: test-hooks).
# Builds against the renderer pinned in kit/Cargo.toml (our fork; see patches/rune/README.md).
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cd "$kit"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
target=${CARGO_TARGET_DIR:-$kit/target}
# One build and copy at a time per target folder: checkouts that share a target folder (the git
# worktrees on the Mac) share release/, and another checkout's build could replace the library
# between this build and its copy.
if [ -z "${KIT_ADDON_LOCKED:-}" ] && [ "${1:-}" != check ]; then
  mkdir -p "$target"
  export KIT_ADDON_LOCKED=1
  if command -v flock >/dev/null; then exec flock "$target/.addon.lock" "$kit/crates/node-host/build-addon.sh" "$@"; fi
  if command -v lockf >/dev/null; then exec lockf -k "$target/.addon.lock" "$kit/crates/node-host/build-addon.sh" "$@"; fi
fi
if [ "${1:-}" = check ]; then
  cargo check --release -p kit-node-host ${KIT_ADDON_FEATURES:+--features "$KIT_ADDON_FEATURES"}
  exit
fi
# Trial only (T991), never to land: on macOS the pinned renderer's source is patched where cargo
# keeps it, and the crate the patch changes is compiled again, with what rests on it.
if [ "$(uname -s)" = Darwin ]; then
  patch=$kit/patches/rune/proposed/control-tab-reaches-the-view-macos.patch
  rev=$(grep -m1 -oE 'rougeos/rune", rev = "[0-9a-f]+' Cargo.toml | grep -oE '[0-9a-f]{40}')
  cargo fetch --locked --target aarch64-apple-darwin
  src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/git/checkouts/rune-*/"${rev:0:7}"*)
  git -C "$src" checkout -q -- .
  git -C "$src" apply "$patch"
  [ ! -d "$target/release" ] || cargo clean --release -p rune-window
fi
cargo build --release -p kit-node-host ${KIT_ADDON_FEATURES:+--features "$KIT_ADDON_FEATURES"}
[ -z "${src:-}" ] || echo "trial: the renderer at ${rev:0:8} with $(basename "$patch"): $(git -C "$src" diff --stat | tail -1)"
out=${KIT_ADDON:-$target/addon/kit_node_host.node}
mkdir -p "$(dirname "$out")"
case "$(uname -s)" in
  Darwin) lib=libkit_node_host.dylib ;;
  *) lib=libkit_node_host.so ;;
esac
# Copied aside and moved into place, never written over: a running app that has the old file
# loaded keeps it (writing over a loaded library kills the process on macOS).
cp "$target/release/$lib" "$out.new.$$"
mv -f "$out.new.$$" "$out"
ls -la "$out"
