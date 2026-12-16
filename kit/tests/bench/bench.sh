#!/usr/bin/env bash
# The benchmarks in one command (Linux, inside the build machine): builds the demo's production
# bundle, starts a headless session at scale 1, and runs tests/bench/bench.py for each painter.
#   tests/bench/bench.sh [PAINTERS="cpu shipped"] [TESTS=all] [EXTRA bench.py flags...]
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
export DO_NOT_TRACK=1
painters=${1:-cpu shipped}
tests=${2:-startup,memory,interact,click,block,typing,idle,sizes}
shift $(( $# > 2 ? 2 : $# )) || true
(cd apps/demo && timeout 120 node ../../packages/react/node/cli.mjs build)
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
mkdir -p tests/results tests/run
rm -f tests/run/bench.db*
for painter in $painters; do
  echo "== node $painter" >&2
  timeout 900 python3 tests/bench/bench.py --painter "$painter" --tests "$tests" "$@" \
    --out "tests/results/bench-node-$painter.json" || echo "bench $painter failed" >&2
done
