#!/bin/sh
# Builds our boot loader for os/tests/loader-disks.py on a machine that has no
# BuildStream (a hosted runner: os/tools/hosted): systemd's source at the
# element's pin, the patches of PATCHES, the element's options.
#   sh os/tests/loader-disks-build.sh PATCHES-FOLDER OUTPUT.efi
set -eu
patches=$(cd "$1" && pwd)
out=$(realpath "$2")
element=$(dirname "$(dirname "$(realpath "$0")")")/elements/rouge/start-up-loader.bst
commit=$(sed -n 's/^  ref: v[0-9.]*-0-g//p' "$element")
src=$(mktemp -d)
git -C "$src" init -q
git -C "$src" fetch -q --depth 1 https://github.com/systemd/systemd.git "$commit"
git -C "$src" checkout -q FETCH_HEAD
for p in "$patches"/*.patch; do git -C "$src" apply "$p"; done
meson setup "$src/_build" "$src" --buildtype=plain --auto-features=disabled -Db_lto=true \
    -Dmode=release -Dbootloader=enabled -Defi=true -Dtpm=true -Dtests=false -Dman=disabled >/dev/null
ninja -C "$src/_build" src/boot/systemd-bootx64.efi >/dev/null
cp "$src/_build/src/boot/systemd-bootx64.efi" "$out"
