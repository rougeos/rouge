#!/bin/bash
# T1844: what the portal's and the compositor's checks need. Runs in the kit
# workflow's Fedora container on the remote machine, as the user ci without root: packages are
# downloaded with dnf and unpacked into a folder of our own (no install), which the environment
# points at. Pictures and logs go to /src/build/t378 (gitignored).
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
OUT=/src/build/t378
R=$OUT/root
mkdir -p "$OUT"/{s1,s2,log,css,rpms,dnfcache} "$R"
STAGE=${1:-all}
step() { echo; echo "== $* ($(date -u +%T))"; }

step unpack the packages into a folder of our own
WANT=(python3-gobject dbus-daemon dbus-common bubblewrap libseat-devel libinput-devel systemd-devel libdrm-devel
  mesa-libgbm-devel pixman-devel libxkbcommon-devel wayland-devel mesa-libEGL-devel)
D=(--setopt=cachedir="$OUT/dnfcache" -q)
if [ ! -f "$OUT/rpms/.done" ]; then
  names=()
  for w in "${WANT[@]}"; do
    n=$(dnf repoquery "${D[@]}" --whatprovides "$w" --latest-limit=1 --qf '%{name}\n' 2>/dev/null | head -1)
    [ -n "$n" ] && names+=("$n") || echo "not found: $w"
  done
  echo "packages: ${names[*]}"
  dnf download "${D[@]}" --resolve --destdir "$OUT/rpms" "${names[@]}" >"$OUT/log/dnf.log" 2>&1
  echo "dnf download exit $?, $(ls "$OUT"/rpms/*.rpm 2>/dev/null | wc -l) rpms"; tail -3 "$OUT/log/dnf.log"
  for f in "$OUT"/rpms/*.rpm; do
    if command -v rpm2archive >/dev/null; then rpm2archive - <"$f" | tar -xz -C "$R" 2>/dev/null
    else rpm2cpio "$f" | (cd "$R" && cpio -idm --quiet 2>/dev/null); fi
  done
  touch "$OUT/rpms/.done"
fi
ls "$R/usr/bin" | grep -E 'widget-factory|adwaita-1-demo|gnome-calculator' | tr '\n' ' '; echo
for f in "$R"/usr/lib64/pkgconfig/*.pc "$R"/usr/share/pkgconfig/*.pc; do
  [ -f "$f" ] && sed -i -E "s#^(prefix|exec_prefix|libdir|includedir)=/usr#\1=$R/usr#" "$f"; done
for l in "$R"/usr/lib64/*.so; do [ -e "$l" ] || ln -sf "/usr/lib64/$(readlink "$l")" "$l"; done
PY=$(ls -d "$R"/usr/lib64/python3.*/site-packages 2>/dev/null | head -1)
mkdir -p "$OUT/schemas"
cp /usr/share/glib-2.0/schemas/*.xml "$R"/usr/share/glib-2.0/schemas/*.xml "$OUT/schemas/" 2>/dev/null
glib-compile-schemas "$OUT/schemas"
cat >"$OUT/fonts.conf" <<EOF
<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig><include ignore_missing="yes">/etc/fonts/fonts.conf</include><dir>$R/usr/share/fonts</dir><cachedir>$OUT/fccache</cachedir></fontconfig>
EOF
cat >"$OUT/env.sh" <<EOF
export PATH=$R/usr/bin:\$PATH LD_LIBRARY_PATH=$R/usr/lib64 XDG_DATA_DIRS=$R/usr/share:/usr/share
export GI_TYPELIB_PATH=$R/usr/lib64/girepository-1.0:/usr/lib64/girepository-1.0 PYTHONPATH=$PY:$R/usr/lib/python3/site-packages
export GSETTINGS_SCHEMA_DIR=$OUT/schemas FONTCONFIG_FILE=$OUT/fonts.conf GDK_PIXBUF_MODULE_FILE=$OUT/loaders.cache
export PKG_CONFIG_PATH=$R/usr/lib64/pkgconfig:$R/usr/share/pkgconfig R=$R
EOF
. "$OUT/env.sh"
q=$(ls /usr/bin/gdk-pixbuf-query-loaders* "$R"/usr/bin/gdk-pixbuf-query-loaders* 2>/dev/null | head -1)
[ -n "$q" ] && $q /usr/lib64/gdk-pixbuf-2.0/2.10.0/loaders/*.so "$R"/usr/lib64/gdk-pixbuf-2.0/2.10.0/loaders/*.so >"$OUT/loaders.cache" 2>/dev/null
