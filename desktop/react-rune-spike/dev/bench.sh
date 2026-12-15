#!/usr/bin/env bash
# Run inside the Linux machine: build the production bundle, start a headless sway session at
# scale 1, and run dev/bench.py for each runtime and painter.
#   dev/bench.sh [RUNTIMES="node bun"] [PAINTERS="cpu shipped"] [TESTS=all] [BUNDLE=dist/app.mjs]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
export PATH=/opt/node-v26.15.0/bin:$PATH DO_NOT_TRACK=1
bundle=${4:-dist/app.mjs}
[ "$bundle" = dist/app.mjs ] && timeout 120 node dev/build.mjs
eval "$(dev/session.sh start 1)"
trap 'dev/session.sh stop' EXIT
mkdir -p results run
rm -f run/bench.db*
for rt in ${1:-node bun}; do
  for painter in ${2:-cpu shipped}; do
    tests=${3:-startup,memory,interact,click,block,typing,idle,sizes}
    echo "== $rt $painter" >&2
    timeout 900 python3 dev/bench.py --runtime "$rt" --bundle "$bundle" --painter "$painter" --tests "$tests" \
      --out "results/bench-$rt-$painter.json" || echo "bench $rt $painter failed" >&2
  done
done
