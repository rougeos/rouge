#!/usr/bin/env bash
# In-process accessibility dump of the React demo, one per tab, on Node (or $1): loads
# dev/axnotify/axdumpinject.m into the node process with DYLD_INSERT_LIBRARIES (node and bun
# are ad hoc signed without the hardened runtime, so the loader allows it), which walks the
# window through NSAccessibility on the main thread. Output: results/react/ax-<tab>.txt.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../dev/env.sh"
rt=${1:-node}
lib="$SPIKE_BUILD/bin/libaxdumpinject.dylib"
if [ ! -f "$lib" ]; then
  mkdir -p "$SPIKE_BUILD/bin"
  CLANG_MODULE_CACHE_PATH="$SPIKE_BUILD/swift-cache" clang -dynamiclib -fobjc-arc -Wno-deprecated-declarations \
    -framework AppKit -o "$lib" "$SPIKE_DIR/dev/axnotify/axdumpinject.m"
fi
out="$SPIKE_DIR/results/react"
mkdir -p "$out" "$SPIKE_BUILD/run/react"
cd "$SPIKE_BUILD/run/react"
for tab in basics tasks big text motion bench; do
  rm -f "a11y.db" "a11y.db-wal" "a11y.db-shm" "$out/ax-$tab.txt"
  # Not through /usr/bin/env or /usr/bin/timeout: protected system binaries drop DYLD_* variables.
  RUNE_OPEN_INACTIVE=1 DEMO_DB=a11y.db DEMO_TAB="$tab" DO_NOT_TRACK=1 AXDUMP_MANUAL=1 \
      AXDUMP_OUT="$out/ax-$tab.txt" AXDUMP_DELAY=3 DYLD_INSERT_LIBRARIES="$lib" \
      "$rt" "$REACT_DIR/dev/launch.mjs" --bundle "$REACT_DIR/dist/app.mjs" >/dev/null 2>&1 &
  pid=$!
  sleep 5
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  [ -f "$out/ax-$tab.txt" ] && echo "$tab: $(grep -c . "$out/ax-$tab.txt") lines" || echo "$tab: no dump"
done
