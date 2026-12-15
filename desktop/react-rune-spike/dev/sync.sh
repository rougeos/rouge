#!/usr/bin/env bash
# Run inside the Linux machine: copy the spike from the project into the machine's own folder
# ($RR_HOME, default ~/rr-spike). Builds, node_modules and hot-reload edits live there.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
dst=${RR_HOME:-$HOME/rr-spike}
mkdir -p "$dst"
rsync -a --exclude node_modules --exclude target --exclude dist --exclude results --exclude run --exclude sess --exclude '*.db*' \
  --exclude Cargo.lock --exclude package-lock.json "$here/" "$dst/"
