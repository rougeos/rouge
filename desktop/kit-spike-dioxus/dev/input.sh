#!/usr/bin/env bash
# Real (compositor-level) input for the headless session. The pointer goes
# through the persistent virtual pointer started by dev/session.sh
# (crates/vinput); the keyboard through wtype (virtual-keyboard protocol).
# Coordinates are logical pixels on the output.
#
#   dev/input.sh click X Y        move to (X, Y) and left-click
#   dev/input.sh move X Y
#   dev/input.sh drag X1 Y1 X2 Y2 press at 1, move to 2, release
#   dev/input.sh scroll DY        wheel scroll in pixels (positive = down)
#   dev/input.sh type TEXT        type text
#   dev/input.sh key NAME...      press keys, e.g. Left, shift+Left, ctrl+a, Return
set -euo pipefail
. /tmp/dx-session/env
P=/tmp/dx-session/vinput
send() { echo "$*" > "$P"; sleep 0.05; }
case "$1" in
  move) send move "$2" "$3" ;;
  click) send move "$2" "$3"; send click ;;
  click-id)
    # Real pointer click at the centre of an element, located via the agent tree
    # (window-relative; the test window is fullscreen at 0,0).
    here=$(cd "$(dirname "$0")/.." && pwd)
    read -r x y < <("$here/tools/dxa" get "$2" | jq -r '.bounds | "\((.[0] + .[2]/2) | floor) \((.[1] + .[3]/2) | floor)"')
    send move "$x" "$y"; send click ;;
  drag) send move "$2" "$3"; send down; send move "$4" "$5"; send up ;;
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
