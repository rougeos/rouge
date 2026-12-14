#!/usr/bin/env bash
# Step 1: one binary on GTK's three renderers at fractional scale 1.5, with real pointer and
# keyboard input through the compositor (virtual pointer and virtual keyboard).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
"$here/session.sh" start 1.5 | tail -1
. /tmp/gtk-session/env
for r in cairo ngl vulkan; do
  "$here/run.sh" stop; sleep 0.3
  rm -f /tmp/gtk-session/demo.sqlite*
  "$here/run.sh" gtk-rs-demo GSK_RENDERER=$r GSK_DEBUG=renderer >/dev/null
  sleep 3
  "$here/input.sh" click 111 131          # the Tasks entry in the sidebar (logical pixels)
  sleep 0.5
  "$here/input.sh" click 600 100          # the new-task field
  "$here/input.sh" type "Typed with $r"
  "$here/input.sh" key Return
  sleep 0.5
  "$here/input.sh" click 300 333          # the third task's check box
  sleep 0.6
  "$here/run.sh" shot "step1-scale1.5-$r"
  echo "$r: $(grep -m1 'Using renderer' /tmp/gtk-session/gtk-rs-demo.log || true)"
  python3 "$here/sql.py" /tmp/gtk-session/demo.sqlite "SELECT id, title, done FROM tasks ORDER BY id DESC LIMIT 3"
done
"$here/run.sh" stop
