#!/usr/bin/env bash
# Dumps the demo's accessibility tree from outside, through the system AX API, the way VoiceOver
# and Voice Control read it: one dump per screen, into results/ax-external/. Needs the terminal
# to be trusted for Accessibility already (it never prompts). The demo window opens inactive.
set -euo pipefail
source "$(dirname "$0")/env.sh"
out="${1:-$SPIKE_DIR/results/ax-external}"
mkdir -p "$out" "$SPIKE_BUILD/bin" "$SPIKE_BUILD/run"
tool="$SPIKE_BUILD/bin/axdump-external"
if [ ! -x "$tool" ]; then
  CLANG_MODULE_CACHE_PATH="$SPIKE_BUILD/swift-cache" swiftc -module-cache-path "$SPIKE_BUILD/swift-cache" -O \
    -o "$tool" "$SPIKE_DIR/dev/swift/axdump-external.swift"
fi
cd "$SPIKE_BUILD/run"
for screen in basics tasks tasks-native big text controls visual scroll; do
  tab="${screen%-native}"
  extra=()
  [ "$screen" = tasks-native ] && extra=(DEMO_NATIVE_TASKS=1)
  rm -f ext.db ext.db-wal ext.db-shm
  env RUNE_OPEN_INACTIVE=1 DEMO_DB=ext.db DEMO_TAB="$tab" DEMO_SELECT_FIRST=1 "${extra[@]}" \
    timeout 60 "$CARGO_TARGET_DIR/release/rune-demo" >/dev/null 2>&1 &
  pid=$!
  sleep 3
  timeout 60 "$tool" "$pid" 40 > "$out/$screen.txt" 3> "$out/$screen.json" || echo "dump failed for $screen" >&2
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
done
ls "$out"
