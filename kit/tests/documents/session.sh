#!/usr/bin/env bash
# Inside the container, on a session bus of its own: the install, and the opens under each entry.
set -euo pipefail
here=$(pwd)
app=org.example.Viewer
export XDG_DATA_DIRS="$HOME/.local/share/flatpak/exports/share:/usr/share"
work=$HOME/documents-check
rm -rf "$work" && mkdir -p "$work"
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user -y --noninteractive flathub org.freedesktop.Platform//24.08 >"$work/runtime.log" 2>&1 || { tail -20 "$work/runtime.log"; exit 1; }

d=$work/build
flatpak build-init "$d" $app org.freedesktop.Platform org.freedesktop.Platform 24.08
install -Dm755 "$here/app.sh" "$d/files/bin/viewer"
mkdir -p "$d/files/share/applications"
printf '[Desktop Entry]\nType=Application\nName=Viewer\nExec=viewer %%U\nMimeType=image/png;inode/directory;\n' >"$d/files/share/applications/$app.desktop"
flatpak build-finish "$d" --command=viewer >/dev/null
flatpak build-export "$work/repo" "$d" >/dev/null
flatpak remote-add --user --no-gpg-verify local "$work/repo"
flatpak install --user -y --noninteractive local $app >/dev/null
entry=$HOME/.local/share/flatpak/exports/share/applications/$app.desktop
installed=$(cat "$entry")

# entry_with LINE CODE: the app's entry that the opener reads, written here with the line or without, for
# one file a start (%f) or all in one (%U). The command and the marks are those that Flatpak wrote.
entry_with() {
  local text=$installed
  [ "$2" = %U ] || text=${text/@@u %U @@/@@ %f @@}
  rm -f "$entry"
  printf '%s\n%s\n' "$text" "$1" >"$entry"
  echo "== the entry"
  grep -E '^(Exec|X-)' "$entry"
}

node "$here/check.mjs" prepare
entry_with "" %U
node "$here/check.mjs" saves
entry_with X-Rouge-OpensReadOnly=true %U
node "$here/check.mjs" shows several
entry_with X-Rouge-OpensReadOnly=true %f
node "$here/check.mjs" shows single
echo "== what the portal does with a right that an app has"
python3 -I "$here/older.py" "$app" "$HOME/documents-check/files/older.png"
