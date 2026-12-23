#!/usr/bin/env bash
# Packs the measure of Quick Look's times (T102) for a machine with no checkout: one folder in a
# tar, with the app, the launcher, a native module and the scripts.
#
#   tests/bench/quick_look/pack.sh MODULE COMMIT OUT.tar     MODULE: kit_node_host.node, built at COMMIT
#
# There: run.sh PHOTO [PHOTO] prints the two commands to start.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
kit=$(cd "$here/../../.." && pwd)
module=$(realpath "$1") commit=$2 out=$(realpath -m "$3")
# The JavaScript and the module speak one protocol. Where the native code of the two is not the same,
# the table names the files, for a reader to say whether they matter.
differ=$(git -C "$kit" diff --name-only "$commit" -- crates patches Cargo.lock | xargs -n1 basename 2>/dev/null | sort -u | paste -sd' ' -)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
to=$work/quick-look
mkdir "$to"
cd "$kit/packages/components/test/perf"
node "$kit/packages/cli/node/cli.mjs" build --entry quickLookTimes.tsx --css ../app/app.css --out "$to/app.mjs"
cd "$kit"
# As os/elements/kit/launcher.bst makes the image's.
"$kit/../node_modules/.bin/esbuild" packages/cli/node/cli.mjs --bundle --platform=node --format=esm --target=es2023 \
  --external:./build.mjs --log-level=warning --outfile="$to/kit-react.mjs"
cp "$module" "$to/kit_node_host.node"
cp "$here/keys.py" "$here/table.py" "$here/run.sh" "$to/"
echo "$(git rev-parse HEAD), its module of $(git rev-parse "$commit")${differ:+, which differs in $differ}" >"$to/commit"
cat "$to/commit"
cat >"$to/package.json" <<'J'
{ "name": "quick-look-times", "private": true, "type": "module", "kit": { "id": "com.rougeos.QuickLookTimes", "name": "Quick Look Times" } }
J
tar -cf "$out" -C "$work" quick-look
ls -l "$out" "$to"
