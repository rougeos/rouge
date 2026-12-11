#!/usr/bin/env bash
# Start the app in the background inside the headless compositor and wait for its first frame.
#   tools/run-app.sh dev            # Vite module runner + Fast Refresh (node)
#   tools/run-app.sh node|bun|deno  # release bundle dist/app.mjs
#   tools/run-app.sh qjs            # QuickJS-ng host with dist-qjs/app.mjs
# Log: /tmp/react-spike-app.log
set -euo pipefail
cd "$(dirname "$0")/.."
eval "$(dev/compositor.sh)"
pkill -f '[r]eact-spike-app-marker' 2>/dev/null || true
sleep 0.3
rm -f "$XDG_RUNTIME_DIR"/react-spike-*.sock
# A persistent virtual pointer, fed through a fifo by tools/drive.mjs (test input only).
if ! pgrep -x vpointer >/dev/null; then
  rm -f /tmp/vpointer.fifo && mkfifo /tmp/vpointer.fifo
  (sleep infinity > /tmp/vpointer.fifo &)
  (setsid "$CARGO_TARGET_DIR/release/vpointer" < /tmp/vpointer.fifo > /tmp/vpointer.log 2>&1 &)
  sleep 0.3
fi
db="${APP_DB:-/tmp/react-spike-app.db}"
[ "${KEEP_DB:-}" = 1 ] || rm -f "$db" "$db-wal" "$db-shm"
case "$1" in
  dev) cmd=(node tools/dev.mjs app/main.tsx) ;;
  node) cmd=(node dist/app.mjs) ;;
  bun) cmd=(bun dist/app.mjs) ;;
  deno) cmd=(deno run -A --quiet dist/app.mjs) ;;
  qjs) cmd=("$CARGO_TARGET_DIR/release/qjs-host" dist-qjs/app.mjs) ;;
  *) echo "unknown mode $1" >&2; exit 1 ;;
esac
rm -f /tmp/react-spike-app.log
START_AT=$(date +%s%3N) APP_DB="$db" REACT_SPIKE_MARKER=react-spike-app-marker \
  setsid "${cmd[@]}" react-spike-app-marker >/tmp/react-spike-app.log 2>&1 < /dev/null &
for _ in $(seq 600); do grep -q first-frame /tmp/react-spike-app.log && break; sleep 0.1; done
cat /tmp/react-spike-app.log
