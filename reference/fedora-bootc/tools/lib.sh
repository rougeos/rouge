# shellcheck shell=bash disable=SC2034  # variables are used by the scripts that source this file
# Shared settings for the scripts in tools/. Source it; do not run it.
# Every tool image is pinned by digest. To update a pin, see
# specs/06-build-pipeline.md ("Updating pins").

# Repository root.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Container runtime on the host: docker (OrbStack on the Mac, GitHub runners)
# or podman. Override with CONTAINER_RUNTIME=podman.
RUNTIME="${CONTAINER_RUNTIME:-$(command -v docker >/dev/null 2>&1 && echo docker || echo podman)}"

# Builder: podman 6.2.1 (quay.io/podman/stable:v6.2.1-immutable), multi-arch index.
BUILDER_IMAGE="quay.io/podman/stable@sha256:1e0371fee6f525d3cc961036a1b5bfe664a2932218aebc461f8264004f7a6896"

# Fedora 45 userland for the lockfile tool (registry.fedoraproject.org/fedora:45, multi-arch index).
FEDORA_TOOL_IMAGE="registry.fedoraproject.org/fedora@sha256:781a22526f6639ccf964f54f4974e45f61354ac2d3840381fc00619984f620ce"

# rpm-lockfile-prototype v0.31.0, pinned by commit.
RPM_LOCKFILE_REF="f00029d350e0960f09764d9ba1687546cad64325"

# diffoci v0.2.0 release binaries, pinned by SHA-256.
DIFFOCI_VERSION="v0.2.0"
DIFFOCI_SHA256_arm64="fd2e25ed3ff2267a45656ba42753cfaa268016d4e7b480b00d01e10c1dc3e30b"
DIFFOCI_SHA256_amd64="0afca36a816e9c6615d36b15c589c0842d84b47d6fccb56d2fb30afbf1648e4a"

# diffoscope 338 (registry.salsa.debian.org/reproducible-builds/diffoscope:338).
# Published for amd64 only; runs under Rosetta or QEMU on arm64 hosts.
DIFFOSCOPE_IMAGE="registry.salsa.debian.org/reproducible-builds/diffoscope@sha256:833bc8842aebada7068de0c1e1ae7472b42b8bc998b277dbb400a42226444efc"

# Image name, local only until Q9 (registry name, repo visibility) is decided.
IMAGE_NAME="${IMAGE_NAME:-localhost/rouge-os}"

# The base image pin lives in os/Containerfile (ARG BASE_IMAGE); read it from there.
base_image() {
  sed -n 's/^ARG BASE_IMAGE=//p' "$ROOT/os/Containerfile"
}

# Map an architecture name to the OCI/Go and RPM spellings.
oci_arch() { case "$1" in aarch64|arm64) echo arm64 ;; x86_64|amd64) echo amd64 ;; *) echo "unknown arch $1" >&2; return 1 ;; esac; }
rpm_arch() { case "$1" in aarch64|arm64) echo aarch64 ;; x86_64|amd64) echo x86_64 ;; *) echo "unknown arch $1" >&2; return 1 ;; esac; }

# SOURCE_DATE_EPOCH: the commit time of HEAD. While the repository has no
# commits, a fixed value (2026-12-10T00:00:00Z) is used instead.
FALLBACK_SOURCE_DATE_EPOCH=1796860800
source_date_epoch() {
  if [ -n "${SOURCE_DATE_EPOCH:-}" ]; then echo "$SOURCE_DATE_EPOCH"; return; fi
  git -c safe.directory="$ROOT" -C "$ROOT" log -1 --format=%ct 2>/dev/null || echo "$FALLBACK_SOURCE_DATE_EPOCH"
}

# Run a command inside the pinned builder (privileged, for nested podman).
# Container storage lives in a named volume per architecture so it survives
# between runs; pass FRESH=1 to start from empty storage.
in_builder() {
  local arch="$1"; shift
  local vol
  vol="rouge-builder-$(oci_arch "$arch")"
  if [ "${FRESH:-0}" = 1 ]; then "$RUNTIME" volume rm -f "$vol" >/dev/null 2>&1 || true; fi
  "$RUNTIME" volume inspect "$vol" >/dev/null 2>&1 || "$RUNTIME" volume create "$vol" >/dev/null
  mkdir -p "$ROOT/build"
  "$RUNTIME" run --rm --privileged \
    -v "$vol:/var/lib/containers" \
    -v "$ROOT/tools/builder/storage.conf:/etc/containers/storage.rootful.conf.d/20-image_build.conf:ro" \
    -v "$ROOT/os:/src/os:ro" -v "$ROOT/tools:/src/tools:ro" -v "$ROOT/build:/src/build" -w /src \
    -e SOURCE_DATE_EPOCH="$(source_date_epoch)" -e SOURCE_REVISION="$(source_revision)" \
    -e IMAGE_NAME="$IMAGE_NAME" -e PUBLISH_IMAGE -e REGISTRY_USER -e REGISTRY_PASSWORD \
    -e DIFFOCI_VERSION="$DIFFOCI_VERSION" \
    -e DIFFOCI_SHA256_arm64="$DIFFOCI_SHA256_arm64" -e DIFFOCI_SHA256_amd64="$DIFFOCI_SHA256_amd64" ${RPM_MIRROR:+-e RPM_MIRROR="$RPM_MIRROR"} \
    "$BUILDER_IMAGE" "$@"
}

# Source revision for the image label: the commit, or "uncommitted".
source_revision() {
  if [ -n "${SOURCE_REVISION:-}" ]; then echo "$SOURCE_REVISION"; return; fi
  local rev; rev="$(git -c safe.directory="$ROOT" -C "$ROOT" rev-parse HEAD 2>/dev/null)" || rev=uncommitted
  if [ "$rev" != uncommitted ] && [ -n "$(git -c safe.directory="$ROOT" -C "$ROOT" status --porcelain 2>/dev/null)" ]; then rev="$rev-dirty"; fi
  echo "$rev"
}
