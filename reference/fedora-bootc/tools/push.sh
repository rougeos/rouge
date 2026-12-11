#!/usr/bin/env bash
# Push a locally built image to the registry. Used by CI only, and only when
# the repository variable ROUGE_IMAGE is set (see .github/workflows/build.yml).
#
#   PUBLISH_IMAGE=ghcr.io/OWNER/NAME REGISTRY_USER=... REGISTRY_PASSWORD=... \
#     tools/push.sh --arch aarch64|x86_64 --source-tag TAG --dest-tag TAG
#
# Prints the pushed manifest digest on the last line.
set -euo pipefail
. "$(dirname "$0")/lib.sh"
arch=; src=; dest=
while [ $# -gt 0 ]; do
  case "$1" in
    --arch) arch="$(rpm_arch "$2")"; shift 2 ;;
    --source-tag) src="$2"; shift 2 ;;
    --dest-tag) dest="$2"; shift 2 ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done
: "${PUBLISH_IMAGE:?set PUBLISH_IMAGE}" "${arch:?}" "${src:?}" "${dest:?}"
in_builder "$arch" bash -euo pipefail -c '
  registry="${PUBLISH_IMAGE%%/*}"
  printf "%s" "$REGISTRY_PASSWORD" | podman login --username "$REGISTRY_USER" --password-stdin "$registry" >/dev/null
  podman push --digestfile /tmp/digest "$IMAGE_NAME:'"$src"'" "docker://$PUBLISH_IMAGE:'"$dest"'"
  cat /tmp/digest; echo
'
