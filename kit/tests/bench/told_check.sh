#!/usr/bin/env bash
# Builds what told_check.mjs runs, and runs it (T1568). KIT_ADDON is the module, KIT_COMPOSITOR the compositor.
#
#   tests/bench/told_check.sh OUT
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cd "$kit"
out=$(realpath -m "${1:?the folder for what it writes}")
work=$kit/tests/run/told
mkdir -p "$work"
(cd tests/bench/told && node "$kit/packages/cli/node/cli.mjs" build --entry main.tsx --css app.css --out "$work/app.mjs")
"$kit/../node_modules/.bin/esbuild" packages/cli/node/cli.mjs --bundle --platform=node --format=esm --target=es2023 \
  --external:./build.mjs --log-level=warning --outfile="$work/kit-react.mjs"
cp tests/bench/told_check.mjs "$work/"
cat >"$work/package.json" <<'J'
{ "name": "told", "private": true, "type": "module", "kit": { "id": "com.rougeos.Told", "name": "Told" } }
J
export KIT_ADDON=${KIT_ADDON:-$kit/target/addon/kit_node_host.node}
# The reference: every frame told whole. A step that fails here is not fit for the check.
RUNE_WHOLE_FRAMES=1 node "$work/told_check.mjs" "$out/whole"
node "$work/told_check.mjs" "$out/told" "$out/whole"
