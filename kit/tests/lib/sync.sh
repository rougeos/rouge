#!/usr/bin/env bash
# Run inside the Linux machine when the checkout lives on another machine's shared folder:
# copies the npm workspace (the repository's package.json and lock, kit/ and apps/) into the
# machine's own folder, kit/ to $KIT_HOME (default ~/rouge/kit) and the rest to the folder above it,
# where builds, node_modules and hot-reload edits live. Lock files are copied too, so the copy
# builds what the checkout pins; copy them back by hand if a build changes them on purpose.
# Files are compared by content and modification times are not carried over: a changed file gets
# the time it is copied, so cargo and other builds that go by times always see it as new, and an
# unchanged one keeps its old time (carrying the checkout's times over let a file edited before
# the last build in the copy look older than that build, and the build used stale output).
set -euo pipefail
here=$(cd "$(dirname "$0")/../.." && pwd)
top=$(dirname "$here")
dst=${KIT_HOME:-$HOME/rouge/kit}
# The workspace names kit's folders as kit/... (T244).
[[ $(basename "$dst") == kit ]] || { echo "sync.sh: KIT_HOME must be a folder named kit (the workspace above it names kit/...): $dst" >&2; exit 1; }
mkdir -p "$dst"
rsync -rlpD --checksum --exclude node_modules --exclude target --exclude dist --exclude results --exclude run \
  --exclude sess --exclude '*.db*' "$here/" "$dst/"
rsync -rlpD --checksum "$top/package.json" "$top/package-lock.json" "$(dirname "$dst")/"
if [[ -d $top/apps ]]; then
  rsync -rlpD --checksum --exclude node_modules --exclude dist "$top/apps/" "$(dirname "$dst")/apps/"
fi
