#!/usr/bin/env bash
# On a GitHub-hosted runner, before the build: frees disk if it is short and adds a large swap
# file, so that the renderer's compile fits on a standard runner (16 GB) even if it grows: it
# measured 5.5 GB for its largest process and 7 GB for the whole runner on 2026-12-17, against
# about 14 GB on the local build machine. Run on the runner itself, not in the container.
#   kit/tests/ci/host-prepare.sh [swap GB, default 24]
# The freeing follows os/tools/ci-prepare (which takes its list of directories from the idea of
# ublue-os/remove-unwanted-software): the same preinstalled toolchains, removed in parallel.
set -euo pipefail
swap_gb=${1:-24}
avail_gb() { df -BG --output=avail / | tail -1 | tr -dc 0-9; }
echo "::group::Disk and memory before"; df -h /; free -m; swapon --show || true; echo "::endgroup::"
echo "free_before_gb=$(avail_gb)"
# The build needs under 10 GB of disk and the runners have about 90 (x86_64) and 105 (arm64)
# free, so the freeing (about 30 s) runs only when a runner image comes with less.
if [ "$(avail_gb)" -lt "${MIN_FREE_GB:-40}" ]; then
printf '%s\n' /usr/local/lib/android /usr/share/dotnet /opt/ghc /usr/local/.ghcup \
  /opt/hostedtoolcache /usr/local/share/boost /usr/share/swift /usr/local/julia* \
  /opt/microsoft /opt/google /usr/lib/jvm /usr/share/miniconda /usr/lib/llvm-* \
  /opt/az /opt/pipx | sudo xargs -P4 -n1 rm -rf 2>/dev/null || true
echo "free_after_gb=$(avail_gb)"
fi
# The runner's own swap (4 GB on x86_64, none on arm64) is replaced by one large file.
sudo swapoff -a || true
sudo rm -f /mnt/swapfile /swapfile
sudo fallocate -l "${swap_gb}G" /swapfile
sudo chmod 600 /swapfile
sudo mkswap /swapfile >/dev/null
sudo swapon /swapfile
echo "::group::Disk and memory after"; df -h /; free -m; swapon --show; nproc; echo "::endgroup::"
