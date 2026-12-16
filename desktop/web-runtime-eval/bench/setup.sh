#!/usr/bin/env bash
# Inside the Linux machine: copy the evaluation's sources into ~/web-eval/src (the checkout may be a
# slow shared folder), then optionally install and build.
#   bench/setup.sh SRC_DIR [sync|install|build]
set -euo pipefail
src=${1:?source folder (desktop/web-runtime-eval)}
what=${2:-sync}
dst=~/web-eval/src
mkdir -p "$dst"
rsync -a --exclude node_modules --exclude dist --exclude results "$src"/ "$dst"/
case "$what" in
sync) ;;
install)
  (cd "$dst/demo" && npm install --no-audit --no-fund)
  (cd "$dst/electron" && npm install --no-audit --no-fund)
  ;;
build)
  (cd "$dst/demo" && npm run build)
  ;;
esac
