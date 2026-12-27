#!/bin/bash
# T2091, never to land: apps of GTK 3 from Flathub, what the compositor takes them for.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/src/build/t1844; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
if [ "${1:-}" != in ]; then
  (bash "$here/prep.sh" >"$O/prep.log" 2>&1 || true; . /src/build/t378/env.sh || exit 1; export RUSTFLAGS="-L $R/usr/lib64"; echo "$R/usr/lib64" >"$O/lib"
   cd /src/desktop/compositor && cargo build --locked --release --bins 2>&1 | tail -1)
  (cd /src/desktop/portal && cargo build --locked --profile checked 2>&1 | tail -1)
  mkdir -p ~/.local/share/fonts ~/.local/share/dbus-1/services ~/config/desktop; cp /src/kit/fonts/files/*.ttf ~/.local/share/fonts/; fc-cache -f
  printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=/bin/sh -c "exec /src/desktop/portal/target/checked/rouge-portal --folder %s 2>>%s"\n' "$HOME/config/desktop" "$O/service.log" >~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
  cp /src/desktop/portal/units/rouge.portal /usr/share/xdg-desktop-portal/portals/; cp /src/desktop/portal/units/rouge-portals.conf /usr/share/xdg-desktop-portal/
  dbus-run-session -- bash "$here/survey.sh" in "$@"; exit
fi
shift; command -v readelf >/dev/null || echo "no readelf"
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
there=()
for app in "$@"; do
  flatpak --user install -y --noninteractive flathub "$app" >"$O/install.log" 2>&1 || { echo "not installed: $app: $(tail -1 "$O/install.log")"; continue; }
  flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):" | tr -s ' ' | tr '\n' ' '; echo; there+=("$app")
done
df -h / | tail -1
timeout 1500 python3 -u -B "$here/survey.py" "${there[@]}" 2>&1 | grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"
