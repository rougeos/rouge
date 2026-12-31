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

arch=$(uname -m)
repo=$(cd "$here/../../.." && pwd)
made=$repo/kit/tests/run/documents-app
rm -rf "$made" && mkdir -p "$made"
entry=$HOME/.local/share/flatpak/exports/share/applications/$app.desktop

# The framework's extension, which the package names: nothing of the framework but its start, which is
# the viewer's program here.
extension=org.example.Platform.Kit
printf '{ "extension": "%s", "branch": "1", "platform": "24.08", "directory": "lib/kit", "libraries": "lib", "start": "bin/kit-run", "app_branch": "stable" }\n' $extension >"$made/framework.json"
e=$work/extension
install -Dm755 "$here/app.sh" "$e/files/bin/kit-run"
printf '[Runtime]\nname=%s\n\n[ExtensionOf]\nref=runtime/org.freedesktop.Platform/%s/24.08\n' $extension "$arch" >"$e/metadata"
flatpak build-export --runtime --files=files --arch="$arch" "$work/repo-extension" "$e" 1 >/dev/null
flatpak remote-add --user --no-gpg-verify extension "$work/repo-extension"
flatpak install --user -y --noninteractive extension $extension//1 >/dev/null

# The app, as the template has it, with the kinds that it opens.
(cd "$repo/kit" && node --input-type=module -e 'import { createApp } from "./packages/cli/node/create.mjs"; createApp({ folder: process.argv[1], id: process.argv[2], name: "Viewer" });' "$made/app" $app)

# build READ_ONLY: the app declared as only showing files, or not, packaged by `kit-react package` and
# installed by Flatpak over the one before. Nothing of the package or of the installed entry is changed.
builds=0
build() {
  builds=$((builds + 1))
  (cd "$made/app" && node -e 'const fs = require("fs"); const pkg = JSON.parse(fs.readFileSync("package.json")); Object.assign(pkg.kit, { opens: ["image/png", "inode/directory"], opensReadOnly: process.argv[1] === "true" }); fs.writeFileSync("package.json", JSON.stringify(pkg, null, 2));' "$1")
  (cd "$made/app" && node "$repo/kit/packages/cli/node/cli.mjs" package --framework "$made/framework.json" --arch "$arch" --out "$made/package-$builds")
  # A repository and a remote of its own each time: what a remote had is cached.
  flatpak build-export --arch="$arch" "$work/repo-$builds" "$made/package-$builds" stable >/dev/null
  flatpak remote-add --user --no-gpg-verify "local$builds" "$work/repo-$builds"
  # Over the installed one, whose data and documents stay: an update of an app.
  flatpak install --user -y --noninteractive --reinstall "local$builds" $app >/dev/null
  echo "== the installed entry, and what the package says of the app"
  grep -E '^(Exec|X-)' "$entry"
  grep -E '^(tags|command)=' "$made/package-$builds/metadata"
}

node "$here/check.mjs" prepare
build false
node "$here/check.mjs" saves
build true
# What the opener reads: the tag, which Flatpak wrote, and no line of ours, which it drops.
grep -qx 'X-Flatpak-Tags=opens-read-only;' "$entry" || echo "NOTE: the installed entry has no tag"
node "$here/check.mjs" shows several
node "$here/check.mjs" shows single
echo "== what the portal does with a right that an app has"
python3 -I "$here/older.py" "$app" "$HOME/documents-check/files/older.png"
