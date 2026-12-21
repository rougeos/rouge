#!/usr/bin/env bash
# Throwaway spike (T135): builds the small Node-API module and runs the measurement.
#   bash tests/spikes/t135-main-isolate/run.sh [SECONDS]
set -euo pipefail
cd "$(dirname "$0")"
inc="$(dirname "$(dirname "$(command -v node)")")/include/node"
mkdir -p out
gcc -O2 -shared -fPIC -I"$inc" addon.c -o out/addon.node
uname -srm
node main.mjs ./out/addon.node "${1:-60}"
