#!/usr/bin/env bash
# Compositor-level input for the session started by tests/lib/session.sh. Coordinates are
# logical pixels on the output.
#
#   tests/lib/input.sh click X Y | move X Y | scroll DY | type TEXT | key NAME...
set -euo pipefail
P=${SESS_STATE:-$HOME/kit/sess}/vinput
send() { echo "$*" >"$P"; sleep 0.05; }
case "$1" in
  move) send move "$2" "$3" ;;
  click) send move "$2" "$3"; sleep 0.1; send click; sleep 0.1 ;;
  scroll) send scroll "$2" ;;
  type) shift; wtype -d 15 "$*" ;;
  key)
    shift
    # A key with any modifiers before it, joined by "+": "ctrl+a", "shift+ctrl+Home".
    for k in "$@"; do
      mods=()
      while [[ $k == *+?* ]]; do mods+=("${k%%+*}"); k=${k#*+}; done
      args=()
      for m in "${mods[@]}"; do args+=(-M "$m"); done
      args+=(-k "$k")
      for m in "${mods[@]}"; do args+=(-m "$m"); done
      wtype "${args[@]}"
      sleep 0.03
    done ;;
  *) echo "unknown command $1" >&2; exit 2 ;;
esac
