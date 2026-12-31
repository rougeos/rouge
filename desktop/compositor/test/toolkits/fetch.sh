#!/bin/sh
# The other toolkits' programs for the toolkit check (T479), unpacked without
# root into $1 (default build/toolkits): Fedora's own prebuilt packages of GTK 4
# and PyGObject, Qt 6 and PyQt6, Firefox and Chromium. Nothing is built.
# Prints what it got, its size and how long it took; `env` then prints the
# variables that point the programs at it. TOOLKITS_EXTRA names more packages (T620);
# TOOLKITS_ONLY names the packages in place of all of them (the framework's drag check: GTK 4 alone).
set -e
D=${1:-build/toolkits}
mkdir -p "$D/rpms" "$D/root"
D=$(cd "$D" && pwd)
start=$(date +%s)
if [ ! -e "$D/root/done" ]; then
  # (Without the 32-bit packages, which x86_64 offers too and which do not resolve.)
  dnf download -q --resolve --exclude='*.i686' --setopt=cachedir="$D/cache" --destdir "$D/rpms" \
    ${TOOLKITS_ONLY:-gtk4 gtk3 python3-gobject gobject-introspection \
      python3-pyqt6 python3-pyqt6-base qt6-qtdeclarative qt6-qtwayland \
      firefox chromium} ${TOOLKITS_EXTRA:-} >/dev/null
  cd "$D/root"
  for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf - 2>/dev/null || true; done
  # A library link the packages leave dangling points at the copy in the image.
  for l in usr/lib64/*.so*; do
    if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
  done
  # Chromium's packages put some of its libraries in folders of their own.
  ls -d "$D"/root/usr/lib64/*/ "$D"/root/usr/lib64/pipewire-*/jack/ 2>/dev/null | while read -r d; do ls "$d"*.so* >/dev/null 2>&1 && echo "${d%/}"; done > "$D/root/libdirs" || true
  touch done
  cd - >/dev/null
fi
rm -rf "$D/cache"
echo "toolkits: $(ls "$D/rpms" | wc -l) packages, $(du -sh "$D/rpms" | cut -f1) downloaded, $(du -sh "$D/root" | cut -f1) unpacked, $(( $(date +%s) - start )) s"
for p in gtk4 gtk3 python3-gobject qt6-qtbase qt6-qtdeclarative python3-pyqt6 firefox chromium; do
  f=$(ls "$D/rpms" | grep -E "^$p-[0-9]" | head -1)
  echo "  $p: ${f%.rpm}"
done
