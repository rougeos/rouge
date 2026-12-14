#!/usr/bin/env bash
# Start or stop the persistent virtual pointer (tools/vpointer) in the session. It reads
# commands from /tmp/rgtk-vp.fifo; a sleeping writer keeps the fifo open between commands.
#   tools/vp.sh start | stop
here=$(cd "$(dirname "$0")" && pwd)
f=/tmp/rgtk-vp.fifo
bin=${VPOINTER:-$HOME/rgtk/target/release/vpointer}
case "${1:-}" in
start)
  "$0" stop
  mkfifo "$f"
  # shellcheck disable=SC1090
  source "${BENCH_STATE:-/tmp/rgtk-sess}.env"
  setsid timeout 7200 "$bin" <"$f" >/tmp/rgtk-vp.log 2>&1 &
  setsid timeout 7200 sleep 7200 >"$f" &
  sleep 0.5; cat /tmp/rgtk-vp.log ;;
stop)
  pkill -f "rgtk/target/release/vpointer" 2>/dev/null
  pkill -f "^sleep 7200" 2>/dev/null
  pkill -f "timeout 7200 sleep" 2>/dev/null
  rm -f "$f"; true ;;
esac
