#!/usr/bin/env bash
# Installs a step's own tools in its container (state-room.sh, disks-mounts.sh), and says how long it
# took. The limits are those of setup-fedora.sh: a mirror slower than 256 KB/s for 20 s is dropped for the
# next one, and an attempt that takes too long is stopped and made once more. How long an attempt may
# take is the caller's, so that two of them leave the check its time within the limit of its step in kit.yml.
#
#   bash tests/ci/install-tools.sh SECONDS PACKAGE...     # as root, in the container
set -euo pipefail
limit=$1; shift
opts=(-y -q --setopt=install_weak_deps=False --setopt=tsflags=nodocs --setopt=minrate=262144
  --setopt=timeout=20 --setopt=retries=5 --setopt=max_parallel_downloads=10)
if ! timeout "$limit" dnf "${opts[@]}" install "$@" >/dev/null; then
  echo "install-tools: the first attempt failed or ran past $limit s; once more"
  timeout "$limit" dnf "${opts[@]}" --refresh install "$@" >/dev/null || { echo "install-tools: $* could not be installed, in $SECONDS s"; exit 1; }
fi
echo "install-tools: $* in $SECONDS s"
