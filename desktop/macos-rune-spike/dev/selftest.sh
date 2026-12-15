#!/usr/bin/env bash
# Runs the demo's in-process self-test: accessibility dumps of every screen, the hosted-field and
# control tests, accessibility actions and the geometry probes. Writes results/selftest/ (or $1).
# The window opens inactive (RUNE_OPEN_INACTIVE=1), so it does not take focus, and quits itself.
# Accessibility notifications are logged by dev/axnotify (DYLD_INSERT_LIBRARIES, our process only).
set -euo pipefail
source "$(dirname "$0")/env.sh"
out="${1:-$SPIKE_DIR/results/selftest}"
mkdir -p "$out" "$SPIKE_BUILD/run" "$SPIKE_BUILD/bin"
dylib="$SPIKE_BUILD/bin/libaxnotify.dylib"
if [ ! -f "$dylib" ]; then
  CLANG_MODULE_CACHE_PATH="$SPIKE_BUILD/swift-cache" clang -dynamiclib -fobjc-arc -Wno-deprecated-declarations \
    -framework AppKit -o "$dylib" "$SPIKE_DIR/dev/axnotify/axnotify.m"
fi
cd "$SPIKE_BUILD/run"
rm -f selftest.db selftest.db-wal selftest.db-shm "$out/notifications.jsonl" selftest.sock
# A covered window draws no frames on macOS; dev/pump.py asks Rune for offscreen frames meanwhile.
[ "${SELFTEST_PUMP:-1}" = 1 ] && timeout 200 python3 "$SPIKE_DIR/dev/pump.py" "$SPIKE_BUILD/run/selftest.sock" "$SPIKE_BUILD/run" &
pump=$!; [ "${SELFTEST_PUMP:-1}" = 1 ] || pump=
# Not under /usr/bin/timeout: a protected system binary drops DYLD_* variables; a watchdog instead.
AXNOTIFY_LOG="$out/notifications.jsonl" DYLD_INSERT_LIBRARIES="$dylib" \
RUNE_OPEN_INACTIVE=1 DEMO_DB=selftest.db DEMO_SIZE="${DEMO_SIZE:-1000x760}" DEMO_SELFTEST="$out" \
  "$CARGO_TARGET_DIR/release/rune-demo" --inspect-socket "$SPIKE_BUILD/run/selftest.sock" 2> "$out/stderr.txt" &
demo=$!
( sleep 180; kill "$demo" 2>/dev/null ) &
watchdog=$!
wait "$demo" || echo "exit $?" >> "$out/stderr.txt"
kill "$watchdog" 2>/dev/null || true
rm -f selftest.sock
kill "$pump" 2>/dev/null || true
"$CARGO_TARGET_DIR/release/axref" "$out" 2>> "$out/stderr.txt" || true
ls "$out"
