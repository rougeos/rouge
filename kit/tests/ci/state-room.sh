#!/usr/bin/env bash
# `LiveDb.openState` on a really full btrfs volume (packages/live-query/trial/full-volume.mjs; T2063).
# On GitHub's runner, after the unit suite: mounting takes root and the loop devices, which the
# suites' container has not, so one of its own image is started with them.
#
#   kit/tests/ci/state-room.sh      # needs docker and the box started (box.sh), and the native module
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$(docker inspect -f '{{.Image}}' kit-box)
exec docker run --rm --privileged -v /dev:/dev -v "$repo:/src" -w /src/kit \
  -e KIT_ADDON=/src/kit/target/addon/kit_node_host.node -e KIT_STATE_FAULT="${KIT_STATE_FAULT:-}" "$image" bash -lc '
    # One at a time: `command -v` of several succeeds with any one of them.
    for c in mkfs.btrfs btrfs chattr lsattr dmsetup losetup; do
      command -v $c >/dev/null || { dnf install -y -q btrfs-progs e2fsprogs device-mapper util-linux >/dev/null; break; }
    done
    code=0
    timeout 600 node packages/live-query/trial/full-volume.mjs || code=$?
    # TEMPORARY: each rule'"'"'s fault put back.
    for f in no-keep no-room no-cap shared-index cow; do
      echo "=== fault $f"; KIT_STATE_FAULT=$f timeout 600 node packages/live-query/trial/full-volume.mjs || echo "=== fault $f: exit $?"
    done
    exit $code'
