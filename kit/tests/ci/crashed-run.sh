#!/usr/bin/env bash
# A crashed run in real user units (packages/react/test/crashed-run.units.mjs; T2075). On GitHub's
# runner itself, after the unit-rust suite, which has installed the packages: the runner's user has a service
# manager once it lingers, and the suites' container has none.
#
#   kit/tests/ci/crashed-run.sh    # needs sudo, systemd and the packages installed
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
export XDG_RUNTIME_DIR=/run/user/$(id -u)
sudo loginctl enable-linger "$(id -un)"
for _ in $(seq 100); do [ -S "$XDG_RUNTIME_DIR/bus" ] && break; sleep 0.1; done
export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus
node=$(command -v node)
# The launcher's Node is a later one than the runner's default may be.
if ! "$node" -e 'process.exit(Number(process.versions.node.split(".")[0]) < 22 ? 1 : 0)'; then
  node=$(ls -d /opt/hostedtoolcache/node/2[2-9]*/*/bin/node | sort -V | tail -1)
fi
"$node" "$kit/packages/react/test/crashed-run.units.mjs"
