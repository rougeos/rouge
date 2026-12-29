#!/bin/sh
# sandbox.sh FOLDER: what a trial of the translator inside an app's sandbox takes, made on a Linux
# computer with a 32-bit compiler, as FOLDER/trial.tar: the translator of this tree, the test programs
# built so that they need no library (static/), the same built with a loader and libraries that an app
# carries (dynamic/, lib32/), and look.c. With COMPAT32 naming the files of the Flatpak extension
# org.freedesktop.Platform.Compat.i386, also window.c, linked against its libraries (window/), for which
# wayland-scanner and the xdg-shell protocol are taken. Then:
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
parts="translator look lib32 static dynamic"
if [ -n "$COMPAT32" ]; then
    mkdir -p "$all/window/lib"
    protocol=$(pkg-config --variable=pkgdatadir wayland-protocols)/stable/xdg-shell/xdg-shell.xml
    wayland-scanner client-header "$protocol" "$all/window/xdg-shell.h"
    wayland-scanner private-code "$protocol" "$all/window/xdg-shell.c"
    # Where the extension is mounted in an app.
    there=/app/lib/i386-linux-gnu
    gcc -m32 -O1 -Wall -Wno-unused-parameter -I"$all/window" -o "$all/window/window" "$here/window.c" \
        "$all/window/xdg-shell.c" "$COMPAT32/lib/libwayland-client.so.0" \
        -Wl,--dynamic-linker=$there/ld-linux.so.2 -Wl,-rpath=$there -Wl,--disable-new-dtags -Wl,-rpath-link="$COMPAT32/lib"
    # What it needs, and what that needs, from the extension alone.
    needed="ld-linux.so.2"
    look_at="$all/window/window"
    while [ -n "$look_at" ]; do
        next=""
        for file in $look_at; do
            for library in $(readelf -d "$file" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'); do
                case " $needed " in *" $library "*) continue ;; esac
                needed="$needed $library"
                next="$next $COMPAT32/lib/$library"
            done
        done
        look_at=$next
    done
    for library in $needed; do
        cp -L "$COMPAT32/lib/$library" "$all/window/lib/"
    done
    echo "from the extension: $needed"
    parts="$parts window"
fi
tar -C "$all" -cf "$folder/trial.tar" $parts
