#!/usr/bin/env bash
# In a disposable privileged Fedora container: the real front end and real Flatpak over a stand-in
# backend. Does a namespace of ours, and the signal of its change, reach an app in and out of a sandbox?
set -uo pipefail
t=$(cd "$(dirname "$0")" && pwd)
dnf -y -q --setopt=install_weak_deps=False install xdg-desktop-portal flatpak dbus-daemon glib2 python3-gobject >/dev/null || exit 1
rpm -q xdg-desktop-portal flatpak
flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo || exit 1
flatpak install -y --noninteractive flathub org.freedesktop.Platform//25.08 >/dev/null || exit 1
export XDG_RUNTIME_DIR=/tmp/run XDG_CURRENT_DESKTOP=Rouge XDG_DESKTOP_PORTAL_DIR=/tmp/portals GSETTINGS_BACKEND=memory GIO_USE_VFS=local
mkdir -p $XDG_RUNTIME_DIR $XDG_DESKTOP_PORTAL_DIR /srv/share /tmp/doc/by-app/org.freedesktop.Platform; chmod 700 $XDG_RUNTIME_DIR
printf '[portal]\nDBusName=org.freedesktop.impl.portal.desktop.rouge\nUseIn=rouge\nInterfaces=org.freedesktop.impl.portal.Settings;\n' > $XDG_DESKTOP_PORTAL_DIR/rouge.portal
export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus
export DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS
dbus-daemon --session --address=$DBUS_SESSION_BUS_ADDRESS --fork
cp $t/ask.sh /srv/share/
round() { # round NAME DEFAULT-BACKEND COMMAND...
  echo; echo "######## $1"
  printf '[preferred]\ndefault=none\norg.freedesktop.impl.portal.Settings=%s\n' "$2" > $XDG_DESKTOP_PORTAL_DIR/rouge-portals.conf
  shift 2
  python3 $t/backend.py > /tmp/backend.log 2>&1 & backend=$!
  until grep -q ready /tmp/backend.log; do kill -0 $backend || { cat /tmp/backend.log; exit 1; }; sleep 0.1; done
  /usr/libexec/xdg-desktop-portal > /tmp/front.log 2>&1 & front=$!
  timeout 30 gdbus wait --session org.freedesktop.portal.Desktop || { echo "no front end"; cat /tmp/front.log; exit 1; }
  rm -f /srv/share/listening
  timeout 60 "$@" /srv/share/ask.sh /srv/share > /tmp/ask.log 2>&1 & ask=$!
  i=0; until [ -f /srv/share/listening ] || [ $i -ge 300 ]; do i=$((i+1)); sleep 0.1; done
  gdbus call --session --dest org.freedesktop.impl.portal.desktop.rouge --object-path /org/freedesktop/portal/desktop --method com.rougeos.Trial.Flip >/dev/null
  wait $ask; echo "ask ended: $?"
  cat /tmp/ask.log
  kill $front $backend; wait $front $backend 2>/dev/null
}
box="flatpak run --filesystem=/srv/share --command=sh org.freedesktop.Platform//25.08"
round "outside a sandbox" rouge sh
round "in a Flatpak sandbox" rouge $box
round "control: the front end not given our backend, in the sandbox" none $box
echo; echo "DONE"
