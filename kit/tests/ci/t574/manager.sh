#!/usr/bin/env bash
# T574, a trial on this branch only: a user manager with its own bus for the user of a container
# that systemd did not start, in the group a sign-in would give it. Run as that user, with sudo.
set -euo pipefail
u=$(id -u) g=$(id -g) root=/sys/fs/cgroup
[ -e /usr/lib/systemd/systemd ] && [ -e /usr/lib/systemd/user/graphical-session.target ] && [ -e /usr/lib/systemd/user/dbus.socket ] \
  || sudo dnf -y -q --setopt=install_weak_deps=False install systemd dbus-daemon dbus-common >/dev/null
# The bus as the manager's unit, whichever of the two is installed.
mkdir -p "$HOME/.config/systemd/user"
for b in dbus-broker dbus-daemon; do
  [ -e "/usr/lib/systemd/user/$b.service" ] && { ln -sfn "/usr/lib/systemd/user/$b.service" "$HOME/.config/systemd/user/dbus.service"; echo "the bus: $b"; break; }
done
sudo mkdir -p /run/systemd/system "/run/user/$u"; sudo chown "$u:$g" "/run/user/$u"; sudo chmod 700 "/run/user/$u"
# No process may stay in a group whose children have controllers.
sudo mkdir -p "$root/rest"
for p in $(cat "$root/cgroup.procs"); do echo "$p" | sudo tee "$root/rest/cgroup.procs" >/dev/null 2>&1 || true; done
at=$root/user.slice/user-$u.slice/user@$u.service
sudo mkdir -p "$at"
for d in "$root" "$root/user.slice" "$root/user.slice/user-$u.slice"; do echo "+memory +pids" | sudo tee "$d/cgroup.subtree_control" >/dev/null; done
sudo chown -R "$u:$g" "$at"
exec sudo bash -c "echo \$\$ > '$at/cgroup.procs'; exec setpriv --reuid=$u --regid=$g --init-groups \
  env -i HOME='$HOME' USER='$(id -un)' LOGNAME='$(id -un)' SHELL=/bin/bash LANG=C.UTF-8 PATH='$PATH' XDG_RUNTIME_DIR=/run/user/$u \
  /usr/lib/systemd/systemd --user --log-target=console --log-level=info"
