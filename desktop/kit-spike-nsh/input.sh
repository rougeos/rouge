#!/usr/bin/env bash
# Real input in the spike's headless sway session: one persistent virtual pointer and virtual
# keyboard (tools/vptr.py). Run inside the machine, after `source env.sh`.
#   input.sh start | click X Y | move X Y | scroll DY | type TEXT | key NAME
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
fifo=$BENCH_STATE/vptr.fifo
case "$1" in
start)
  if [ ! -d ~/nsh/vptr/proto ]; then
    python3 -m pywayland.scanner -i /usr/share/wayland/wayland.xml "$here/tools/wlr-virtual-pointer-unstable-v1.xml" \
      "$here/tools/virtual-keyboard-unstable-v1.xml" -o ~/nsh/vptr/proto >/dev/null 2>&1
    touch ~/nsh/vptr/proto/__init__.py
  fi
  [ -f ~/nsh/us.xkb ] || xkbcli compile-keymap --layout us >~/nsh/us.xkb
  pkill -f "vptr.py $fifo" 2>/dev/null || true
  rm -f "$fifo"
  nohup timeout 7200 python3 "$here/tools/vptr.py" "$fifo" ~/nsh/us.xkb >"$BENCH_STATE/vptr.log" 2>&1 &
  for _ in $(seq 50); do grep -q ready "$BENCH_STATE/vptr.log" 2>/dev/null && break; sleep 0.1; done
  cat "$BENCH_STATE/vptr.log" ;;
click) printf 'move %s %s\nclick\n' "$2" "$3" >"$fifo"; sleep 0.15 ;;
move) printf 'move %s %s\n' "$2" "$3" >"$fifo" ;;
scroll) printf 'scroll %s\n' "$2" >"$fifo" ;;
type) printf 'type %s\n' "$2" >"$fifo"; sleep 0.3 ;;
key) printf 'key %s\n' "$2" >"$fifo"; sleep 0.15 ;;
esac
