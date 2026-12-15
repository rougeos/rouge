#!/usr/bin/env bash
# Runs dev/measure.py with the spike's environment. Each measurement opens one inactive window at
# a time and closes it. Examples:
#   dev/measure.sh memory --runs 5
#   dev/measure.sh anim --size 2400x1350 --runs 3
set -euo pipefail
source "$(dirname "$0")/env.sh"
exec timeout 1200 python3 "$SPIKE_DIR/dev/measure.py" "$@"
