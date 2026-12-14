#!/usr/bin/env bash
# Stop a running dev/bench-all.sh and everything it started.
for p in $(pgrep -f 'kit-spike-gtk/dev/(bench-all.sh|bench-gtk.py)'); do
  [ "$p" != $$ ] && kill "$p" 2>/dev/null
done
"$(dirname "$0")/clean.sh"
