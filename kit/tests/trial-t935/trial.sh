#!/bin/bash
# T935's trial, never to land: what a person sees at Open and Save in store apps, in a real Flatpak,
# with the portal files as they are installed today, and with the file dialogs named in them.
#   trial.sh all      (as ci, in the job's container)
#   trial.sh endings  what becomes of a file that gedit saves: a clean exit, and a forced stop
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../.." && pwd); arch=$(uname -m); W=/tmp/t935
export APPS="${APPS:-org.gnome.TextEditor org.gnome.gedit org.kde.kwrite}"
step() { echo; echo "== $* ($(date +%T))"; }

prepare() {
  step "install"
  dnf -q -y install --setopt=install_weak_deps=False flatpak dbus-daemon dbus-tools fuse3 sway wtype grim python3-gobject-base \
    "https://kojipkgs.fedoraproject.org/packages/xdg-desktop-portal/1.22.1/1.fc44/$arch/xdg-desktop-portal-1.22.1-1.fc44.$arch.rpm" >/dev/null 2>&1 || echo "dnf: exit $?"
  rpm -q flatpak xdg-desktop-portal sway wtype grim; ls /usr/share/xdg-desktop-portal /usr/share/xdg-desktop-portal/portals
  # The front end's folder holds our two files alone, and the driver changes them.
  rm -rf /usr/share/xdg-desktop-portal; install -d -o ci /usr/share/xdg-desktop-portal /usr/share/xdg-desktop-portal/portals
  printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rouge\nExec=%s/rouge-portal\n' $W > /usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rouge.service
  install -d -o ci $W; ls -l /dev/fuse
}

files() {
  step "our service"; (cd "$root/desktop/portal" && CARGO_TARGET_DIR=$W/target cargo build --locked --profile checked 2>&1 | tail -1 && cp $W/target/checked/rouge-portal $W/)
  step "the input tool"; (cd "$root/kit" && CARGO_TARGET_DIR=$W/target cargo build --release -p vinput 2>&1 | tail -1 && cp $W/target/release/vinput $W/)
  step "the store's apps"
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  for app in $APPS; do
    flatpak --user install -y --noninteractive flathub "$app" 2>&1 | tail -1
    # What the image's ceiling does not give.
    flatpak --user override --nofilesystem=host --nofilesystem=home --nofilesystem=xdg-run/gvfsd --nofilesystem=xdg-run/gvfs --env=GSK_RENDERER=cairo "$app"
    flatpak --user info "$app" | grep -E "^ *(Version|Runtime):"
  done
}

case "$1" in
prepare) prepare ;;
all|endings)
  sudo bash "$0" prepare
  sudo install -d -m 700 -o ci /run/user/"$(id -u)"; export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge
  export XDG_DATA_DIRS=$HOME/.local/share/flatpak/exports/share:/usr/local/share:/usr/share
  dbus-run-session -- bash "$0" files
  for mode in today named; do dbus-run-session -- python3 -B "$here/drive.py" $mode $([ "$1" = endings ] && echo --endings) $APPS 2>&1 || echo "drive $mode: exit $?"; done ;;
files) files ;;
esac
