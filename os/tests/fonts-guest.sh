#!/bin/bash
# Inside the TEST image, as root (integrity test F1, task T373): what
# fontconfig gives in the booted image. Every fontconfig call runs with a
# fresh, empty HOME and cache folder of its own, as a person's first program
# would, so that a font cache it had to build is seen (it would write it
# there) and no cache left by an earlier call hides one.
#
#   fonts-guest.sh QUERIES
#
# QUERIES holds fc-match patterns, one a line. Prints, tab-separated:
#   match   QUERY   FAMILY   what fc-match wrote on stderr (empty when clean)
#   conf    a line of fc-conflist ("+ FILE: description" when read)
#   link    where /etc/fonts/conf.d/52-rouge-fonts.conf leads (empty if nowhere)
#   cache   the files a program's first fontconfig call wrote (0 when every
#           cache in the image was valid), and FC_DEBUG's rebuilt folders
#   cache   versions: the cache versions the image has files or links for
#   journal_lines, journal  how many of this boot's journal lines name
#           fontconfig, then the first 20 of them
#   stderr  what fc-conflist and fc-list wrote on stderr
#   file    the name and sha256 of each of the desktop's font files
#   drawn   a font that Pango's own program drew three words in system-ui
#           with, Latin, Thai and Korean: its name, the sha256 of its file
#   drawn   picture, the picture's bytes, what the program said
#   semibold  how many sans families have a SemiBold file (T374), how many of
#           them fc-match answers with that file at 600, and the ones not
#   emoji   the file and fontversion fc-match gives for emoji, the file's sha256
set -u
fresh() { t=$(mktemp -d /run/f1.XXXXXX); export HOME=$t XDG_CACHE_HOME=$t/cache XDG_CONFIG_HOME=$t/config XDG_DATA_HOME=$t/data; }
tabs() { tr '\n\t' '  ' | sed 's/ *$//'; }

# The cache first, before any other call: a first call must build nothing.
fresh
FC_DEBUG=16 fc-list > "$t.debug" 2>&1
printf 'cache\twritten\t%s\n' "$(find "$t" -type f | wc -l)"
printf 'cache\trebuilt\t%s\n' "$(grep -o 'FcDirCacheWriteDir dir "[^"]*"' "$t.debug" | sed 's/.*dir //' | tabs)"
printf 'cache\tversions\t%s\n' "$(ls /usr/lib/fontconfig/cache | sed -n 's/.*\.cache-//p' | sort -u | tabs)"
rm -rf "$t" "$t.debug"

while IFS= read -r q; do
  [ -n "$q" ] || continue
  fresh
  fam=$(fc-match -f '%{family[0]}' "$q" 2> "$t.err")
  printf 'match\t%s\t%s\t%s\n' "$q" "$fam" "$(tabs < "$t.err")"
  rm -rf "$t" "$t.err"
done < "$1"

fresh
fc-conflist 2> "$t.err" | sed 's/^/conf\t/'
printf 'stderr\tfc-conflist\t%s\n' "$(tabs < "$t.err")"
fc-list : family > /dev/null 2> "$t.err"
printf 'stderr\tfc-list\t%s\n' "$(tabs < "$t.err")"
rm -rf "$t" "$t.err"
printf 'link\t%s\n' "$(readlink -e /etc/fonts/conf.d/52-rouge-fonts.conf)"

fresh
printf 'Rouge \340\270\201\340\270\262 \355\225\234\352\270\200\n' > "$t.txt"
pango-view -q --font='system-ui 20' --output="$t.png" --serialize-to="$t.json" "$t.txt" 2> "$t.err"
printf 'drawn\tpicture\t%s\t%s\n' "$(stat -c %s "$t.png")" "$(tabs < "$t.err")"
sed -n '/"output"/,$ s/.*"\(description\|checksum\)" : "\([^"]*\)".*/\2/p' "$t.json" | paste - - | sed 's/^/drawn\t/'
rm -rf "$t" "$t".*
(cd /usr/share/fonts/rouge && sha256sum *.ttf) | awk '{ print "file\t" $2 "\t" $1 }'

# fontconfig's 180 is CSS 600. Without the file of that weight it gives Bold.
fresh
have=0; given=0; not=
for f in /usr/share/fonts/noto/Noto*-SemiBold.ttf; do
  [ -f "$f" ] || continue
  have=$((have + 1))
  # The family's own name: a file can name itself something else (T2942).
  family=$(fc-scan -f '%{family[0]}' "${f%-SemiBold.ttf}-Regular.ttf")
  if [ "$(fc-match -f '%{file}' "$family:weight=180")" = "$f" ]; then given=$((given + 1)); else not="$not ${f##*/}"; fi
done
printf 'semibold\t%s\t%s\t%s\n' "$have" "$given" "$not"
rm -rf "$t"

fresh
e=$(fc-match -f '%{file}' emoji)
printf 'emoji\t%s\t%s\t%s\n' "$e" "$(fc-match -f '%{fontversion}' emoji)" "$(sha256sum "$e" | cut -c1-64)"
rm -rf "$t"

j=$(journalctl -b --no-pager -o cat | grep -i 'fontconfig')
printf 'journal_lines\t%s\n' "$(printf '%s' "$j" | grep -c .)"
printf '%s\n' "$j" | grep . | head -20 | sed 's/^/journal\t/'
true
