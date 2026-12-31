#!/usr/bin/env bash
# Inside the container, on a session bus of its own: the two installs and the opens between them.
set -euo pipefail
here=$(pwd)
app=org.example.Viewer
export XDG_DATA_DIRS="$HOME/.local/share/flatpak/exports/share:/usr/share"
work=$HOME/documents-check
rm -rf "$work" && mkdir -p "$work"
builds=0
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user -y --noninteractive flathub org.freedesktop.Platform//24.08 >"$work/runtime.log" 2>&1 || { tail -20 "$work/runtime.log"; exit 1; }

# build WORD CODE: the app, with that line in its entry or without, exported and installed or updated.
build() {
  builds=$((builds + 1))
  # A repository and a remote of its own each time: what a remote had is cached.
  local d=$work/build-$builds repo=$work/repo-$builds
  flatpak build-init "$d" $app org.freedesktop.Platform org.freedesktop.Platform 24.08
  install -Dm755 "$here/app.sh" "$d/files/bin/viewer"
  mkdir -p "$d/files/share/applications"
  printf '[Desktop Entry]\nType=Application\nName=Viewer\nExec=viewer %s\nMimeType=image/png;inode/directory;\n%s\n' "$2" "$1" >"$d/files/share/applications/$app.desktop"
  flatpak build-finish "$d" --command=viewer >/dev/null
  flatpak build-export "$repo" "$d" >/dev/null
  echo "== the exported entry"
  grep -E '^(Exec|X-)' "$d/export/share/applications/$app.desktop"
  flatpak remote-add --user --no-gpg-verify "local$builds" "$repo"
  # Over the installed one, whose data and documents stay: an update of an app.
  flatpak install --user -y --noninteractive --reinstall "local$builds" $app >/dev/null
  local entry=$HOME/.local/share/flatpak/exports/share/applications/$app.desktop
  echo "== the installed entry"
  grep -E '^(Exec|X-)' "$entry"
  # Flatpak keeps the line, and the one that is installed is the one that was just built.
  [ "$(grep -c '^X-Rouge-OpensReadOnly=true' "$entry")" = "$([ -n "$1" ] && echo 1 || echo 0)" ] || { echo "FAIL: the installed entry is not the one built"; exit 1; }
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
