#!/usr/bin/env bash
# Screenshot the headless session into results/NAME.png.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
. /tmp/dx-session/env
mkdir -p "$here/results"
grim "$here/results/$1.png"
echo "results/$1.png"
