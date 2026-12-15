#!/usr/bin/env bash
# Dumps the demo's accessibility tree from outside, through the system AX API, the way VoiceOver
# and Voice Control read it (the Rune job's dev/swift/axdump-external.swift): one dump per screen,
# into results/ax-external/ (or $1). Needs the terminal to be trusted for Accessibility already
# (it never prompts: check with dev/swift/ax-trusted.swift). The app runs as a background app.
set -euo pipefail
. "$(dirname "$0")/env.sh"
out="${1:-$SPIKE_DIR/results/ax-external}"
screens="${SCREENS:-basics tasks text controls visuals motion scroll}"
mkdir -p "$out" "$SPIKE_BUILD/run"
tool="$SPIKE_BUILD/bin/axdump-external"
if [ ! -x "$tool" ]; then
  swiftc -module-cache-path "$SPIKE_BUILD/swift-cache" -O -o "$tool" "$SPIKE_DIR/dev/swift/axdump-external.swift"
fi
cd "$SPIKE_BUILD/run"
for screen in $screens; do
  rm -f ext.db ext.db-wal ext.db-shm
  HOME="$SPIKE_BUILD/home" APP_DB="$SPIKE_BUILD/run/ext.db" DEMO_TAB="$screen" DEMO_SIZE=1000x760 AXI_BACKGROUND="${AXI_BACKGROUND:-0}" AXI_INACTIVE="${AXI_INACTIVE:-1}" \
  DYLD_INSERT_LIBRARIES="$SPIKE_BUILD/bin/libaxinject.dylib" \
    "$SPIKE_BUILD/out/nshdemo.app/Contents/MacOS/nshdemo" >/dev/null 2>&1 &
  pid=$!
  sleep "${WAIT:-3}"
  timeout 60 "$tool" "$pid" 40 > "$out/$screen.txt" 3> "$out/$screen.json" || echo "dump failed for $screen" >&2
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
done
ls "$out"
