#!/usr/bin/env bash
# Move the base image pin in os/Containerfile to the current digest of a tag.
#
#   tools/update-base.sh [TAG]        TAG defaults to 45 (the Fedora release)
#
# Resolves quay.io/fedora/fedora-bootc:TAG to the digest of its multi-arch
# index, rewrites ARG BASE_IMAGE, and regenerates the RPM lock against it.
# Review and commit the Containerfile and os/rpms.lock.yaml together.
set -euo pipefail
. "$(dirname "$0")/lib.sh"
tag="${1:-45}"
repo=quay.io/fedora/fedora-bootc

raw="$("$RUNTIME" run --rm "$BUILDER_IMAGE" \
  bash -c "dnf -q install -y skopeo >/dev/null 2>&1; skopeo inspect --raw docker://$repo:$tag")"
digest="sha256:$(printf '%s' "$raw" | sha256sum | cut -d' ' -f1)"
version="$("$RUNTIME" run --rm "$BUILDER_IMAGE" bash -c \
  "dnf -q install -y skopeo >/dev/null 2>&1; skopeo inspect --override-arch arm64 docker://$repo@$digest" \
  | python3 -c 'import json,sys;print(json.load(sys.stdin)["Labels"].get("org.opencontainers.image.version",""))')"
echo "$repo:$tag -> $digest ($version)"

sed -i.bak \
  -e "s|^ARG BASE_IMAGE=.*|ARG BASE_IMAGE=$repo@$digest|" \
  -e "s|^# Base: quay.io/fedora/fedora-bootc:.*|# Base: $repo:$tag ($version), pinned by the digest|" \
  "$ROOT/os/Containerfile"
rm -f "$ROOT/os/Containerfile.bak"
"$ROOT/tools/lock-rpms.sh"
