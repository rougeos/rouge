#!/bin/bash
# T1844, never to land: the check of GTK 3's lists, seen red and green; many kinds of lists with each wording of the rule; real apps.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/src/build/t1844; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
at() { echo; echo "=== $1 ($(date -u +%T))"; }; P=/src/desktop/portal; S=$P/src/bin/rouge-gtk-style.rs
if [ "${1:-}" != in ]; then
  uname -m; rpm -q gtk3
  (bash "$here/prep.sh" >"$O/prep.log" 2>&1 || true; . /src/build/t378/env.sh || exit 1; export RUSTFLAGS="-L $R/usr/lib64"; echo "$R/usr/lib64" >"$O/lib"
   cd /src/desktop/compositor && cargo build --locked --release --bins 2>&1 | tail -1)
  cd $P; cargo build --locked --profile checked 2>&1 | tail -1
  at "values, measured by the check"; bash "$here/values.sh"
  mkdir -p ~/.local/share/fonts ~/.local/share/applications; cp /src/kit/fonts/files/*.ttf ~/.local/share/fonts/; fc-cache -f
  for n in Notes Letters; do printf '[Desktop Entry]\nType=Application\nName=%s\nExec=true %%f\nIcon=accessories-text-editor\nMimeType=text/plain;\n' $n >~/.local/share/applications/org.example.$n.desktop; done; update-desktop-database ~/.local/share/applications 2>/dev/null
  mkdir -p ~/.local/share/dbus-1/services ~/config/desktop
  printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=/bin/sh -c "exec /src/desktop/portal/target/checked/rouge-portal --folder %s 2>>%s"\n' "$HOME/config/desktop" "$O/service.log" >~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
  cp /src/desktop/portal/units/rouge.portal /usr/share/xdg-desktop-portal/portals/; cp /src/desktop/portal/units/rouge-portals.conf /usr/share/xdg-desktop-portal/
  dbus-run-session -- bash "$here/lists.sh" in "$@"; exit
fi
quiet() { grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"; }
at "kinds of lists"; timeout 400 python3 -u -B "$here/cases.py" 2>&1 | quiet
if [ "${2:-}" = apps ]; then
  at "real apps"; flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  for app in org.tenacityaudio.Tenacity org.gimp.GIMP org.inkscape.Inkscape; do
    flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "not installed: $app: $(tail -1 "$O/install.log")"; continue; }
    flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo
  done
  timeout 900 python3 -u -B "$here/cases.py" apps 2>&1 | quiet
fi
at end
