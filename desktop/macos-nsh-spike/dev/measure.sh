#!/usr/bin/env bash
# Runs dev/measure.py with the spike's environment. Each measurement opens one inactive window at
# a time (three for `instances`) and closes it. Examples:
#   dev/measure.sh memory --runs 5
#   dev/measure.sh all --runs 5
set -euo pipefail
. "$(dirname "$0")/env.sh"
exec timeout 1500 python3 -I "$SPIKE_DIR/dev/measure.py" "$@"
