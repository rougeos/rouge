#!/bin/bash
# T482, a trial that never lands. By root, from outside the job (box.sh): Flatpak and the portal's front end, and what
# the compositor's build links to. As in T1119's trial.
set -euo pipefail
arch=$(uname -m)
dnf -q -y install --setopt=install_weak_deps=False flatpak dbus-daemon dbus-tools fuse3 systemd \
  libseat-devel libinput-devel systemd-devel mesa-libgbm-devel libdrm-devel pixman-devel mesa-libEGL-devel \
  "https://kojipkgs.fedoraproject.org/packages/xdg-desktop-portal/1.22.1/1.fc44/$arch/xdg-desktop-portal-1.22.1-1.fc44.$arch.rpm" 2>&1 | tail -3 || echo "dnf: exit $?"
rpm -q flatpak xdg-desktop-portal libseat-devel || true
rm -rf /usr/share/xdg-desktop-portal
install -d -o ci /usr/share/xdg-desktop-portal /usr/share/xdg-desktop-portal/portals
install -d -m 700 -o ci /run/user /run/user/"$(id -u ci)"; chmod 755 /run/user; chown root /run/user
# The job's user has a service manager (manager.sh), which outlives this script.
setsid bash "$(dirname "$0")/manager.sh" </dev/null >/dev/null 2>&1 &
