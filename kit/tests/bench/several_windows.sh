#!/usr/bin/env bash
# What a second and a third window cost, and what they do to the first one's frames (T820): the app
# packages/components/test/perf/severalWindowsCost.tsx, which measures itself for half a minute and prints a
# table. With the native module built.
#
#   tests/bench/several_windows.sh                       in the session it is started in, or headless without one
#   tests/bench/several_windows.sh --pack MODULE OUT.tar   for a machine with no checkout. MODULE is
#                                                        kit_node_host.node, built at this commit
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cd "$kit"
# As the script that starts an installed app has it (os/files/kit-launcher/kit-react).
export MALLOC_ARENA_MAX=${MALLOC_ARENA_MAX:-2}
build() { # FOLDER: the app and its declaration in it.
  (cd packages/components/test/perf && node "$kit/packages/cli/node/cli.mjs" build --entry severalWindowsCost.tsx --css ../app/app.css --out "$1/app.mjs")
  cat >"$1/package.json" <<'J'
{ "name": "several-windows-cost", "private": true, "type": "module", "kit": { "id": "com.rougeos.SeveralWindowsCost", "name": "Several Windows Cost" } }
J
}
if [ "${1:-}" = --pack ]; then
  module=$(realpath "$2") out=$(realpath -m "$3") work=$(mktemp -d)
  trap 'rm -rf "${work:?}"' EXIT
  mkdir "$work/several-windows"
  build "$work/several-windows"
  # As os/elements/kit/launcher.bst makes the image's.
  "$kit/../node_modules/.bin/esbuild" packages/cli/node/cli.mjs --bundle --platform=node --format=esm --target=es2023 \
    --external:./build.mjs --log-level=warning --outfile="$work/several-windows/kit-react.mjs"
  cp "$module" "$work/several-windows/kit_node_host.node"
  git rev-parse HEAD >"$work/several-windows/commit"
  printf '%s\n' '#!/bin/sh' 'cd "$(dirname "$0")" && MALLOC_ARENA_MAX=${MALLOC_ARENA_MAX:-2} KIT_ADDON=$PWD/kit_node_host.node exec node kit-react.mjs start --bundle app.mjs' >"$work/several-windows/run.sh"
  tar -cf "$out" -C "$work" several-windows
  ls -l "$out"
  exit
fi
mkdir -p tests/run/several-windows
build "$kit/tests/run/several-windows"
if [ -z "${WAYLAND_DISPLAY:-}" ]; then
  eval "$(tests/lib/session.sh start 1 pixman)"
  trap 'cd "$kit" && tests/lib/session.sh stop' EXIT
fi
cd tests/run/several-windows
KIT_ADDON=${KIT_ADDON:-$kit/target/addon/kit_node_host.node} timeout 120 node "$kit/packages/cli/node/cli.mjs" start --bundle app.mjs
