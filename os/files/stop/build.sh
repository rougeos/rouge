#!/bin/sh
# Build cannot-start.efi, with clang and lld-link alone.
#
#   build.sh OUT_DIR x86_64|aarch64 FONT
#
# FONT is Inter's variable font (rouge/desktop-fonts.bst). Its letters are
# rasterised here by glyphs.c, built for and run on the build machine.
#
# The same input gives the same bytes: no time stamp, no path, no debug data.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$1
font=$3
case "$2" in
  x86_64) target=x86_64-unknown-windows; arch="-mno-red-zone" ;;
  aarch64|arm64) target=aarch64-unknown-windows; arch="-mgeneral-regs-only" ;;
  *) echo "unsupported architecture" >&2; exit 1 ;;
esac
mkdir -p "$out"
python3 -I -B "$here/generate.py" "$here/words.en" "$here/address" "$out"
# pkg-config prints the flags, several words.
# shellcheck disable=SC2046
${CC:-cc} -O2 -Wall -Werror "$here/glyphs.c" -o "$out/glyphs" $(pkg-config --cflags --libs freetype2)
"$out/glyphs" "$font" "$out/chars.txt" "$out/fonts.h"
# $arch is one word or none.
# shellcheck disable=SC2086
clang --target="$target" $arch -std=c17 -Os -ffreestanding -fno-builtin \
  -fno-stack-protector -mno-stack-arg-probe -fno-ident -Wall -Wextra -Werror \
  -I "$out" -c "$here/cannot-start.c" -o "$out/cannot-start.obj"
lld-link -subsystem:efi_application -entry:efi_main -nodefaultlib -timestamp:0 \
  -dynamicbase -out:"$out/cannot-start.efi" "$out/cannot-start.obj"
