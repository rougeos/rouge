#!/usr/bin/env bash
# On a GitHub-hosted runner, before the build: frees disk and adds a large swap file on it, so
# that one compile of the renderer's main crate (about 14 GB at its peak) fits on a standard
# runner (16 GB). Run on the runner itself, not in the container.
#   kit/tests/ci/host-prepare.sh [swap GB, default 24]
# The freeing follows os/tools/ci-prepare (which takes its list of directories from the idea of
# ublue-os/remove-unwanted-software): the same preinstalled toolchains, removed in parallel.
set -euo pipefail
swap_gb=${1:-24}
avail_gb() { df -BG --output=avail / | tail -1 | tr -dc 0-9; }
echo "::group::Disk and memory before"; df -h /; free -m; swapon --show || true; echo "::endgroup::"
echo "free_before_gb=$(avail_gb)"
printf '%s\n' /usr/local/lib/android /usr/share/dotnet /opt/ghc /usr/local/.ghcup \
  /opt/hostedtoolcache /usr/local/share/boost /usr/share/swift /usr/local/julia* \
  /opt/microsoft /opt/google /usr/lib/jvm /usr/share/miniconda /usr/lib/llvm-* \
  /opt/az /opt/pipx | sudo xargs -P4 -n1 rm -rf 2>/dev/null || true
echo "free_after_gb=$(avail_gb)"
# The runner's own swap (4 GB on x86_64, none on arm64) is replaced by one large file.
sudo swapoff -a || true
sudo rm -f /mnt/swapfile /swapfile
sudo fallocate -l "${swap_gb}G" /swapfile
sudo chmod 600 /swapfile
sudo mkswap /swapfile >/dev/null
sudo swapon /swapfile
echo "::group::Disk and memory after"; df -h /; free -m; swapon --show; nproc; echo "::endgroup::"
