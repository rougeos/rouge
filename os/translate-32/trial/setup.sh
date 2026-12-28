#!/bin/bash
# setup.sh WORK: a file tree of 32-bit programs of 2017 (Debian 9), and in it a free launcher (itch, MIT).
# A trial, not for main: free software only, no account, nothing of it is kept.
set -eu
work=$1 here=$(cd "$(dirname "$0")" && pwd); old=$work/old; mkdir -p "$old" "$work/deb"
DEBS_FROM=http://archive.debian.org/debian/ DEBS_DIST=stretch python3 "$here/debs.py" i386 "$old" bash coreutils findutils tar gzip xz-utils openttd openttd-opengfx \
    libgtk2.0-0 libnss3 libxss1 libxtst6 libasound2 libcups2 libdbus-1-3 dbus libx11-xcb1 libxcursor1 libxdamage1 libxrandr2 libxcomposite1 \
    libxi6 libstdc++6 libgconf-2-4 fontconfig fonts-dejavu-core libexpat1 xdg-utils libnotify4 libudev1 libsecret-1-0 ca-certificates | cut -c1-100
curl -sSfL -o "$work/itch.tar.xz" https://github.com/itchio/itch/releases/download/v23.6.3/itch-23.6.3-386.tar.xz
echo "8294f954ce410354a0aeedd975b621d1c58c1fca1ea212ed7950612e8d4adfcc  $work/itch.tar.xz" | sha256sum -c
mkdir -p "$old/opt/itch" && tar xJf "$work/itch.tar.xz" -C "$old/opt/itch" --strip-components 1
cp -a "$old/opt/itch" "$old/opt/measure" && rm "$old/opt/measure/resources/app.asar" && cp -r "$here/pages" "$old/opt/measure/resources/app"
gcc -O1 -static -o "$old/bin/refuse32" "$here/../tests/refuse32.c"
printf 'root:x:0:0:root:/:/bin/sh\nuser:x:1000:1000:user:/tmp:/bin/sh\nmessagebus:x:101:101::/run/dbus:/bin/false\n' >"$old/etc/passwd"
printf 'root:x:0:\nuser:x:1000:\nmessagebus:x:101:\n' >"$old/etc/group"
echo '127.0.0.1 localhost' >"$old/etc/hosts"; head -c 16 /dev/urandom | od -An -tx1 | tr -d ' \n' >"$old/etc/machine-id"
mkdir -p "$old"/{proc,dev,sys,tmp,run/dbus,var}; [ -e "$old/var/run" ] || ln -s /run "$old/var/run"
du -sh "$old"
