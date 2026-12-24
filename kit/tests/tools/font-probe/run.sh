#!/usr/bin/env bash
# The font probe (probe.py, T251) in the build machine's box: builds the probe app, starts a
# headless session, names the face each line is drawn in with the box's own fonts, and stops the
# session. The native module must be built (crates/node-host/build-addon.sh).
#
#   tests/tools/font-probe/run.sh [OUT] [-- PROBE-ARGS]  # default tests/results/font-probe; e.g. -- --only he
#   tests/tools/font-probe/run.sh --pack TAR  # the bundle and the probe in one archive, to run
#                                             # where the box is not (the image: README.md)
#
# On the remote machine, at any pin (the branch must hold this folder):
#   kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
kit=$(cd "$here/../../.." && pwd)

app=$kit/packages/components/test/app
(cd "$app" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry fontProbe.tsx --css app.css --out dist/fontProbe.mjs >/dev/null)

if [ "${1:-}" = "--pack" ]; then
  tar=$(realpath -m "${2:?--pack names the archive to write}")
  tmp=$(mktemp -d)
  mkdir "$tmp/font-probe"
  cp "$here/probe.py" "$here/queries.py" "$here/lines.json" "$here/README.md" "$app/dist/fontProbe.mjs" "$tmp/font-probe/"
  tar -C "$tmp" -cf "$tar" font-probe
  rm -rf "$tmp"
  echo "font-probe: packed in $tar"
  exit 0
fi

out=$kit/tests/results/font-probe
if [ $# -gt 0 ] && [ "$1" != "--" ]; then out=$1; shift; fi
[ "${1:-}" = "--" ] && shift
# The app's own files for one script each, as the launcher gives them.
export KIT_FONT_SCRIPTS=${KIT_FONT_SCRIPTS-$(node "$kit/packages/cli/node/fonts.mjs" get KIT_FONT_SCRIPTS)}
eval "$("$kit/tests/lib/session.sh" start 1)"
trap '"$kit/tests/lib/session.sh" stop >/dev/null 2>&1 || true' EXIT
python3 "$here/probe.py" --bundle "$app/dist/fontProbe.mjs" --out "$out" "$@"
