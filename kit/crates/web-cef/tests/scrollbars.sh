#!/bin/sh
# A trial (T2881): builds the engine and takes pictures of pages' scroll bars with each set of switches.
set -eu
dest=$(sh crates/web-cef/fetch.sh "$PWD/../build/cef" | sed -n 's/^CEF_PATH=//p')
export CEF_PATH="$dest"
cargo build --release --locked -p kit-web-cef --bin kit-web-engine
cp "${CARGO_TARGET_DIR:-target}/release/kit-web-engine" "$CEF_PATH/Release/"
export KIT_WEB_ENGINE="$CEF_PATH/Release/kit-web-engine"
base="--ozone-platform=headless --no-sandbox --disable-gpu"
n=0
for extra in "plain:" "overlay:--enable-features=OverlayScrollbar" "fluent:--enable-features=FluentScrollbar,FluentOverlayScrollbar" "fluentplain:--enable-features=FluentScrollbar" "hidden:--hide-scrollbars"; do
  name=${extra%%:*}
  echo "== $name"
  KIT_WEB_FLAGS="$base ${extra#*:}" SCROLLBARS_OUT="$KIT_JOB_FILES/$name" \
    timeout 240 cargo test --release --locked -p kit-web-cef --test scrollbars -- --nocapture 2>&1 | grep -v "^ *Compiling" | tail -60 || echo "FAIL $name"
done
