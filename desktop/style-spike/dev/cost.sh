#!/usr/bin/env bash
# Point 4: start-up CPU and memory of the minimal app with no stylesheet, the on-demand
# stylesheet and the complete fixed sets, measured with desktop/bench (unchanged): the
# stripped rouge-style-min binary stands in for its `dioxus-min` entry and STYLE picks the
# sheet. Runs inside the Dioxus machine.
#   dev/cost.sh OUTDIR [runs]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
repo=$(cd "$here/../.." && pwd)
out=$1 runs=${2:-15}
bb=$repo/build/style-spike/bench
mkdir -p "$bb/bin/stripped" "$out"
strip -o "$bb/bin/stripped/dioxus-min" "${CARGO_TARGET_DIR:-$HOME/target/kit-spike-dioxus}/release/rouge-style-min"
ls -la "$bb/bin/stripped/dioxus-min"
export BENCH_BUILD=$bb
eval "$("$repo/desktop/bench/session.sh" start 800 600)"
trap '"$repo/desktop/bench/session.sh" stop >/dev/null 2>&1 || true' EXIT
for style in none used full full-palette; do
  echo "== $style, load $(cut -d' ' -f1-3 /proc/loadavg)"
  STYLE=$style python3 "$repo/desktop/bench/bench.py" startup --apps dioxus-min --configs default,single \
    --runs "$runs" --out "$out/startup-$style.jsonl" > /dev/null
  STYLE=$style python3 "$repo/desktop/bench/bench.py" memory --apps dioxus-min --configs default,single \
    --size 800x600 --out "$out/memory-$style.jsonl" > /dev/null
done
echo "done, load $(cut -d' ' -f1-3 /proc/loadavg)"
