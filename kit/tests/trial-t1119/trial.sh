#!/bin/bash
# T1119's trial, never to land (`prepare` is root's, from outside: box.sh): what browsers and video players from the store send to keep the screen on, each in its
# real sandbox, with and without the portal and the older screen saver name.    trial.sh all   (as ci, in the job's container)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); arch=$(uname -m); W=/tmp/t1119
export APPS="${APPS:-org.mozilla.firefox org.chromium.Chromium org.gnome.Epiphany io.mpv.Mpv org.gnome.Showtime org.kde.haruna org.videolan.VLC}" MODES="${MODES:-today portal refuse both}"
step() { echo; echo "== $* ($(date +%T))"; }

prepare() {
  step "install"
  dnf -q -y install --setopt=install_weak_deps=False flatpak dbus-daemon dbus-tools fuse3 sway wtype grim python3-gobject-base pulseaudio pulseaudio-utils ffmpeg-free systemd \
    "https://kojipkgs.fedoraproject.org/packages/xdg-desktop-portal/1.22.1/1.fc44/$arch/xdg-desktop-portal-1.22.1-1.fc44.$arch.rpm" 2>&1 | tail -3 || echo "dnf: exit $?"
  rpm -q flatpak xdg-desktop-portal sway wtype grim pulseaudio ffmpeg-free || true
  rm -rf /usr/share/xdg-desktop-portal; install -d -o ci /usr/share/xdg-desktop-portal /usr/share/xdg-desktop-portal/portals $W
  install -d -m 700 -o ci /run/user /run/user/"$(id -u ci)"; chmod 755 /run/user; chown root /run/user
}

files() {
  step "the clips"; mkdir -p ~/clips; cp "$here"/*.html ~/clips/
  ffmpeg -loglevel error -y -f lavfi -i testsrc=size=640x360:rate=15 -f lavfi -i sine=frequency=440 -t 900 -c:v libvpx -deadline realtime -cpu-used 8 -b:v 150k -c:a libopus -b:a 32k ~/clips/clip.webm
  ffmpeg -loglevel error -y -i ~/clips/clip.webm -an -c copy ~/clips/silent.webm; ffmpeg -loglevel error -y -i ~/clips/clip.webm -vn -c copy ~/clips/sound.webm; ls -l ~/clips
  step "the store's apps"
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  for app in $APPS; do
    flatpak --user install -y --noninteractive flathub "$app" 2>&1 | tail -1
    flatpak --user override --filesystem="$HOME/clips:ro" "$app"
    flatpak --user info "$app" | grep -E "^ *(ID|Version|Runtime):"; flatpak --user info --show-permissions "$app" | grep -E "ScreenSaver|SessionManager|PowerManagement|^sockets" || true
  done
  df -h / | tail -1
}

case "$1" in
prepare) prepare ;;
all)
  rpm -q flatpak xdg-desktop-portal sway pulseaudio ffmpeg-free
  export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge
  export XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
  pulseaudio -n --daemonize --exit-idle-time=-1 --load=module-native-protocol-unix --load=module-null-sink || echo "sound: exit $?"
  dbus-run-session -- bash "$0" files
  for mode in $MODES; do timeout 1500 dbus-run-session -- python3 -B "$here/drive.py" "$mode" $APPS 2>&1 || echo "drive $mode: exit $?"; done ;;
files) files ;;
esac
