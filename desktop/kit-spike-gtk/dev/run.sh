#!/usr/bin/env bash
# Run a spike binary in the test session, in the background.
#   dev/run.sh [--release] BIN [env assignments...]   e.g. dev/run.sh gtk-rs-demo GSK_RENDERER=cairo
#   dev/run.sh stop
#   dev/run.sh shot NAME          screenshot of the whole output into results/NAME.png
set -euo pipefail
. /tmp/gtk-session/env
here=$(cd "$(dirname "$0")/.." && pwd)
T=${CARGO_TARGET_DIR:-$HOME/target/kit-spike-gtk}
case "$1" in
  stop) pkill -f "$T/(debug|release)/gtk-rs-" 2>/dev/null || true; exit 0 ;;
  shot) grim "$here/results/$2.png"; echo "results/$2.png"; exit 0 ;;
esac
prof=debug
if [ "$1" = --release ]; then prof=release; shift; fi
bin=$1; shift
cd /tmp/gtk-session
env APP_DB=${APP_DB:-/tmp/gtk-session/demo.sqlite} "$@" setsid "$T/$prof/$bin" > "/tmp/gtk-session/$bin.log" 2>&1 < /dev/null &
echo $!
