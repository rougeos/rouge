#!/usr/bin/env bash
# First look at every screen, at scale 1 and at scale 1.5, with the default GSK renderer and
# with the CPU one (GSK_RENDERER=cairo). Screenshots and logs: results/shots/.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$here"
for scale in ${SCALES:-1 1.5}; do
  eval "$(RES=1600x1000 SCALE=$scale ./session.sh start 900 700)"
  s=${scale/./}
  for scr in ${SCREENS:-basics tasks visual text big}; do
    ./shot.sh "$scr-s$s" "$scr" 3 APP_DB="$HOME/day-spike/run/t-$s.db" DEMO_TRACE=1
  done
  ./shot.sh "basics-cairo-s$s" basics 3 GSK_RENDERER=cairo
  ./shot.sh "visual-cairo-s$s" visual 3 GSK_RENDERER=cairo
  ./session.sh stop
done
