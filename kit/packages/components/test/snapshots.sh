#!/usr/bin/env bash
# The components' snapshot check (Linux, inside the build machine): renders every entry of the
# component library at scale 2 in light and dark, fails if an entry fails to render, then runs the
# alignment and ring checks (test/checks.mjs) and the icon comparison against resvg when a resvg
# binary is given.
#   packages/components/test/snapshots.sh [out folder] [resvg binary]
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
out=${1:-$kit/tests/results/components}
cd "$kit"
node packages/canvas/node/cli.mjs snapshot packages/components --out "$out" --scale 2
node packages/components/test/checks.mjs "$out"
if [ -n "${2:-}" ]; then node packages/components/test/icons-vs-resvg.mjs "$out" "$2"; fi
