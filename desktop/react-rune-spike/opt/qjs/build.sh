#!/usr/bin/env bash
# Run inside the Linux machine from ~/rr-opt (through opt/dev/m.sh): the QuickJS-ng host binary
# (bin/qjs-rune) and the app bundle for it (dist-opt/app-qjs.mjs). Shares Rune's build cache.
set -euo pipefail
root=$(pwd)
mkdir -p bin
cd opt/qjs
[ -f Cargo.lock ] || cp "$root/host/Cargo.lock" Cargo.lock
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/rune-spike/target}
timeout 2400 cargo build --release 2>&1 | grep -v -E "^\s*(Compiling|Downloaded|Downloading)" | grep -E -B2 -A14 "^(error|warning: unused)|Finished" | head -120
cp "$CARGO_TARGET_DIR/release/qjs-rune" "$root/bin/qjs-rune.new" && mv "$root/bin/qjs-rune.new" "$root/bin/qjs-rune"
cd "$root"
timeout 120 node opt/dev/build-opt.mjs --target qjs --out dist-opt/app-qjs.mjs
ls -la bin/qjs-rune dist-opt/app-qjs.mjs
