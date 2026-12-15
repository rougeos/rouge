#!/usr/bin/env bash
# Builds the demo as a packaged macOS app (ad hoc signed .app) with the NSH 0.9.0 CLI: the runner,
# NSH's macOS backend included, is compiled from crates.io sources together with our kit-sqlite
# nshm. Output: build/macos-nsh/out/nshdemo.app. Also builds our inserted accessibility library.
#   dev/build.sh            the demo
#   dev/build.sh minimal    the minimal app (app-minimal/), on the prebuilt runtime
set -euo pipefail
. "$(dirname "$0")/env.sh"
what="${1:-demo}"
case "$what" in
  demo) src="$SPIKE_DIR/app"; out="$SPIKE_BUILD/out" ;;
  minimal) src="$SPIKE_DIR/app-minimal"; out="$SPIKE_BUILD/out-minimal" ;;
  *) echo "usage: $0 [demo|minimal]" >&2; exit 2 ;;
esac
mkdir -p "$out"
start=$(date +%s)
# The toolchain is used without rustup's proxies; rustup would point the dynamic loader at the
# toolchain's lib folder, which rust-objcopy (used to strip the runner) needs for libLLVM.
# Not under /usr/bin/nice: a protected system binary drops DYLD_* variables; reniced instead.
export DYLD_FALLBACK_LIBRARY_PATH="$RUST_TOOLCHAIN_DIR/lib"
(cd "$src" && exec nsh package --target macos -v -o "$out" .) &
pkg=$!
renice -n 10 -p "$pkg" >/dev/null || true
wait "$pkg"
echo "built $what in $(( $(date +%s) - start )) s"
ls -la "$out"
# Our inserted libraries (in-process only): the accessibility walker and the notification logger.
nice -n 10 cargo build --release --manifest-path "$SPIKE_DIR/dev/axinject/Cargo.toml"
cp "$CARGO_TARGET_DIR/release/libaxinject.dylib" "$SPIKE_BUILD/bin/"
clang -dynamiclib -fobjc-arc -Wno-deprecated-declarations -framework AppKit \
  -o "$SPIKE_BUILD/bin/libaxnotify.dylib" "$SPIKE_DIR/dev/axnotify/axnotify.m"
# The accessibility server's view from inside the app (AXUIElementCreateApplication of itself).
clang -dynamiclib -fobjc-arc -Wno-deprecated-declarations -framework AppKit -framework ApplicationServices \
  -o "$SPIKE_BUILD/bin/libaxserver.dylib" "$SPIKE_DIR/dev/axnotify/axserver.m"
# The Rune job's external walker and trust check, and our two controls (a plain AppKit window,
# and the attribute-API probe).
for t in axdump-external ax-trusted plainwindow legacyprobe; do
  swiftc -module-cache-path "$SPIKE_BUILD/swift-cache" -O -o "$SPIKE_BUILD/bin/$t" "$SPIKE_DIR/dev/swift/$t.swift"
done
ls -la "$SPIKE_BUILD/bin"
