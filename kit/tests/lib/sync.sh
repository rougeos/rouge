#!/usr/bin/env bash
# Run inside the Linux machine when the checkout lives on another machine's shared folder:
# copies kit/ into the machine's own folder ($KIT_HOME, default ~/kit/src), where builds,
# node_modules and hot-reload edits live. Lock files are copied too, so the copy builds what
# the checkout pins; copy them back by hand if a build changes them on purpose.
# Files are compared by content and modification times are not carried over: a changed file gets
# the time it is copied, so cargo and other builds that go by times always see it as new, and an
# unchanged one keeps its old time (carrying the checkout's times over let a file edited before
# the last build in the copy look older than that build, and the build used stale output).
set -euo pipefail
here=$(cd "$(dirname "$0")/../.." && pwd)
dst=${KIT_HOME:-$HOME/kit/src}
mkdir -p "$dst"
rsync -rlpD --checksum --exclude node_modules --exclude target --exclude dist --exclude results --exclude run \
  --exclude sess --exclude '*.db*' "$here/" "$dst/"
