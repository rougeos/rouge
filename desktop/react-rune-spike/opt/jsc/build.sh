#!/usr/bin/env bash
# Run inside the Linux machine from ~/rr-opt (through opt/dev/m.sh): the JavaScriptCore host
# (bin/jsc-rune) and its bundle (dist-opt/app-jsc.js, an IIFE). Needs javascriptcoregtk6.0-devel.
set -euo pipefail
root=$(pwd)
mkdir -p bin
cd opt/jsc
[ -f Cargo.lock ] || cp "$root/opt/qjs/Cargo.lock" Cargo.lock
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/rune-spike/target}
timeout 2400 cargo build --release 2>&1 | grep -v -E "^\s*(Compiling|Downloaded|Downloading)" | grep -E -B2 -A14 "^error|Finished" | head -120
cp "$CARGO_TARGET_DIR/release/jsc-rune" "$root/bin/jsc-rune.new" && mv "$root/bin/jsc-rune.new" "$root/bin/jsc-rune"
cd "$root"
timeout 120 node opt/dev/build-opt.mjs --target qjs --format iife --out dist-opt/app-jsc.js
ls -la bin/jsc-rune dist-opt/app-jsc.js
