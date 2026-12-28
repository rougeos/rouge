#!/usr/bin/env bash
# A kept app that keeps crashing, and `kit-react did-not-start` beside its next start, in real user
# units (kept-app.py; T714). On GitHub's runner, after the unit suite: the runner's own user manager
# (systemd 255) leaves a unit that waits for its restart to wait, where the image's (261) starts it at
# once when asked (from 257 on), so the manager here is that of the box's image, booted in a container
# of its own.
#
#   kit/tests/ci/kept-app.sh      # needs docker, the box started (box.sh), and the native module
#
# KEPT_FAULT=detached|norestart|nopress|nohelper puts a fault in, to see the check fail.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$(docker inspect -f '{{.Image}}' kit-box)
name=kit-kept
trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT
docker rm -f "$name" >/dev/null 2>&1 || true
docker run -d --name "$name" --privileged --cgroupns=private --network none --tmpfs /run --tmpfs /tmp \
  -e container=docker -v "$repo:/src:ro" "$image" /usr/lib/systemd/systemd >/dev/null

docker exec -i "$name" bash -euo pipefail <<'SETUP'
for _ in $(seq 300); do
  case "$(systemctl is-system-running 2>/dev/null || true)" in running|degraded) break ;; esac
  sleep 0.1
done
useradd -m -u 1000 kept
# The image's launcher script and the places it names: `did-not-start` runs as shipped.
mkdir -p /usr/lib/rouge/kit /usr/lib/rouge/apps/kept /usr/local/lib/kept
ln -s /opt/node/bin/node /usr/bin/node
ln -s /src/kit/packages/cli/node/cli.mjs /usr/lib/rouge/kit/kit-react.mjs
ln -s /src/kit/target/addon/kit_node_host.node /usr/lib/rouge/kit/kit_node_host.node
install -m 755 /src/os/files/kit-launcher/kit-react /usr/bin/kit-react
# The unit's launcher: the check's, so that `start` is a stand-in for the app, and `did-not-start` can
# be held (the gate) before it goes on to the shipped script and helper.
cat >/usr/local/lib/kept/launcher <<'LAUNCHER'
#!/bin/bash
dir=$XDG_RUNTIME_DIR/kept
[ "$1" != start ] || exec python3 /src/kit/tests/ci/kept-app.py stand-in
echo "${SERVICE_RESULT:-}:${EXIT_CODE:-}:${EXIT_STATUS:-}" >>"$dir/stops"
if [ -e "$dir/gate" ]; then
  touch "$dir/held"
  for _ in $(seq 80); do [ -e "$dir/gate" ] || break; sleep 0.05; done
fi
# The fault `detached`: the helper goes on by itself, a moment after the unit's stop.
if [ -e "$dir/detach" ]; then
  setsid bash -c 'sleep 0.3; exec /usr/bin/kit-react "$@"' kit-react "$@" </dev/null >/dev/null 2>&1 &
  exit 0
fi
exec /usr/bin/kit-react "$@"
LAUNCHER
chmod 755 /usr/local/lib/kept/launcher
# The unit and the bus's service file, as service-files.mjs writes them for a kept app.
cd /usr/lib/rouge/apps/kept
echo '{"name":"kept","kit":{"id":"com.example.Kept","name":"Kept","runsWithoutWindow":true}}' >package.json
node /src/kit/packages/cli/node/cli.mjs service-files --installed /usr/lib/rouge/apps/kept \
  --launcher /usr/local/lib/kept/launcher --out /tmp/kept >/dev/null
cp /tmp/kept/systemd/user/* /usr/lib/systemd/user/
cp /tmp/kept/dbus-1/services/* /usr/share/dbus-1/services/
# dbus-daemon, as the image has, not Fedora's dbus-broker.
ln -sf /usr/lib/systemd/user/dbus-daemon.service /etc/systemd/user/dbus.service
# The image has no pam_systemd, which would name the runtime folder to the user's manager.
mkdir -p /etc/systemd/system/user@1000.service.d
printf '[Service]\nEnvironment=XDG_RUNTIME_DIR=/run/user/1000\n' >/etc/systemd/system/user@1000.service.d/runtime.conf
systemctl daemon-reload
systemctl start user@1000.service
for _ in $(seq 100); do [ -S /run/user/1000/bus ] && break; sleep 0.1; done
SETUP

code=0
docker exec -u kept -e XDG_RUNTIME_DIR=/run/user/1000 -e DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
  -e KEPT_FAULT="${KEPT_FAULT:-}" "$name" timeout 150 python3 /src/kit/tests/ci/kept-app.py || code=$?
[ "$code" = 0 ] || docker exec "$name" bash -c 'journalctl --no-pager -n 120 _UID=1000' || true
exit "$code"
