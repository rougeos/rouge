#!/usr/bin/env bash
# Run inside the Linux machine. Offline build check, after Rune's crates/rune/README: vendor every
# crate (needs the network once), then type-check the minimal app with an empty CARGO_HOME inside
# a network namespace with no interfaces (`unshare -rn`), so any download attempt fails.
set -euo pipefail
app=$HOME/rune-spike/app
work=$HOME/rune-spike/offline
rm -rf "$work"; mkdir -p "$work/cargo-home"
cd "$app"
echo "--- vendoring"
timeout 900 cargo vendor --locked "$work/vendor" > "$work/vendor-config.toml" 2> "$work/vendor.log"
du -sh "$work/vendor" | cut -f1
ls "$work/vendor" | wc -l
cp "$work/vendor-config.toml" "$work/cargo-home/config.toml"
echo "--- offline check, empty CARGO_HOME, no network"
start=$(date +%s)
timeout 1500 unshare -rn env CARGO_HOME="$work/cargo-home" CARGO_TARGET_DIR="$work/target" CARGO_BUILD_JOBS=3 \
  RUSTUP_HOME="$HOME/.rustup" PATH="$HOME/.cargo/bin:$PATH" \
  cargo check --offline --locked -p rune-min 2>&1 | tail -3
echo "seconds: $(( $(date +%s) - start ))"
