#!/usr/bin/env bash
# The Fedora 44 machine the suites run in on GitHub Actions: a container on the runner, set up
# like the build machine the suites pass on locally (an OrbStack Fedora 44 machine with sway
# 1.11). One container per job, kept running between steps.
#
#   kit/tests/ci/box.sh start [--card] [--rust]   # start from the prepared image, or install (below)
#                                        # --card: with a card of the kernel's own making in it
#                                        # --roots: a second box, `kit-box-roots`, in which a process may
#                                        # make a user namespace (launch-roots.sh; runs on a hosted runner)
#   kit/tests/ci/box.sh run COMMAND...   # a bash command in kit/, as the user `ci`
#                                        # (KIT_IN_BOX=1: already inside, run it here)
#   kit/tests/ci/box.sh stop
#   kit/tests/ci/box.sh tag              # the prepared image's tag for this commit and machine
#   kit/tests/ci/box.sh image [--push]   # builds the prepared images (and pushes them, signed in)
#
# The prepared image (kit/docs/ci.md): ghcr.io/rougeos/rouge-kit-box:<hash>-<arch>[-rust], the
# pinned base (tests/ci/box-base) with what `setup-fedora.sh --install` puts there. <hash> is
# taken from its inputs (box-base, setup-fedora.sh, rust-toolchain.toml), so the image a commit
# needs is known from the commit alone. `start` uses it when it exists, and otherwise installs
# everything as before: a missing image (a branch that changed the set-up, a registry that does
# not answer) costs a minute, never a failed job. It prints `box=prepared` or `box=installed` to
# the step's outputs.
#
# The repository is mounted at /src and cargo's home at /cargo (CARGO_HOME_HOST on the runner,
# so the renderer's build can be carried from run to run). The user inside has the runner's
# uid, so files written in the checkout belong to the runner's user.
set -euo pipefail
name=${KIT_BOX_NAME:-kit-box}
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../.." && pwd)
registry=ghcr.io/rougeos/rouge-kit-box
base=$(grep -v '^#' "$here/box-base" | grep -m1 .)
case "$(uname -m)" in aarch64|arm64) arch=arm64 ;; *) arch=$(uname -m) ;; esac

tag() { # the inputs' hash and the architecture
  local h
  h=$(cat "$here/box-base" "$here/setup-fedora.sh" "$repo/kit/rust-toolchain.toml" | sha256sum | cut -c1-16)
  echo "$h-$arch"
}

pull() { # pull REF TRIES: each try stopped after 4 minutes
  local i
  for i in $(seq 1 "$2"); do
    timeout 240 docker pull -q "$1" >/dev/null && return 0
    echo "box: pulling $1 failed or ran past 4 minutes (try $i of $2)" >&2
    [ "$i" = "$2" ] || sleep 5
  done
  return 1
}

exists() { # exists REF: the registry has it (no login needed for a public package)
  timeout 30 docker manifest inspect "$1" >/dev/null 2>&1
}

output() { [ -n "${GITHUB_OUTPUT:-}" ] && echo "$1" >>"$GITHUB_OUTPUT"; return 0; }

case "${1:-}" in
start)
  shift
  card=()
  # What the launch checks that need a caller with a root of its own take (T2800; kit/docs/ci.md,
  # "The launch checks' own box"). Only on a GitHub runner, which is thrown away: the sysctl is the
  # host's.
  loose=()
  roots=
  if [ "${1:-}" = --roots ]; then
    shift
    [ -n "${GITHUB_ACTIONS:-}" ] || { echo "box.sh: --roots is for a GitHub runner only" >&2; exit 2; }
    name=kit-box-roots
    roots=1
    loose=(--security-opt seccomp=unconfined --security-opt apparmor=unconfined --security-opt systempaths=unconfined)
    sudo sysctl -q -w kernel.apparmor_restrict_unprivileged_userns=0
    # TEMPORARY (T2800): the flags one at a time.
    if [ -n "${KIT_ROOTS_FLAGS+x}" ]; then
      loose=(); off=1
      for f in $KIT_ROOTS_FLAGS; do
        case $f in
        seccomp) loose+=(--security-opt seccomp=unconfined) ;;
        apparmor) loose+=(--security-opt apparmor=unconfined) ;;
        systempaths) loose+=(--security-opt systempaths=unconfined) ;;
        sysctl) off=0 ;;
        esac
      done
      sudo sysctl -q -w kernel.apparmor_restrict_unprivileged_userns=$off
      echo "FLAGS: ${KIT_ROOTS_FLAGS:-none}; ${loose[*]-}; restrict_userns=$off"
    fi
  fi
  if [ "${1:-}" = --card ]; then
    shift
    # vgem: a graphics card with nothing behind it, whose buffers are as real as any driver's. For the
    # checks of what a web engine says of its pictures (crates/web/src/line/picture_tests.rs). Under a
    # name of ours, so that no renderer in the container takes it for a card. A machine that has none
    # to give starts without it: that check then fails and says why, and nothing else does.
    node=
    if sudo modprobe vgem; then
      for _ in $(seq 100); do # it is there a moment after its driver
        for c in /sys/class/drm/card*; do
          case "$(readlink -f "$c")" in */vgem/*) node="/dev/dri/${c##*/}" ;; esac
        done
        [ -n "$node" ] && [ -e "$node" ] && break
        sleep 0.1
      done
    fi
    # udev sets the node's mode a moment after the kernel made it: the last word is ours.
    if [ -e "$node" ] && sudo udevadm settle --timeout=30 && sudo chmod a+rw "$node"; then
      card=(--device "$node:/dev/kit-card")
    else
      echo "::warning::box: no virtual card (vgem) here: kit-web's check of a card's picture will fail"
    fi
  fi
  rust=; [ "${1:-}" = --rust ] && rust=-rust
  cargo_home=${CARGO_HOME_HOST:-${RUNNER_TEMP:-/tmp}/cargo}
  mkdir -p "$cargo_home"
  # The second box compiles nothing: it has the checkout and no cargo's home.
  mounts=(-v "$repo:/src")
  [ -n "$roots" ] || mounts+=(-v "$cargo_home:/cargo")
  t=$(date +%s)
  prepared=$registry:$(tag)$rust
  if [ -z "${KIT_BOX_IMAGE:-}" ] && exists "$prepared" && pull "$prepared" 2; then
    image=$prepared setup=(--user)
    echo "box: the prepared image $prepared, pulled in $(( $(date +%s) - t )) s ($(docker image inspect -f '{{.Size}}' "$image" | awk '{printf "%.0f MB", $1/1e6}'))"
  else
    [ -z "${KIT_BOX_IMAGE:-}" ] && echo "box: no prepared image $prepared (or it could not be pulled): installing, as without one"
    image=${KIT_BOX_IMAGE:-$base} setup=("$@")
    if ! pull "$image" 3; then
      # A pinned digest the registry no longer serves: the tag it was taken from, said loudly.
      [ "$image" = "$base" ] || exit 1
      image=${base%@*}
      echo "::warning::box: the pinned base $base could not be pulled; using $image (move the pin: tests/ci/box-base)"
      pull "$image" 3
    fi
  fi
  # --shm-size: the compositor and the apps share buffers through /dev/shm; Docker's 64 MB is
  # too small for a 1920x1080 output at scale 2. SYS_NICE: Fedora's sway binary carries that
  # file capability, and exec fails when the container's bounding set lacks it.
  docker run -d --name "$name" --shm-size=2g --cap-add SYS_NICE "${card[@]}" "${loose[@]}" \
    "${mounts[@]}" -w /src/kit "$image" sleep infinity >/dev/null
  docker exec -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" "$name" bash /src/kit/tests/ci/setup-fedora.sh "${setup[@]}"
  echo "box: ready in $(( $(date +%s) - t )) s"
  if [ "$image" = "$prepared" ]; then output box=prepared; else output box=installed; fi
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
tag)
  tag
  ;;
image)
  # The two prepared images for this machine's architecture: without Rust (the test jobs), and
  # with it on top (the build and unit-rust jobs), so the second adds one layer to the first. A tag
  # that exists is never pushed again. The repository is mounted read-only: the image holds
  # nothing of the checkout.
  push=; [ "${2:-}" = --push ] && push=1
  ref=$registry:$(tag)
  if [ -n "$push" ] && exists "$ref" && exists "$ref-rust"; then
    echo "box: $ref and $ref-rust exist already"; exit 0
  fi
  c=kit-box-image
  build() { # build FROM TO SETUP-ARGS...
    local from=$1 to=$2 t; shift 2; t=$(date +%s)
    docker rm -f "$c" >/dev/null 2>&1 || true
    docker run -d --name "$c" -v "$repo:/src:ro" -w /src/kit "$from" sleep infinity >/dev/null
    docker exec "$c" bash /src/kit/tests/ci/setup-fedora.sh "$@"
    docker commit --change 'CMD ["/bin/bash"]' \
      --change "LABEL org.opencontainers.image.source=https://github.com/rougeos/rouge" \
      --change 'LABEL org.opencontainers.image.description="The test container of the kit workflow, kit/docs/ci.md"' \
      --change "LABEL org.opencontainers.image.base.name=$base" \
      "$c" "$to" >/dev/null
    docker rm -f "$c" >/dev/null
    echo "box: built $to in $(( $(date +%s) - t )) s, $(docker image inspect -f '{{.Size}}' "$to" | awk '{printf "%.0f MB", $1/1e6}')"
  }
  pull "$base" 3
  build "$base" "$ref" --install
  build "$ref" "$ref-rust" --install --rust
  if [ -n "$push" ]; then
    for r in "$ref" "$ref-rust"; do
      if exists "$r"; then echo "box: $r exists already: not pushed"; continue; fi
      t=$(date +%s); docker push -q "$r" >/dev/null
      echo "box: pushed $r in $(( $(date +%s) - t )) s"
    done
  fi
  ;;
*) echo "usage: $0 start [--card] [--rust] | run COMMAND... | stop | tag | image [--push]" >&2; exit 2 ;;
esac
