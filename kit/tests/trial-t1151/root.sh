set -eu
dnf install -y -q libseat-devel systemd-devel libinput-devel mesa-libgbm-devel libdrm-devel libxkbcommon-devel pixman-devel systemd-pam dbus-broker >/tmp/dnf.log 2>&1 || { tail /tmp/dnf.log; exit 1; }
id ci >/dev/null 2>&1 || useradd -u 1001 -m ci
chown -R ci: /src
mkdir -p /usr/share/applications /usr/lib/rouge /usr/libexec/rouge-dev /usr/share/rouge/dev/tasks-sample /etc/systemd/user
chown -R ci: /usr/lib/rouge
touch /usr/share/applications/com.rougeos.TaskManager.desktop
install -m755 os/files/kit-play/rouge-dev-app /usr/libexec/rouge-dev/
cp tools/tasks/fixture/*.md /usr/share/rouge/dev/tasks-sample/
cp os/files/kit-play/rouge-dev-apps.service /etc/systemd/user/
printf '#!/bin/sh\nexec /usr/bin/node /src/kit/packages/cli/node/cli.mjs "$@"\n' > /usr/bin/kit-react
chmod 755 /usr/bin/kit-react
ln -sf /opt/node/bin/node /usr/bin/node
# The second way: a unit of the app's own name, as an app's D-Bus service is.
cat > /etc/systemd/user/app-com.rougeos.Tasks.service <<U
[Service]
Slice=app.slice
Environment=TASKS_DIR=/usr/share/rouge/dev/tasks-sample
ExecStart=/usr/bin/kit-react start --app /usr/lib/rouge/apps/tasks
U
loginctl enable-linger ci
uid=$(id -u ci)
for _ in $(seq 30); do [ -S /run/user/$uid/bus ] && break; sleep 1; done
runuser -u ci -- env XDG_RUNTIME_DIR=/run/user/$uid DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus OLD="$OLD" bash -l kit/tests/trial-t1151/user.sh
