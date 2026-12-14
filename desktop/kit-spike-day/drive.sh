#!/usr/bin/env bash
# Run drive.py scenarios in a fresh headless session.  drive.sh [SCALE] scenario:prefix ...
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$here"
scale=${SCALE:-1}
eval "$(RES=1600x1000 SCALE=$scale ./session.sh start 900 700)"
export GTK_A11Y=atspi
if [ ! -d "$HOME/day-spike/vgen/vproto" ]; then
  rm -rf "$HOME/day-spike/vgen"
  python3 -m pywayland.scanner -i /usr/share/wayland/wayland.xml "$here/vpointer/wlr-virtual-pointer-unstable-v1.xml" -o "$HOME/day-spike/vgen/vproto"
  touch "$HOME/day-spike/vgen/vproto/__init__.py"
fi
for s in "$@"; do
  timeout 120 python3 "$here/drive.py" "${s%%:*}" "${s#*:}"
done
./session.sh stop
