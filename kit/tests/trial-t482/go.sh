#!/bin/bash
# T482, a trial that never lands: real apps from Flathub under our compositor, with our portal. From kit/, as the job's user.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/tmp/t482; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_CONFIG_HOME=$HOME/config LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo
export XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
step() { echo; echo "== $* ($(date -u +%T))"; }
if [ "${1:-}" = in ]; then
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  base=$(flatpak --user remote-ls flathub --all --columns=ref 2>/dev/null | grep -E "riverbankcomputing.PyQt.BaseApp/$(uname -m)/6\.[0-9]+$" | sort -V | tail -1); echo "$base" >"$O/pyqt"
  for app in $(python3 -B "$here/survey.py" names) $base; do
    flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "not installed: $app: $(tail -1 "$O/install.log")"; continue; }
    flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo
  done
  # As the image's global override (os/files/flatpak-ceiling/ceiling): the two style files, and nothing more.
  flatpak --user override --filesystem=xdg-config/gtk-4.0/gtk.css:ro --filesystem=xdg-config/gtk-3.0/gtk.css:ro
  for part in ${PARTS:-today start qt}; do
    step "part $part"; timeout 1100 python3 -u -B "$here/survey.py" "$part" 2>&1 | grep -vE "^dbus-daemon|WARNING \*\*|^$"; echo "PART $part: exit ${PIPESTATUS[0]}"
  done
  exit 0
fi
for need in flatpak dbus-run-session dbus-monitor fc-cache cargo; do command -v $need >/dev/null || { echo "BROKEN: missing $need"; exit 9; }; done
python3 -c "import PIL, gi" || { echo "BROKEN: a Python module is missing"; exit 9; }
[ -w /usr/share/xdg-desktop-portal/portals ] && [ -w "$XDG_RUNTIME_DIR" ] || { echo "BROKEN: folders are not writable"; exit 9; }
step "build"
(cd /src/desktop/compositor && cargo build -q --locked --profile checked --features test-hooks --bins) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -60; echo "BROKEN: the compositor does not compile"; exit 9; }
(cd /src/desktop/portal && cargo build -q --locked --profile checked) >"$O/build.log" 2>&1 || { grep -E "^error" -A 12 "$O/build.log" | head -60; echo "BROKEN: the portal does not compile"; exit 9; }
step "fonts"
cd /src/kit; mkdir -p "$O/pull" ~/.local/share/fonts/rouge ~/.local/share/dbus-1/services "$XDG_CONFIG_HOME/desktop"
python3 tests/ci/image_fonts.py pull "$O/pull" 2>&1 | tail -1; python3 tests/ci/image_fonts.py unpack "$O/pull" 2>&1 | tail -1
cp -r target/image-fonts/root/usr/share/fonts/. ~/.local/share/fonts/; cp fonts/files/*.ttf ~/.local/share/fonts/rouge/; fc-cache -f
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=%s\n' "$O/backend" >~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
dbus-run-session -- bash "$0" in >"$O/out.log" 2>&1; cat "$O/out.log" | cut -c1-1500
# It ran whole, or it says so.
bad=0; for part in ${PARTS:-today start qt}; do grep -q "^PART $part: exit 0" "$O/out.log" && grep -q "^WHOLE $part: [1-9]" "$O/out.log" || { echo "NOT WHOLE: $part"; bad=1; }; done
ls "$KIT_JOB_FILES" | wc -l; echo "ENDED bad=$bad"; exit $bad
