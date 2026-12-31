#!/usr/bin/env bash
# T2863's trial on a hosted Mac, run from kit/: with the repair and without it.
set -uo pipefail
rounds=${1:-1}; [ $# -gt 0 ] && shift
export KIT_ADDON=$(ls "$PWD"/../build/kit-mac/prebuilt/*/kit_node_host.node | head -1)
echo "module: $KIT_ADDON"
GITHUB_PATH=/dev/null bash tests/ci/node-mac "$TMPDIR/node" && export PATH="$TMPDIR/node/bin:$PATH"
bash tests/ci/yarn-install.sh
app=packages/components/test/app
build() { # $1: suffix
  for e in rowMenu rowMenuSidebar; do
    (cd $app && node ../../../cli/node/cli.mjs build --entry $e.tsx --css app.css --out dist/$e$1.mjs >/dev/null) || echo "FAIL build $e$1"
  done
}
build ""
git show 0d38c2d19a:kit/packages/components/src/row-menu.ts > packages/components/src/row-menu.ts || { echo "FAIL no old row-menu.ts"; exit 1; }
build -old
git checkout -q -- packages/components/src/row-menu.ts
if [ -n "${T2863_TRACE:-}" ]; then
  git checkout -q -- packages/components/src/row-menu.ts
  python3 packages/components/test/row_menu_mac_trace.py && build ""
  python3 packages/components/test/row_menu_mac.py --rounds 2 --paths window --lists table --ways escape,other
  cat /tmp/t2863.log
  git checkout -q -- packages/components/src packages/react/src
  exit 0
fi
echo "== without the repair"
python3 packages/components/test/row_menu_mac.py --rounds "$rounds" --tag old "$@"
echo "== with the repair"
python3 packages/components/test/row_menu_mac.py --rounds "$rounds" "$@"
true
