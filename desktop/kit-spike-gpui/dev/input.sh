#!/usr/bin/env bash
# Persistent virtual pointer and keyboard for the headless session (see src/bin/vinput.rs).
#   dev/input.sh start            start vinput reading commands from a FIFO
#   dev/input.sh <command...>     send one command, e.g. `dev/input.sh move 640 400`, `dev/input.sh click`
#   dev/input.sh stop
set -euo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
STATE="$XDG_RUNTIME_DIR/gpui-spike"
FIFO="$STATE/vinput.fifo"
case "${1:-}" in
start)
  "$0" stop 2>/dev/null || true
  rm -f "$FIFO"; mkfifo "$FIFO"
  # Hold the FIFO open so vinput does not see EOF between commands.
  (sleep infinity >"$FIFO" & echo $! >"$STATE/vinput-holder.pid")
  ("$CARGO_TARGET_DIR/debug/vinput" <"$FIFO" >"$STATE/vinput.log" 2>&1 & echo $! >"$STATE/vinput.pid")
  sleep 0.5
  cat "$STATE/vinput.log"
  ;;
stop)
  for p in vinput vinput-holder; do [ -f "$STATE/$p.pid" ] && kill "$(cat "$STATE/$p.pid")" 2>/dev/null || true; rm -f "$STATE/$p.pid"; done
  ;;
*)
  echo "$*" >"$FIFO"
  sleep 0.05
  ;;
esac
