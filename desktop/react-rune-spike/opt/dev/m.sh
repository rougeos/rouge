#!/usr/bin/env bash
# Run inside the Linux machine: sync the spike into ~/rr-opt, then run the given command there
# with Node on the PATH and telemetry off.   opt/dev/m.sh CMD...
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
"$here/sync.sh"
cd "${RR_HOME:-$HOME/rr-opt}"
export PATH=/opt/node-v26.15.0/bin:$PATH DO_NOT_TRACK=1
exec "$@"
