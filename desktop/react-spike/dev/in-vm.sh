#!/usr/bin/env bash
# Run a command inside the spike's build machine, in this directory, with the pinned tools.
# Usage (from the Mac): dev/in-vm.sh <command...>
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
machine="${SPIKE_MACHINE:-rouge-de-ts}"
exec orb -m "$machine" bash -lc "cd '$here' && source dev/env.sh && $*"
