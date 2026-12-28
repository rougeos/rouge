#!/usr/bin/env bash
# `LiveDb.openState` on a really full btrfs volume (packages/live-query/trial/full-volume.mjs; T2063).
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
    for c in mkfs.btrfs btrfs chattr lsattr dmsetup losetup; do
      command -v $c >/dev/null && continue
      # The limits of setup-fedora.sh: a mirror slower than 256 KB/s for 20 s is dropped for the next one,
      # and an attempt that takes too long is stopped and made once more. Two of them leave the check its
      # time within the limit of its step in kit.yml.
      opts=(-y -q --setopt=install_weak_deps=False --setopt=tsflags=nodocs --setopt=minrate=262144
        --setopt=timeout=20 --setopt=retries=5 --setopt=max_parallel_downloads=10)
      tools=(btrfs-progs e2fsprogs device-mapper util-linux)
      timeout 150 dnf "${opts[@]}" install "${tools[@]}" >/dev/null ||
        { echo "state-room: the first install failed or ran past 150 s; once more"
          timeout 150 dnf "${opts[@]}" --refresh install "${tools[@]}" >/dev/null; } ||
        { echo "state-room: its tools could not be installed, in $SECONDS s"; exit 1; }
      echo "state-room: its tools were installed in $SECONDS s"
      break
    done
    exec node packages/live-query/trial/full-volume.mjs'
