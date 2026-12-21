#!/usr/bin/env bash
# Throwaway spike (T135): builds the two small Node-API modules and runs the measurements.
#   bash tests/spikes/t135-main-isolate/run.sh [SECONDS] [main|guard|both]
set -euo pipefail
cd "$(dirname "$0")"
inc="$(dirname "$(dirname "$(command -v node)")")/include/node"
mkdir -p out
gcc -O2 -shared -fPIC -I"$inc" addon.c -o out/addon.node
g++ -O2 -std=c++20 -shared -fPIC -I"$inc" guard.cc -o out/guard.node -lpthread
uname -srm
case "${2:-both}" in
  main) node main.mjs ./out/addon.node "${1:-60}" ;;
  guard) node guard.mjs ./out/guard.node "${1:-60}" ;;
  *) node main.mjs ./out/addon.node "${1:-60}"; node guard.mjs ./out/guard.node "${1:-60}" ;;
esac
