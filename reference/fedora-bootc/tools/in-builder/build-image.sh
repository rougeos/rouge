#!/usr/bin/env bash
# Runs INSIDE the builder container (see tools/lib.sh: in_builder).
#   build-image.sh ARCH TARGET TAG [--no-cache]
# Builds os/Containerfile with the reproducibility flags and writes a short
# summary to build/<TAG>.build.txt.
set -euo pipefail
arch="$1" target="$2" tag="$3"; shift 3
case "$arch" in aarch64) platform=linux/arm64 ;; x86_64) platform=linux/amd64 ;; esac
sde="${SOURCE_DATE_EPOCH:?}"
image="$IMAGE_NAME:$tag"

start=$(date +%s)
# --source-date-epoch: image config and history timestamps = SDE; also exported
#   to RUN steps as the SOURCE_DATE_EPOCH build argument.
# --rewrite-timestamp: clamp every file mtime in the new layers to <= SDE.
# --identity-label=false: drop the io.buildah.version label.
# --pull=missing: the base is pinned by digest, so a cached copy is identical.
podman build \
  --platform "$platform" \
  --target "$target" \
  --source-date-epoch "$sde" \
  --rewrite-timestamp \
  --identity-label=false \
  --build-arg SOURCE_DATE_EPOCH="$sde" \
  ${RPM_MIRROR:+--build-arg RPM_MIRROR="$RPM_MIRROR"} \
  --label org.opencontainers.image.revision="${SOURCE_REVISION:-uncommitted}" \
  --pull=missing \
  "$@" \
  -t "$image" \
  -f /src/os/Containerfile /src/os
end=$(date +%s)

id="$(podman image inspect --format '{{.Id}}' "$image")"
size="$(podman image inspect --format '{{.Size}}' "$image")"
{
  echo "image: $image"
  echo "target: $target"
  echo "platform: $platform"
  echo "source_date_epoch: $sde"
  echo "revision: ${SOURCE_REVISION:-uncommitted}"
  echo "config_digest (image ID): sha256:$id"
  echo "uncompressed_size_bytes: $size"
  echo "build_seconds: $((end - start))"
  echo "layers (diff IDs):"
  podman image inspect --format '{{range .RootFS.Layers}}  {{.}}{{"\n"}}{{end}}' "$image"
} | tee "/src/build/$tag.build.txt"
