#!/usr/bin/env bash
# Second pass of the interactive checks (the first pass lacked the session environment for hot
# reload, and focused fields through AT-SPI, which GTK refuses). Logs to results/steps-rest2.txt.
here=$(cd "$(dirname "$0")" && pwd)
out=$here/../results/steps-rest2.txt
: > "$out"
"$here/session.sh" start 1 | tail -1 >> "$out"
. /tmp/gtk-session/env
for s in damage.sh text.sh theme-thirdparty.sh; do
  echo "######## $s $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out"
  timeout 180 "$here/$s" >> "$out" 2>&1; echo "exit $?" >> "$out"
done
echo "######## hot reload: css $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out"
timeout 240 python3 "$here/hot-reload.py" css 8 >> "$out" 2>&1
echo "######## hot reload: rebuild and restart $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out"
timeout 600 python3 "$here/hot-reload.py" restart 4 >> "$out" 2>&1
"$here/run.sh" stop
echo "######## container" >> "$out"
podman image inspect gtk-spike-runtime --format 'image size {{.Size}}' >> "$out" 2>&1
for r in cairo auto; do
  echo "-- GSK_RENDERER=$r" >> "$out"
  timeout 60 "$here/container-run.sh" "$([ $r = auto ] || echo $r)" >> "$out" 2>&1
done
"$here/clean.sh"
echo "######## done" >> "$out"
