#!/bin/bash
# T3178, a trial that never lands. By root, from box.sh.
set -euo pipefail
dnf -q -y install --setopt=install_weak_deps=False --setopt=tsflags=nodocs \
  libseat-devel libinput-devel systemd-devel mesa-libgbm-devel libdrm-devel pixman-devel mesa-libEGL-devel libxcb-devel xcb-util-cursor-devel \
  gtk3 gtk4 libadwaita python3-gobject gsettings-desktop-schemas adwaita-icon-theme adwaita-cursor-theme \
  nautilus gnome-text-editor gnome-calculator meld gtk3-devel gtk4-devel-tools libadwaita-demo foot 2>&1 | tail -3 || echo "dnf: exit $?"
rm -f /usr/share/dbus-1/services/org.freedesktop.portal.Desktop.service
