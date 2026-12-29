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
# The job's user has a service manager of their own, for test/style.py (as in tests/ci/kept-app.sh).
u=$(id -u ci)
ln -sf /usr/lib/systemd/user/dbus-daemon.service /etc/systemd/user/dbus.service
mkdir -p "/etc/systemd/system/user@$u.service.d"
printf '[Service]\nEnvironment=XDG_RUNTIME_DIR=/run/user/%s\n' "$u" >"/etc/systemd/system/user@$u.service.d/runtime.conf"
systemctl daemon-reload; systemctl start "user@$u.service" || journalctl --no-pager -n 40 -u "user@$u.service"
for _ in $(seq 100); do [ -S "/run/user/$u/bus" ] && break; sleep 0.1; done
ls -la "/run/user/$u" | head -8
install -d -o ci /usr/share/icons/rouge-look
