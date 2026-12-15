#!/usr/bin/env bash
# Prepares the React-on-Rune demo (desktop/react-rune-spike on branch spike/react-rune) for macOS,
# entirely under build/macos-rune/: exports the folder at $REACT_REV, points its host crate at our
# Rune checkout, builds the Node-API addon with the pinned toolchain, installs the npm packages
# with the cache kept in build/, and builds the production bundle. Each step is skipped when its
# output exists; pass `force` to redo the addon and the bundle.
#
# Nothing in the React folder needed changing for macOS (see react/README.md); patches/ is
# applied if it holds any *.patch files.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../dev/env.sh"
ensure_rune
force=${1:-}
export npm_config_update_notifier=false npm_config_fund=false npm_config_audit=false DO_NOT_TRACK=1

if [ ! -f "$REACT_DIR/package.json" ]; then
  echo "react: exporting desktop/react-rune-spike at $REACT_REV"
  git -C "$SPIKE_REPO" cat-file -e "$REACT_REV^{commit}" 2>/dev/null || git -C "$SPIKE_REPO" fetch -q origin spike/react-rune
  mkdir -p "$SPIKE_BUILD/react-src" "$SPIKE_BUILD/dl"
  git -C "$SPIKE_REPO" archive -o "$SPIKE_BUILD/dl/react.tar" "$REACT_REV" desktop/react-rune-spike
  tar -xf "$SPIKE_BUILD/dl/react.tar" -C "$SPIKE_BUILD/react-src"
  for p in "$here"/patches/*.patch; do [ -e "$p" ] && patch -d "$REACT_DIR" -p1 < "$p"; done
fi

# host/Cargo.toml reaches Rune at ../../rune-spike/rune (the Linux machine's layout).
mkdir -p "$SPIKE_BUILD/react-src/desktop/rune-spike"
ln -sfn "$SPIKE_BUILD/rune" "$SPIKE_BUILD/react-src/desktop/rune-spike/rune"
# Same lock file as our app (Rune's own), so the crates match the ones already built.
[ -f "$REACT_DIR/host/Cargo.lock" ] || cp "$SPIKE_DIR/app/Cargo.lock" "$REACT_DIR/host/Cargo.lock"

addon="$REACT_DIR/rune_react_host.node"
if [ ! -f "$addon" ] || [ "$force" = force ]; then
  rustup toolchain list | grep -q '^1.99.1' || rustup toolchain install 1.99.1 --profile minimal
  echo "react: building the addon (first time: several minutes)"
  (cd "$REACT_DIR/host" && timeout 3000 nice -n 10 cargo build --release 2>&1 | grep -E "^error|Finished" -A8)
  # macOS names a cdylib lib*.dylib; Node loads it under any name, so it is copied as the Linux build was.
  cp "$CARGO_TARGET_DIR/release/librune_react_host.dylib" "$addon"
fi

if [ ! -d "$REACT_DIR/node_modules/react" ]; then
  echo "react: npm install (cache in build/macos-rune/npm-cache)"
  (cd "$REACT_DIR" && timeout 600 npm install --no-fund --no-audit 2>&1 | tail -2)
fi

if [ ! -f "$REACT_DIR/dist/app.mjs" ] || [ "$force" = force ]; then
  (cd "$REACT_DIR" && timeout 120 node dev/build.mjs 2>&1 | tail -1)
fi
