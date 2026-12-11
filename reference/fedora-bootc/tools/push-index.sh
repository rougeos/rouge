#!/usr/bin/env bash
# Combine per-architecture images already in the registry into one multi-arch
# index and push it. Used by CI only (gated, see .github/workflows/build.yml).
#
#   PUBLISH_IMAGE=... REGISTRY_USER=... REGISTRY_PASSWORD=... \
#     tools/push-index.sh TAG DIGEST [DIGEST...]
#
# Prints the pushed index digest on the last line.
set -euo pipefail
. "$(dirname "$0")/lib.sh"
tag="$1"; shift
: "${PUBLISH_IMAGE:?set PUBLISH_IMAGE}"
in_builder "$(uname -m)" bash -euo pipefail -c '
  registry="${PUBLISH_IMAGE%%/*}"
  printf "%s" "$REGISTRY_PASSWORD" | podman login --username "$REGISTRY_USER" --password-stdin "$registry" >/dev/null
  podman manifest rm rouge-index >/dev/null 2>&1 || true
  podman manifest create rouge-index >/dev/null
  for d in '"$*"'; do podman manifest add rouge-index "docker://$PUBLISH_IMAGE@$d" >/dev/null; done
  podman manifest push --all --digestfile /tmp/digest rouge-index "docker://$PUBLISH_IMAGE:'"$tag"'"
  cat /tmp/digest; echo
'
