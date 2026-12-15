#!/usr/bin/env bash
# Runs the packaged demo with our inserted libraries: the in-process accessibility self-test
# (dumps of every screen, actions, typing into the AppKit fields, view classes) and the
# notification logger. Writes results/selftest/ (or $1). The app runs as a background app
# (AXI_BACKGROUND=1: never active, no Dock icon), its window at 1000x760, and quits itself.
set -euo pipefail
. "$(dirname "$0")/env.sh"
out="${1:-$SPIKE_DIR/results/selftest}"
mkdir -p "$out" "$SPIKE_BUILD/run"
rm -f "$out"/ax-*.txt "$out"/ax-*.json "$out"/views-*.txt "$out/notifications.jsonl" "$out/selftest.json"
cd "$SPIKE_BUILD/run"
rm -f selftest.db selftest.db-wal selftest.db-shm
exe="$SPIKE_BUILD/out/nshdemo.app/Contents/MacOS/nshdemo"
# Not under /usr/bin/timeout or /usr/bin/env: protected system binaries drop DYLD_* variables.
HOME="$SPIKE_BUILD/home" APP_DB="$SPIKE_BUILD/run/selftest.db" DEMO_TAB="${DEMO_TAB:-basics}" DEMO_SIZE=1000x760 \
AXI_BACKGROUND="${AXI_BACKGROUND:-1}" AXI_INACTIVE="${AXI_INACTIVE:-0}" AXI_OUT="$out" AXI_MODE="${AXI_MODE:-selftest}" AXI_DELAY="${AXI_DELAY:-3}" \
AXNOTIFY_LOG="$out/notifications.jsonl" \
DYLD_INSERT_LIBRARIES="$SPIKE_BUILD/bin/libaxinject.dylib:$SPIKE_BUILD/bin/libaxnotify.dylib" \
  "$exe" 2> "$out/stderr.txt" &
app=$!
( sleep 120; kill "$app" 2>/dev/null ) &
watchdog=$!
wait "$app" || echo "exit $?" >> "$out/stderr.txt"
kill "$watchdog" 2>/dev/null || true
ls "$out"
