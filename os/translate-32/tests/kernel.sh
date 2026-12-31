#!/bin/sh
# kernel.sh FOLDER: brings the source of the image's kernel, which os/elements/kernel/linux.bst pins, and
# makes its headers for programs. For the tests that read them (tests/kernel/mod.rs):
#   KERNEL_SOURCE=FOLDER KERNEL_HEADERS=FOLDER/usr/include
set -e
here=$(cd "$(dirname "$0")" && pwd)
folder=$1
commit=$(sed -n 's/^  ref: v[0-9.]*-[0-9]*-g\([0-9a-f]*\)$/\1/p' "$here/../../elements/kernel/linux.bst")
[ ${#commit} = 40 ] || { echo "no commit found: $commit" >&2; exit 1; }
git init -q "$folder"
cd "$folder"
# By its commit, so whoever serves it cannot give another.
git fetch -q --depth 1 https://github.com/gregkh/linux.git "$commit"
git -c advice.detachedHead=false checkout -q FETCH_HEAD
make -s headers_install ARCH=x86
echo "the kernel: $(git log -1 --format=%s)"
