#!/usr/bin/env bash
# What an app's own frame costs, by its steps (T1568): app_frame.mjs says what is read and how,
# app_frame/main.tsx is the app. Linux only. About six minutes for three sizes, twelve with --input.
#
#   tests/bench/app_frame.sh OUT [--input] [--sizes ...] [--scenes ...] [--rounds 3]
#       KIT_ADDON is a native module built with KIT_ADDON_FEATURES=frame-profile, else the one built here;
#       KIT_COMPOSITOR the compositor, else the machine's rouge-compositor
#   tests/bench/app_frame.sh --pack OUT.tar MODULE     for a machine with no checkout; there:
#       tar -xf OUT.tar && ./app-frame/run.sh [--input] ...
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cd "$kit"
export MALLOC_ARENA_MAX=${MALLOC_ARENA_MAX:-2}
build() { # FOLDER
  (cd tests/bench/app_frame && node "$kit/packages/cli/node/cli.mjs" build --entry main.tsx --css app.css --out "$1/app.mjs")
  # As os/elements/kit/launcher.bst makes the image's.
  "$kit/../node_modules/.bin/esbuild" packages/cli/node/cli.mjs --bundle --platform=node --format=esm --target=es2023 \
    --external:./build.mjs --log-level=warning --outfile="$1/kit-react.mjs"
  cp tests/bench/app_frame.mjs tests/bench/app_frame_work.mjs "$1/"
  cat >"$1/package.json" <<'J'
{ "name": "app-frame", "private": true, "type": "module", "kit": { "id": "com.rougeos.AppFrame", "name": "App Frame" } }
J
}
if [ "${1:-}" = --pack ]; then
  out=$(realpath -m "$2") module=$(realpath "$3")
  mkdir -p tests/run
  work=$(mktemp -d "$kit/tests/run/app-frame-pack.XXXXXX")
  trap 'rm -rf "${work:?}"' EXIT
  mkdir "$work/app-frame"
  build "$work/app-frame"
  cp "$module" "$work/app-frame/logged.node"
  git rev-parse HEAD >"$work/app-frame/commit"
  cat >"$work/app-frame/run.sh" <<'R'
#!/bin/bash
# The app and the module are the pack's own; the fonts are the image's, as /usr/bin/kit-react sets them.
# Everything it writes is in out/, beside this.
cd "$(dirname "$0")" || exit
export KIT_ADDON=$PWD/logged.node MALLOC_ARENA_MAX=${MALLOC_ARENA_MAX:-2}
[ ! -r /usr/bin/kit-react ] || eval "$(grep -E '^export KIT_FONT_[A-Z]+=' /usr/bin/kit-react)"
echo "the app and the module $(cat commit), the image's module $(cat /usr/lib/rouge/kit/source-commit 2>/dev/null)"
exec node app_frame.mjs out "$@"
R
  chmod +x "$work/app-frame/run.sh"
  tar -cf "$out" -C "$work" app-frame
  ls -l "$out"
  exit
fi
out=$(realpath -m "${1:?the folder for what it writes}")
shift
work=$kit/tests/run/app-frame
mkdir -p "$work"
build "$work"
export KIT_ADDON=${KIT_ADDON:-$kit/target/addon/kit_node_host.node}
exec node "$work/app_frame.mjs" "$out" "$@"
