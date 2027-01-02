#!/usr/bin/env bash
# `LiveDb.openState` on a really full btrfs volume (packages/live-query/trial/full-volume.mjs; T2063),
# and a database that two processes share on a full ext4 and a full btrfs one
# (packages/live-query/trial/shared-full.mjs; T3106).
# On GitHub's runner, after the unit suite: mounting takes root and the loop devices, which the
# suites' container has not, so one of its own image is started with them.
#
#   kit/tests/ci/state-room.sh      # needs docker and the box started (box.sh), and the native module
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$("$repo/kit/tests/ci/box-image.sh")
exec docker run --rm --privileged -v /dev:/dev -v "$repo:/src" -w /src/kit \
  -e KIT_ADDON=/src/kit/target/addon/kit_node_host.node -e KIT_STATE_FAULT="${KIT_STATE_FAULT:-}" "$image" bash -lc '
    # One at a time: `command -v` of several succeeds with any one of them.
    for c in mkfs.btrfs mkfs.ext4 btrfs chattr lsattr dmsetup losetup; do
      command -v $c >/dev/null || { bash tests/ci/install-tools.sh 150 btrfs-progs e2fsprogs device-mapper util-linux || exit 1; break; }
    done
    failed=0
    node packages/live-query/trial/full-volume.mjs || failed=1
    node packages/live-query/trial/shared-full.mjs || failed=1
    exit $failed'
