#!/usr/bin/env bash
# A trial, never lands (T1922). What the packages' room goes to: run from kit/ in a hosted job.
set -euo pipefail
here=$PWD/trial-t1922; T=$(git rev-parse --show-toplevel)
"$here/setup.sh" >/dev/null
cd "$T/build/t1922/rpms"
echo "######## I. Files of 100 KB and more, and the sums"
for p in fcitx5 fcitx5-libs fcitx5-data fcitx5-hangul fcitx5-chinese-addons fcitx5-chinese-addons-data fcitx5-chewing libime libime-data libhangul libchewing opencc marisa; do
  f=$(ls "$p"-[0-9]*.rpm) || { echo "BROKEN: no package $p"; exit 9; }
  rpm -qp --qf "[$p|%{FILESIZES}|%{FILENAMES}\n]" "$f" 2>/dev/null
done >"$T/build/t1922/files.txt"
sort -t'|' -k1,1 -k2,2nr "$T/build/t1922/files.txt" | awk -F'|' '$2 >= 100000 {printf "   %-28s %9d  %s\n", $1, $2, $3}'
awk -F'|' '
  {all += $2; own[$1] += $2}
  $3 ~ /\/icons\// {k["icons"] += $2}
  $3 ~ /\/locale\// {k["translations"] += $2}
  $3 ~ /\/fcitx5\/(themes|emoji|spell|unicode|quickphrase.d|data)\// {k["themes, emoji, spelling, names of characters"] += $2}
  $3 ~ /\/(doc|licenses|man|include|cmake|pkgconfig)\// {k["documents and files for builders"] += $2}
  $3 ~ /\.predict$/ {k["statistics for guessing the next word"] += $2}
  $3 ~ /\/libime\/(sc|extb)\.dict$/ {k["pinyin word lists"] += $2}
  $3 ~ /\/libime\/zh_CN\.lm$/ {k["pinyin statistics"] += $2}
  $3 ~ /\/(libime|table)\/.*\.(main\.dict)$/ {k["tables (Cangjie, Wubi and others)"] += $2}
  END {for (p in own) printf "   package %-28s %9d\n", p, own[p]; for (n in k) printf "   of all: %-46s %9d\n", n, k[n]; printf "END: %d files, %d bytes\n", NR, all; exit NR ? 0 : 9}' "$T/build/t1922/files.txt"
