#!/usr/bin/env bash
# Inside the Linux machine: start the headless sway session of desktop/bench (800x600 floating
# windows, pixman), run one phase of bench.py in it, stop the session.
#   SESSION_SH=<checkout>/desktop/bench/session.sh bench/run.sh PHASE [bench.py options]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
session=${SESSION_SH:?path to desktop/bench/session.sh}
eval "$("$session" start 800 600)"
trap '"$session" stop' EXIT
python3 "$here/bench.py" "$@"
