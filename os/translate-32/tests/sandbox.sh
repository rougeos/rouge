#!/bin/sh
# sandbox.sh FOLDER: what a trial of the translator inside an app's sandbox takes, made on a Linux
# computer with a 32-bit compiler, as FOLDER/trial.tar: the translator of this tree, the test programs
# built so that they need no library (static/), the same built with a loader and libraries that an app
# carries (dynamic/, lib32/), and look.c. Then:
#
#   TRANSLATE_32_TRIAL=FOLDER/trial.tar os/tests/accounts.py --disk … --out … --parts T32
set -e
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
folder=$(cd "$1" && pwd)
all=$folder/all
rm -rf "$all"
mkdir -p "$all/lib32"
(cd "$here/.." && CARGO_TARGET_DIR="$folder/target" cargo build --release --locked)
cp "$folder/target/release/rouge-translate-32" "$all/translator"
CC32="gcc -m32 -static" CC64=gcc "$here/build.sh" "$all/static"
CC32="gcc -m32 -Wl,--dynamic-linker=/app/lib32/ld-linux.so.2 -Wl,-rpath=/app/lib32 -Wl,--disable-new-dtags" CC64=gcc \
    "$here/build.sh" "$all/dynamic"
# Those that start programs or share memory, with threads and signals: enough to see the loader.
printf '%s\n' processes threads ipc signals runs >"$all/dynamic/names"
for library in ld-linux.so.2 libc.so.6 libm.so.6 libgcc_s.so.1; do
    cp -L "$(gcc -m32 -print-file-name=$library)" "$all/lib32/$library"
done
gcc -O1 -Wall -static -o "$all/look" "$here/look.c"
tar -C "$all" -cf "$folder/trial.tar" translator look lib32 static dynamic
