#!/usr/bin/env bash
# Extracts the four spike branches (read only) into $BENCH_BUILD/src/<name>/ so they can be
# built and run inside the OrbStack machines. Run on the host from anywhere in the repository.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
out=${BENCH_BUILD:-$repo/build/bench}
cd "$repo"
git fetch origin spike/kit-xilem spike/kit-gpui spike/kit-dioxus spike/react
for pair in xilem:kit-xilem:kit-spike gpui:kit-gpui:kit-spike-gpui dioxus:kit-dioxus:kit-spike-dioxus react:react:react-spike; do
  IFS=: read -r name branch dir <<<"$pair"
  mkdir -p "$out/src/$name"
  git archive "origin/spike/$branch" "desktop/$dir" | tar -x -C "$out/src/$name"
  echo "$name: $(git rev-parse --short "origin/spike/$branch")"
done
