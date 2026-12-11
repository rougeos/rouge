#!/usr/bin/env bash
# Persistent virtual input devices for the headless session, so the seat keeps its keyboard
# and pointer between test commands.
#   dev/input.sh start     then: dev/input.sh move X Y | click | scroll DY ; wtype "text"
set -euo pipefail
FIFO="$XDG_RUNTIME_DIR/vptr.fifo"
BIN=${KIT_BIN:-./target/release}
case "$1" in
  start)
    [ -p "$FIFO" ] || mkfifo "$FIFO"
    pgrep -f "kit-vptr $FIFO" >/dev/null || (setsid "$BIN/kit-vptr" "$FIFO" >/dev/null 2>&1 < /dev/null &)
    pgrep -x wtype >/dev/null || (setsid wtype -s 86400000 >/dev/null 2>&1 < /dev/null &)
    sleep 0.3 ;;
  *) echo "$*" > "$FIFO"; sleep 0.15 ;;
esac
