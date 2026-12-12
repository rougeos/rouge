#!/usr/bin/env bash
# Run web/main.tsx on the React spike (Node, Vite module runner) with a stylesheet and take a
# screenshot. Runs inside the React machine, from the React spike's directory, with its
# dev/env.sh sourced; web/*.tsx must be copied to app/style/ first.
#   react-shot.sh STYLE.css OUT.png [dark]
set -euo pipefail
css=$1 out=$2 dark=${3:-}
eval "$(dev/compositor.sh)"
pkill -f '[s]tyle-screen-marker' 2>/dev/null || true
sleep 0.3
STYLE_CSS=$css DARK=$([ -n "$dark" ] && echo 1 || echo 0) \
  setsid node tools/dev.mjs app/style/main.tsx style-screen-marker > /tmp/style-screen.log 2>&1 < /dev/null &
for _ in $(seq 300); do
  swaymsg -t get_tree 2>/dev/null | grep -q '"Utility classes from TSX"' && break
  sleep 0.1
done
sleep 2
grim "$out"
pkill -f '[s]tyle-screen-marker' 2>/dev/null || true
echo "$out"
