#!/usr/bin/env bash
# Runs INSIDE the builder container (see tools/repro-probe.sh).
#   compare-images.sh ARCH OUT_DIR     (OUT_DIR relative to /src)
# Compares $IMAGE_NAME:probe-a with $IMAGE_NAME:probe-b.
set -euo pipefail
arch="$1"; out="/src/$2"
a="$IMAGE_NAME:probe-a"; b="$IMAGE_NAME:probe-b"
work=/var/lib/containers/probe-work   # inside the storage volume: large, not on the bind mount
rm -rf "$work"; mkdir -p "$work" "$out"

# Image level.
for side in a b; do
  img="$IMAGE_NAME:probe-$side"
  podman save --format oci-dir --uncompressed -o "$work/$side-raw" "$img" >/dev/null
  podman push --quiet --format oci --compression-format gzip --force-compression \
    "$img" "oci:$work/$side-gzip:latest" >/dev/null
done
gz_a="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["manifests"][0]["digest"])' "$work/a-gzip/index.json")"
gz_b="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["manifests"][0]["digest"])' "$work/b-gzip/index.json")"

# File and byte level (our comparator).
status=0
python3 /src/tools/in-builder/compare-layers.py "$work/a-raw" "$work/b-raw" "$out/report" >/dev/null || status=$?
{
  echo "manifest digest (gzip OCI layout, as pushed): A $gz_a"
  echo "                                              B $gz_b"
  cat "$out/report/summary.txt"
} > "$out/report/summary.new" && mv "$out/report/summary.new" "$out/report/summary.txt"
[ "$gz_a" = "$gz_b" ] || status=1

# Independent second view: diffoci (pinned binary, checksum verified).
goarch=$(case "$arch" in aarch64) echo arm64 ;; x86_64) echo amd64 ;; esac)
want_var="DIFFOCI_SHA256_$(uname -m | sed 's/aarch64/arm64/; s/x86_64/amd64/')"
host_goarch="$(uname -m | sed 's/aarch64/arm64/; s/x86_64/amd64/')"
curl -fsSL -o "$work/diffoci" \
  "https://github.com/reproducible-containers/diffoci/releases/download/$DIFFOCI_VERSION/diffoci-$DIFFOCI_VERSION.linux-$host_goarch"
echo "${!want_var}  $work/diffoci" | sha256sum -c --quiet
chmod +x "$work/diffoci"
"$work/diffoci" diff --platform "linux/$goarch" "podman://$a" "podman://$b" \
  > "$out/diffoci.txt" 2>&1 || true
"$work/diffoci" diff --semantic --platform "linux/$goarch" "podman://$a" "podman://$b" \
  > "$out/diffoci-semantic.txt" 2>&1 || true

rm -rf "$work"
exit "$status"
