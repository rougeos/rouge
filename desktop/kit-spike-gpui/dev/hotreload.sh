#!/usr/bin/env bash
# Hot-reload measurement on the task list, with `dx serve --hot-patch` already running the demo
# (see README, "Hot reload"). For one edit: apply it, then report the time from the save to
# GPUI's "hot reload applied" log line and to the first changed screenshot.
# Usage: dev/hotreload.sh NAME FILE 'sed-expression'
set -uo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
name="$1"; file="$2"; expr="$3"
log=.logs/dx.log
before=$(grep -c "hot reload applied" "$log")
grim /tmp/gpui-spike-before.png
b=$(md5sum </tmp/gpui-spike-before.png)
t0=$(date +%s.%N)
sed -i "$expr" "$file"
applied=""; shown=""
while :; do
  now=$(date +%s.%N)
  if [ -z "$applied" ] && [ "$(grep -c "hot reload applied" "$log")" -gt "$before" ]; then applied=$now; fi
  if [ -z "$shown" ]; then
    grim /tmp/gpui-spike-after.png
    [ "$(md5sum </tmp/gpui-spike-after.png)" != "$b" ] && shown=$now
  fi
  [ -n "$applied" ] && [ -n "$shown" ] && break
  awk -v a="$now" -v b="$t0" 'BEGIN{exit !(a-b>300)}' && { echo "$name: gave up after 300 s"; break; }
  sleep 0.2
done
cp /tmp/gpui-spike-after.png "results/hotreload-$name.png"
awk -v t0="$t0" -v a="${applied:-0}" -v s="${shown:-0}" -v n="$name" \
  'BEGIN{printf "%s: patch applied after %s, screen changed after %s\n", n, (a?sprintf("%.1f s",a-t0):"never"), (s?sprintf("%.1f s",s-t0):"never")}'
