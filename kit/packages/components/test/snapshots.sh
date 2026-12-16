#!/usr/bin/env bash
# The components' snapshot check (Linux, inside the build machine): renders every entry of the
# component library in light and dark at scale 1 (an external display) and at scale 2 (a Retina
# screen), fails if an entry fails to render, then runs the alignment and ring checks
# (test/checks.mjs) and, when a resvg binary is given, the icon comparison against resvg, on each.
#   packages/components/test/snapshots.sh [out folder] [resvg binary]
# The pictures go to <out folder>/scale-1 and <out folder>/scale-2.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
out=${1:-$kit/tests/results/components}
cd "$kit"
for scale in 1 2; do
  node packages/canvas/node/cli.mjs snapshot packages/components --out "$out/scale-$scale" --scale "$scale"
  node packages/components/test/checks.mjs "$out/scale-$scale"
  if [ -n "${2:-}" ]; then node packages/components/test/icons-vs-resvg.mjs "$out/scale-$scale" "$2" "$scale"; fi
done
