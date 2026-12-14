#!/usr/bin/env bash
# Find what wakes the demo when idle on the Tasks tab: context switches per second per thread,
# with the theme as built and with the CSS keyframes animation (on the hidden Visuals page) removed.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/gtk-session/env
T=${CARGO_TARGET_DIR:-$HOME/target/kit-spike-gtk}
mkdir -p /tmp/gtk-session/probe
cp "$here/../crates/demo/src/theme.css" /tmp/gtk-session/probe/with.css
grep -v 'animation: pulse 1.6s' "$here/../crates/demo/src/theme.css" > /tmp/gtk-session/probe/without.css
for v in with without; do
  rm -f /tmp/gtk-session/probe.sqlite*
  APP_DB=/tmp/gtk-session/probe.sqlite GSK_RENDERER=cairo APP_THEME=/tmp/gtk-session/probe/$v.css "$T/release/gtk-rs-demo" >/dev/null 2>&1 &
  pid=$!
  sleep 2
  python3 "$here/sql.py" /tmp/gtk-session/probe.sqlite tab tasks
  sleep 2
  s0=$(cat /proc/$pid/task/*/status | awk '/ctxt_switches/ {s+=$2} END {print s}')
  sleep 5
  s1=$(cat /proc/$pid/task/*/status | awk '/ctxt_switches/ {s+=$2} END {print s}')
  echo "keyframes animation $v (hidden page): $(( (s1 - s0) / 5 )) context switches/s"
  kill $pid; wait $pid 2>/dev/null || true
done
