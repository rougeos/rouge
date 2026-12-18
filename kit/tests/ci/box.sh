#!/usr/bin/env bash
# The Fedora 44 machine the suites run in on GitHub Actions: a container on the runner, set up
# like the build machine the suites pass on locally (an OrbStack Fedora 44 machine with sway
# 1.11). One container per job, kept running between steps.
#
#   kit/tests/ci/box.sh start [--rust]   # pull, start, install (tests/ci/setup-fedora.sh)
#   kit/tests/ci/box.sh run COMMAND...   # a bash command in kit/, as the user `ci`
#                                        # (KIT_IN_BOX=1: already inside, run it here)
#   kit/tests/ci/box.sh stop
#
# The repository is mounted at /src and cargo's home at /cargo (CARGO_HOME_HOST on the runner,
# so the renderer's build can be carried from run to run). The user inside has the runner's
# uid, so files written in the checkout belong to the runner's user.
set -euo pipefail
name=kit-box
image=${KIT_BOX_IMAGE:-registry.fedoraproject.org/fedora:44}
repo=$(cd "$(dirname "$0")/../../.." && pwd)
case "${1:-}" in
start)
  shift
  cargo_home=${CARGO_HOME_HOST:-${RUNNER_TEMP:-/tmp}/cargo}
  mkdir -p "$cargo_home"
  docker pull -q "$image"
  # --shm-size: the compositor and the apps share buffers through /dev/shm; Docker's 64 MB is
  # too small for a 1920x1080 output at scale 2. SYS_NICE: Fedora's sway binary carries that
  # file capability, and exec fails when the container's bounding set lacks it.
  docker run -d --name "$name" --shm-size=2g --cap-add SYS_NICE \
    -v "$repo:/src" -v "$cargo_home:/cargo" -w /src/kit "$image" sleep infinity >/dev/null
  docker exec -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" "$name" bash /src/kit/tests/ci/setup-fedora.sh "$@"
  ;;
run)
  shift
  # Already inside such a machine (the remote build machine runs a whole suite inside one
  # container; kit/docs/remote.md): the command runs here, as the current user.
  if [ -n "${KIT_IN_BOX:-}" ]; then
    cd "$repo/kit" && exec bash -lc "set -eo pipefail; $*"
  fi
  env=()
  for v in GITHUB_ACTIONS CI TASK_TOOL KIT_SCROLL_TRACE CARGO_BUILD_JOBS; do
    [ -n "${!v:-}" ] && env+=(-e "$v=${!v}")
  done
  exec docker exec "${env[@]}" -u ci -w /src/kit "$name" bash -lc "set -eo pipefail; $*"
  ;;
stop)
  docker rm -f "$name" >/dev/null 2>&1 || true
  ;;
*) echo "usage: $0 start [--rust] | run COMMAND... | stop" >&2; exit 2 ;;
esac
