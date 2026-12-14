#!/usr/bin/env bash
# Stops the spike's NSH processes in the machine (dev servers, hosts, packaged apps, input helper).
# Patterns are anchored on the executable so that a compiler whose arguments name these paths is
# left alone.
#   tools/stop.sh [all]   "all" also stops the sway session
pkill -f '^nsh (run|dev|test)' 2>/dev/null
pkill -f '^[^ ]*runtime/(linux|gpui)/nsh-(linux|gpui)-host' 2>/dev/null
pkill -f '^[^ ]*/\.nsh/out/[^/ ]+/[^/ ]+( |$)' 2>/dev/null
pkill -f '^[^ ]*/nsh/pkg/[^/ ]+/[^/ ]+( |$)' 2>/dev/null
pkill -f '^[^ ]*/nsh/apps/[^ ]*/target/[^ ]*/nsh-[^ /]*( |$)' 2>/dev/null
sleep 0.5
if [ "${1:-}" = all ]; then
  pkill -f '^python3 [^ ]*tools/vptr.py' 2>/dev/null
  "$(dirname "$0")/../../bench/session.sh" stop 2>/dev/null
fi
exit 0
