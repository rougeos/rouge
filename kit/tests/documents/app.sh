#!/bin/bash
# The viewer's program: what it can do with each thing it is given, a line a thing, in its own data
# folder. It stands where the framework's start does (kit-run, in a stand-in of the framework's
# extension), so that the package is kit-react's to the byte. Its words: the app's folder, `--files`
# when something is opened, and what is opened.
shift
[ "${1:-}" != --files ] || shift
report=${XDG_DATA_HOME:?}/report
for given; do
  path=$given
  case "$path" in file://*) path=${path#file://}; path=$(printf '%b' "${path//%/\\x}") ;; esac
  name=$(basename "$path")
  echo "$path" >>"$XDG_DATA_HOME/paths"
  if [ -d "$path" ]; then
    read=$(cat "$path/inside" 2>/dev/null)
    write=no; { echo changed >"$path/inside"; } 2>/dev/null && write=yes
    make=no; { echo new >"$path/new"; } 2>/dev/null && make=yes
    remove=no; rm "$path/inside" 2>/dev/null && remove=yes
    echo "$name read=$read write=$write make=$make remove=$remove" >>"$report"
    continue
  fi
  read=$(cat "$path" 2>/dev/null)
  write=no; { echo changed >"$path"; } 2>/dev/null && write=yes
  # The one that is given to save first is only saved: its document has to stay.
  if [ "$name" = older.png ]; then
    echo "$name read=$read write=$write" >>"$report"
    continue
  fi
  truncate=no; truncate -s 0 "$path" 2>/dev/null && truncate=yes
  replace=no; { echo other >"$(dirname "$path")/.new"; } 2>/dev/null && mv "$(dirname "$path")/.new" "$path" 2>/dev/null && replace=yes
  remove=no; rm "$path" 2>/dev/null && remove=yes
  echo "$name read=$read write=$write truncate=$truncate replace=$replace remove=$remove" >>"$report"
done
# Every path of older.png that it has ever had, and whether it can write there now.
sort -u "$XDG_DATA_HOME/paths" | grep '/older\.png$' | while read -r path; do
  again=no; { echo again >>"$path"; } 2>/dev/null && again=yes
  echo "$path write=$again" >>"$XDG_DATA_HOME/older"
done
echo done >>"$report"
