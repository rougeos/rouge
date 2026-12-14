#!/usr/bin/env bash
# Runs the interactive checks in order, each with a time limit, logging to results/steps-rest.txt:
# partial repaint, text and input method, the panel, hot reload, the container.
here=$(cd "$(dirname "$0")" && pwd)
out=$here/../results/steps-rest.txt
: > "$out"
"$here/session.sh" start 1 | tail -1 >> "$out"
for s in idle-probe.sh damage.sh text.sh panel.sh; do
  echo "######## $s $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out"
  timeout 180 "$here/$s" >> "$out" 2>&1; echo "exit $?" >> "$out"
done
echo "######## hot reload: css $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out"
timeout 240 python3 "$here/hot-reload.py" css 8 >> "$out" 2>&1
echo "######## hot reload: rebuild and restart $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out"
timeout 600 python3 "$here/hot-reload.py" restart 4 >> "$out" 2>&1
"$here/run.sh" stop
echo "######## container $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out"
if ! podman image exists gtk-spike-runtime; then
  timeout 600 podman build -q -t gtk-spike-runtime "$here/container" >> "$out" 2>&1
fi
podman image inspect gtk-spike-runtime --format 'image size {{.Size}}' >> "$out" 2>&1
for r in cairo ""; do
  echo "-- GSK_RENDERER=${r:-unset}" >> "$out"
  timeout 60 "$here/container-run.sh" "$r" >> "$out" 2>&1
done
"$here/clean.sh"
echo "######## done" >> "$out"
