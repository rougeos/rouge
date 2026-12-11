#!/usr/bin/env bash
# Build the OS image for one architecture inside the pinned podman builder.
#
#   tools/build.sh [--arch aarch64|x86_64] [--debug] [--no-cache] [--tag TAG]
#
# --arch defaults to the host's architecture; the other one runs emulated
# (Rosetta under OrbStack, QEMU elsewhere). --debug builds the "debug" stage
# (serial-console root login), never published. The image stays in the
# builder's storage volume (rouge-builder-<arch>); tools/export.sh or the
# probe can take it from there.
set -euo pipefail
. "$(dirname "$0")/lib.sh"

arch="$(rpm_arch "$(uname -m)")"; target=product; nocache=; tag=
while [ $# -gt 0 ]; do
  case "$1" in
    --arch) arch="$(rpm_arch "$2")"; shift 2 ;;
    --debug) target=debug; shift ;;
    --no-cache) nocache=--no-cache; shift ;;
    --tag) tag="$2"; shift 2 ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done
if [ -z "$tag" ]; then tag="$arch"; [ "$target" = debug ] && tag="$arch-debug"; fi

in_builder "$arch" bash /src/tools/in-builder/build-image.sh "$arch" "$target" "$tag" $nocache
