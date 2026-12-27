#!/bin/bash
# Inside an image, as root (integrity test F1, task T1147): are fonts found
# with a font cache that was made under an older image? It works in a mount
# namespace of its own and leaves nothing behind.
#
#   fonts-old-cache.sh CONTENT-DATES
#
# CONTENT-DATES is os/files/oci/content-dates.py. The older image is this one with
# other fonts: the folder "rouge" is missing, one folder lacks a file it has
# now, and another has a file that is gone now. Its folders have the dates
# the image step would give them: by content if this image's own are, else
# those this image has, one for all.
#
# Prints, tab-separated:
#   dates  content | fixed
#   old    WHO  FILES                    the old cache's files, made just now
#   old    WHO  FONTS  HIDDEN  GONE      fonts of this image that fc-list
#          gives, those it does not, and those it names that are gone
# WHO is person, app (a sandbox that reads the image's caches too) or
# app-own (one whose fontconfig cannot read them, only its own old cache).
set -u
[ "${2:-}" = inside ] || exec unshare -m --propagation private bash "$0" "$1" inside
rule=$1 fonts=/usr/share/fonts caches=/usr/lib/fontconfig/cache
t=$(mktemp -d /run/f1old.XXXXXX); trap 'cd /; umount -q -l $fonts $caches $t; rm -rf "$t"' EXIT
mount -t tmpfs tmpfs "$t"; cd "$t"; mkdir img old empty person app app-own fresh
mount --bind $fonts img
export HOME=$t/home SOURCE_DATE_EPOCH; SOURCE_DATE_EPOCH=$(stat -c %Y /usr)
dates() { (cd "$1" && find . -type d -printf '%Ts %p\n' | sort -k2); }

# The older image's folders, their files links to this image's.
(cd img && find . -type d) | while read -r d; do mkdir -p "old/$d"; done
(cd img && find . ! -type d) | while read -r f; do ln -s "$t/img/$f" "old/$f"; done
python3 -I "$rule" --folders old > rule.log || exit 1
if [ "$(dates old)" = "$(dates img)" ]; then kind=content; else kind=fixed; fi
printf 'dates\t%s\n' $kind
set -- $(cd img && find . -mindepth 2 -name '*.[to]tf' ! -path './rouge/*' | sort | awk -F/ '!s[$2]++' | head -2)
[ $# = 2 ] || { echo "no two folders with fonts" >&2; exit 1; }
rm -rf old/rouge "old/$1"; ln -s "$t/img/$2" "old/${2%/*}/gone.ttf"
if [ $kind = content ]; then python3 -I "$rule" --folders old > rule.log
else (cd old && find . -type d -exec sh -c 'for d; do touch -r "$0/$d" "$d"; done' "$t/img" {} +); fi

cat > app.conf <<X
<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig><cachedir>/run/host/fonts-cache</cachedir>
<remap-dir as-path="$fonts">/run/host/fonts</remap-dir><cachedir prefix="xdg">fontconfig</cachedir></fontconfig>
X
# list WHO CACHES: every font file fontconfig finds. An app sees the image's
# fonts and caches where Flatpak shows them, and has a cache folder of its own
# (and img, where the older image's links lead).
list() {
  if [ "${1#app}" = "$1" ]; then XDG_CACHE_HOME=$t/$1 fc-list : file
  else
    bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /run --ro-bind img "$t/img" \
      --tmpfs $fonts --ro-bind $fonts /run/host/fonts \
      --ro-bind "$2" /run/host/fonts-cache --ro-bind "$t/app.conf" /run/app.conf --bind "$t/$1" /run/cache \
      --setenv XDG_CACHE_HOME /run/cache --setenv FONTCONFIG_FILE /run/app.conf fc-list : file
  fi | sed "s,/run/host/fonts,$fonts," | sort -u
}
mount -o bind,ro empty $caches; mount -o bind,ro old $fonts
for who in person app app-own; do
  list $who empty > /dev/null
  printf 'old\t%s\t%s\n' $who "$(find $who -type f -name '*cache-*' | wc -l)"
done
umount $fonts $caches
list fresh $caches > now
for who in person app app-own; do
  if [ $who = app-own ]; then list $who empty; else list $who $caches; fi > got
  printf 'old\t%s\t%s\t%s\t%s\n' $who "$(comm -12 now got | wc -l)" "$(comm -23 now got | wc -l)" "$(comm -13 now got | wc -l)"
done
