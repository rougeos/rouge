#!/usr/bin/env bash
# Inside the container, on a session bus of its own: the two installs and the opens between them.
set -euo pipefail
here=$(pwd)
app=org.example.Viewer
export XDG_DATA_DIRS="$HOME/.local/share/flatpak/exports/share:/usr/share"
work=$HOME/documents-check
rm -rf "$work" && mkdir -p "$work/repo"
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user -y --noninteractive flathub org.freedesktop.Platform//24.08 >"$work/runtime.log" 2>&1 || { tail -20 "$work/runtime.log"; exit 1; }

# build WORD CODE: the app, with that line in its entry or without, exported and installed or updated.
build() {
  local d=$work/build-$RANDOM
  flatpak build-init "$d" $app org.freedesktop.Platform org.freedesktop.Platform 24.08
  install -Dm755 "$here/app.sh" "$d/files/bin/viewer"
  mkdir -p "$d/files/share/applications"
  printf '[Desktop Entry]\nType=Application\nName=Viewer\nExec=viewer %s\nMimeType=image/png;inode/directory;\n%s\n' "$2" "$1" >"$d/files/share/applications/$app.desktop"
  flatpak build-finish "$d" --command=viewer >/dev/null
  flatpak build-export "$work/repo" "$d" >/dev/null
  if flatpak info --user $app >/dev/null 2>&1; then
    flatpak update --user -y --noninteractive $app >/dev/null
  else
    flatpak remote-add --user --no-gpg-verify local "$work/repo"
    flatpak install --user -y --noninteractive local $app >/dev/null
  fi
  echo "== the installed entry"
  grep -E '^(Exec|X-)' "$HOME/.local/share/flatpak/exports/share/applications/$app.desktop"
}

node "$here/check.mjs" prepare
build "" %U
node "$here/check.mjs" saves
build "X-Rouge-OpensReadOnly=true" %U
node "$here/check.mjs" shows several
build "X-Rouge-OpensReadOnly=true" %f
node "$here/check.mjs" shows single
echo "== what the portal does with a right that an app has"
python3 -I "$here/older.py" "$app" "$HOME/documents-check/files/older.png"
