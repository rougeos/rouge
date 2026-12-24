#!/usr/bin/env bash
# How often the windows of an app draw, and what each frame waits for (T1377): frame_pace.mjs says what is read
# and how, packages/components/test/perf/framePace.tsx is the app. About two minutes for all of it.
#
#   tests/bench/frame_pace.sh OUT [VARIANT ...]            in the session it is started in. KIT_ADDON is the
#                                                         native module, else the one built here
#   tests/bench/frame_pace.sh --pack OUT.tar LOGGED [OTHER]
#                                                         for a machine with no checkout. LOGGED is a module
#                                                         built here with KIT_ADDON_FEATURES=frame-profile, and
#                                                         OTHER one to compare with it, such as with a change
#                                                         of the renderer's
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cd "$kit"
export MALLOC_ARENA_MAX=${MALLOC_ARENA_MAX:-2}
build() { # FOLDER
  (cd packages/components/test/perf && node "$kit/packages/cli/node/cli.mjs" build --entry framePace.tsx --css ../app/app.css --out "$1/app.mjs")
  # As os/elements/kit/launcher.bst makes the image's.
  "$kit/../node_modules/.bin/esbuild" packages/cli/node/cli.mjs --bundle --platform=node --format=esm --target=es2023 \
    --external:./build.mjs --log-level=warning --outfile="$1/kit-react.mjs"
  cp tests/bench/frame_pace.mjs "$1/"
  cat >"$1/package.json" <<'J'
{ "name": "frame-pace", "private": true, "type": "module", "kit": { "id": "com.rougeos.FramePace", "name": "Frame Pace" } }
J
}
if [ "${1:-}" = --pack ]; then
  out=$(realpath -m "$2") logged=$(realpath "$3") other=${4:+$(realpath "$4")} work=$(mktemp -d)
  trap 'rm -rf "${work:?}"' EXIT
  mkdir "$work/frame-pace"
  build "$work/frame-pace"
  cp "$logged" "$work/frame-pace/logged.node"
  [ -z "$other" ] || cp "$other" "$work/frame-pace/other.node"
  git rev-parse HEAD >"$work/frame-pace/commit"
  cp tests/bench/frame_pace.run.sh "$work/frame-pace/run.sh"
  tar -cf "$out" -C "$work" frame-pace
  ls -l "$out"
  exit
fi
work=$kit/tests/run/frame-pace
mkdir -p "$work"
build "$work"
export KIT_ADDON=${KIT_ADDON:-$kit/target/addon/kit_node_host.node}
exec node "$work/frame_pace.mjs" "$@"
