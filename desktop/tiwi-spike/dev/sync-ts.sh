#!/usr/bin/env bash
# Run inside the Linux machine. Sets up the TypeScript half of the proof in ~/tiwi-spike/rr: a copy
# of the React layer (spike/react-rune, desktop/react-rune-spike, with its node_modules and the
# host addon), plus this proof's files on top. The layer's own files are not changed.
#
#   dev/sync-ts.sh [SOURCE_OF_THE_LAYER]   (default: a machine copy of the layer at ~/rr-spike)
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
dst=${TIWI_HOME:-$HOME/tiwi-spike}/rr
src=${1:-$HOME/rr-spike}
mkdir -p "$dst"
if [ ! -d "$dst/node_modules" ]; then
  rsync -a --exclude run --exclude results --exclude sess --exclude dist "$src/" "$dst/"
fi
rsync -a --delete "$here/ts/packages/tiwi-rune/" "$dst/packages/tiwi-rune/"
rsync -a --delete "$here/ts/app/src/styled/" "$dst/app/src/styled/"
rsync -a "$here/ts/dev/" "$dst/dev/"
cp "$here/ts/tsconfig.styled.json" "$dst/"
ln -sfn ../packages/tiwi-rune "$dst/node_modules/tiwi-rune"
mkdir -p "$dst/run" "$dst/results"
