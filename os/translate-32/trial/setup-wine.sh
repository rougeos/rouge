#!/bin/bash
# setup-wine.sh WORK: 32-bit Wine (Debian 13) in a file tree of its own, and in it the 32-bit Windows version of a
# free launcher (itch, MIT). A trial, not for main: free software only, no account, nothing of it is kept.
set -eu
work=$1 here=$(cd "$(dirname "$0")" && pwd); old=$work/old; mkdir -p "$old/usr"/{lib,bin,sbin}
for x in lib bin sbin; do ln -s usr/$x "$old/$x"; done
python3 "$here/debs.py" i386 "$old" wine32 wine32-preloader libwine libz-mingw-w64 bash coreutils fontconfig fonts-dejavu-core fonts-liberation \
    libgl1 libglx-mesa0 libegl1 libegl-mesa0 libgl1-mesa-dri libxcomposite1 libxcursor1 libxfixes3 libxi6 libxinerama1 libxrandr2 libxrender1 \
    libxxf86vm1 libx11-6 libxext6 libgnutls30t64 | cut -c1-100
W=$old/usr/lib/i386-linux-gnu/wine
# What the packages' own scripts would do.
z=$(find "$old/usr" -name zlib1.dll -type f | grep i686 | head -1); rm -f "$W/i386-windows/zlib1.dll"; cp "$z" "$W/i386-windows/zlib1.dll"; mkdir -p "$old/opt"; cp "$z" "$old/opt/zlib1.dll"
loader=$(find "$old/usr/lib" -path '*i386-unix/wine' | head -1); [ -n "$loader" ] || loader=$(find "$old/usr/lib" -type f \( -name wine -o -name wine32 \) | head -1)
cp "$old/usr/lib/wine/wineserver32" "$old/usr/lib/wine/wineserver"; ln -s ../share "$old/usr/lib/share"; ln -s . "$old/usr/lib/lib"; ln -s . "$old/usr/share/wine/wine"
mkdir -p "$old/opt"; echo "${loader#"$old"}" | tee "$old/opt/loader"; file -b "$loader" "$old/usr/lib/wine/wineserver" "$W/i386-windows/wordpad.exe" | cut -c1-90
curl -sSfL -o "$work/itch.zip" https://github.com/itchio/itch/releases/download/v23.6.3/itch-23.6.3-full.nupkg
echo "12cd1219ab422a764b0743544eb5fd84749ea1d287625501f59ce17eb2e6d881  $work/itch.zip" | sha256sum -c
unzip -q "$work/itch.zip" 'lib/*' -d "$work/zip"; rm "$work/itch.zip"; mkdir -p "$old/opt"; mv "$work/zip/lib/net45" "$old/opt/itch"
# The package brings libraries of Microsoft's, which are not free software. They are taken out unused; Wine has its own.
cd "$old/opt/itch"; rm -f api-ms-win-*.dll d3dcompiler_47.dll msvcp140.dll ucrtbase.dll vcruntime140.dll
python3 -I - <<'P'
import pathlib, sys
left = [str(p) for p in pathlib.Path('.').rglob('*') if p.is_file() and 'Microsoft Corporation'.encode('utf-16le') in p.read_bytes()]
sys.exit('still there: ' + ' '.join(left) if left else 0)
P
file -b itch.exe
gcc -O1 -static -o "$old/bin/refuse32" "$here/../tests/refuse32.c"
printf 'root:x:0:0:root:/:/bin/sh\nuser:x:1000:1000:user:/tmp:/bin/sh\n' >"$old/etc/passwd"; printf 'root:x:0:\nuser:x:1000:\n' >"$old/etc/group"
echo '127.0.0.1 localhost' >"$old/etc/hosts"; head -c 16 /dev/urandom | od -An -tx1 | tr -d ' \n' >"$old/etc/machine-id"
mkdir -p "$old"/{proc,dev,sys,tmp}; du -sh "$old"
