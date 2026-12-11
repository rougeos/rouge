#!/usr/bin/env bash
# Stretch goal: turn the aarch64 DEBUG image into a qcow2 disk with
# bootc-image-builder and boot it headless under QEMU (software emulation,
# no KVM) inside an OrbStack Linux machine, watching the serial console until
# the system reaches multi-user.target.
#
#   tools/boot-test.sh [--machine NAME] [--skip-build] [--timeout SECONDS]
#
# Needs an OrbStack machine with podman, qemu-system-aarch64 and edk2-aarch64:
#   orbctl create fedora:44 rouge-vm
#   orbctl run -m rouge-vm -u root dnf install -y podman qemu-system-aarch64-core edk2-aarch64 qemu-img
# macOS only (uses orbctl); the image itself is built by tools/build.sh.
set -euo pipefail
. "$(dirname "$0")/lib.sh"
machine=rouge-vm; skip_build=0; timeout=3600
while [ $# -gt 0 ]; do
  case "$1" in
    --machine) machine="$2"; shift 2 ;;
    --skip-build) skip_build=1; shift ;;
    --timeout) timeout="$2"; shift 2 ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done

if [ "$skip_build" = 0 ]; then
  "$ROOT/tools/build.sh" --arch aarch64 --debug
fi
# Hand the image to the machine's podman as an OCI archive.
in_builder aarch64 bash -c \
  'rm -f /src/build/aarch64-debug.oci.tar; podman save --format oci-archive -o /src/build/aarch64-debug.oci.tar "$IMAGE_NAME:aarch64-debug"'
orbctl run -m "$machine" -u root bash "$ROOT/tools/in-vm/boot-test.sh" \
  "$ROOT/build/aarch64-debug.oci.tar" "$IMAGE_NAME:aarch64-debug" "$timeout" "$ROOT/build/boot-aarch64"
