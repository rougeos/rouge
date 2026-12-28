#!/bin/bash
# payload.sh OUT.img: the trial's programs, built here on the runner, on a small disk for the
# test machine: the translator, a 32-bit program (static and dynamic) with the C library it needs, a
# 64-bit "game", and Wine's 32-bit Debian build with a small Windows program.
set -euo pipefail
out=$(realpath -m "$1"); cd "$(dirname "$0")/src"
sudo apt-get install -y -q --no-install-recommends gcc-multilib libc6-dev-i386 lib32gcc-s1 gcc-mingw-w64-i686-posix > /dev/null
sh build.sh
p=$(mktemp -d /var/tmp/t32.XXXXXX); mkdir -p "$p/app/bin" "$p/app/root32/lib" "$p/wine/bin" "$p/out"
gcc -m32 -O2 -pthread -static -o "$p/app/bin/t32s" t32.c -lm
gcc -m32 -O2 -pthread -o "$p/app/bin/t32d" t32.c -lm
gcc -O2 -static -o "$p/app/bin/game64" game64.c
cp xlat "$p/app/bin/"
for l in ld-linux.so.2 libc.so.6 libm.so.6 libgcc_s.so.1; do cp -L "/usr/lib32/$l" "$p/app/root32/lib/"; done
file "$p"/app/bin/* | cut -c1-150
if [ "${WINE:-1}" = 1 ]; then
  w=$p/wine/root32; mkdir -p "$w/usr/lib" "$w/usr/bin" "$w/usr/sbin"; for x in lib bin sbin; do ln -s "usr/$x" "$w/$x"; done
  python3 -I "$PWD/debs.py" "$w" wine32 libwine libz-mingw-w64 | cut -c1-160
  cp "$w/usr/lib/wine/wineserver32" "$w/usr/lib/wine/wineserver"
  cp "$w"/usr/i686-w64-mingw32/lib/zlib1.dll "$p/wine/"
  # Only what a console program needs: no documents, no second copies of the archives.
  rm -rf "$w/.debs" "$w/usr/share/doc" "$w/usr/share/man" "$w/usr/share/locale" "$w/usr/share/fonts" "$w/usr/share/icons" "$w/usr/i686-w64-mingw32" "$w/var" "$w/etc/fonts"
  ln -s ../share "$w/usr/lib/share"; ln -s . "$w/usr/lib/lib"; ln -s . "$w/usr/share/wine/wine"
  # The packages have links with whole paths into /usr/lib; in the app they lead into its own folder.
  find "$w" -type l -lname '/*' -print0 | while IFS= read -r -d '' l; do t=$(readlink "$l"); ln -sfn "/app/root32$t" "$l"; done
  i686-w64-mingw32-gcc-posix -O2 -static -o "$p/wine/w.exe" w.c
  cp xlat "$p/wine/bin/"; du -sm "$p/wine" | cut -f1
fi
chmod -R a+rX "$p"; size=$(( $(du -sm "$p" | cut -f1) * 13 / 10 + 5000 ))   # and room for the repository made in the machine
rm -f "$out"; truncate -s "${size}M" "$out"; mkfs.ext4 -q -m 0 -O ^has_journal -d "$p" "$out"; rm -rf "$p"; ls -la "$out"
