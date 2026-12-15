#!/usr/bin/env bash
# Copied from the Rune proof (spike/kit-rune, desktop/kit-spike-rune/dev); state moved to ~/rr-spike/sess.
# Real compositor-level input for the session started by dev/session.sh (after the Dioxus spike's
# dev/input.sh). Coordinates are logical pixels on the output.
#
#   dev/input.sh click X Y | move X Y | scroll DY | type TEXT | key NAME...
set -euo pipefail
P=${SESS_STATE:-$HOME/rr-spike/sess}/vinput
send() { echo "$*" >"$P"; sleep 0.05; }
case "$1" in
  move) send move "$2" "$3" ;;
  click) send move "$2" "$3"; sleep 0.1; send click; sleep 0.1 ;;
  scroll) send scroll "$2" ;;
  type) shift; wtype -d 15 "$*" ;;
  key)
    shift
    for k in "$@"; do
      if [[ $k == shift+* ]]; then wtype -M shift -k "${k#shift+}" -m shift
      elif [[ $k == ctrl+* ]]; then wtype -M ctrl -k "${k#ctrl+}" -m ctrl
      else wtype -k "$k"; fi
      sleep 0.03
    done ;;
  *) echo "unknown command $1" >&2; exit 2 ;;
esac
