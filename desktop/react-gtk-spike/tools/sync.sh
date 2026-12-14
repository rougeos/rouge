#!/usr/bin/env bash
# Copy the app's sources into a working copy in the Linux machine's home folder, where
# node_modules and the generated bindings live (the project folder is mounted from the host;
# installing and file watching there are slow). Run inside the machine.
#   tools/sync.sh [dest]        default dest: ~/rgtk/app
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
dest=${1:-$HOME/rgtk/app}
mkdir -p "$dest"
rsync -a --delete --exclude node_modules --exclude dist --exclude package-lock.json --exclude data "$here/app/" "$dest/"
echo "synced to $dest"
