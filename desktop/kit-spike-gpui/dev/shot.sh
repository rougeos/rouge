#!/usr/bin/env bash
# shot.sh OUT.png [timeout_s] - wait until the output shows more than the solid
# background (a window has drawn), then take the screenshot. On a loaded machine with
# software rendering a debug build can take minutes to draw its first frame.
set -uo pipefail
out="$1"; limit="${2:-300}"
start=$(date +%s)
while :; do
  grim "$out"
  n=$(magick "$out" -format %k info: 2>/dev/null || echo 0)
  [ "$n" -gt 4 ] && break
  [ $(( $(date +%s) - start )) -ge "$limit" ] && { echo "shot.sh: nothing drawn after ${limit}s" >&2; exit 1; }
  sleep 1
done
