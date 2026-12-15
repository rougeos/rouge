#!/usr/bin/env bash
# Run inside the Linux machine: copy the spike (with opt/) into the optimisation round's own
# machine folder ($RR_HOME, default ~/rr-opt), so the proof's copy in ~/rr-spike stays as it was.
set -euo pipefail
here=$(cd "$(dirname "$0")/../.." && pwd)
export RR_HOME=${RR_HOME:-$HOME/rr-opt}
"$here/dev/sync.sh"
