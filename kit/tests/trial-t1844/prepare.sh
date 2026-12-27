#!/bin/bash
# T1844's trial, never to land: its packages and folders, by root from outside the job (box.sh; T655).
set -euo pipefail
dnf -q -y install --setopt=install_weak_deps=False flatpak dbus-daemon dbus-tools fuse3 python3-gobject gobject-introspection cairo-gobject gtk3 python3-wxpython4 xdg-desktop-portal xorg-x11-server-Xvfb xorg-x11-xauth adwaita-icon-theme python3-cairo 2>&1 | tail -3 || echo "dnf: exit $?"
rpm -q flatpak xdg-desktop-portal python3-wxpython4 wxGTK || true
rm -rf /usr/share/xdg-desktop-portal; install -d -o ci /usr/share/xdg-desktop-portal /usr/share/xdg-desktop-portal/portals
install -d -m 700 -o ci /run/user /run/user/"$(id -u ci)"; chmod 755 /run/user; chown root /run/user
