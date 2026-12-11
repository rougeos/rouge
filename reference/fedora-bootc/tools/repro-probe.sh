#!/usr/bin/env bash
# Reproducibility probe: build the same source twice from scratch and compare.
#
#   tools/repro-probe.sh [--arch aarch64|x86_64] [--skip-build] [--no-diffoscope]
#
# 1. Two builds with --no-cache (tags probe-a and probe-b), the second one
#    started after the first has finished, so any wall-clock leak shows up.
# 2. Image level: config digest, layer diff IDs, and the manifest digest of
#    each image exported as an uncompressed OCI layout and as a gzip-
#    compressed OCI layout (what a registry push would produce).
# 3. File level: compare-layers.py lists every path whose bytes, metadata or
#    tar position differ; diffoci (pinned) gives an independent second view.
# 4. Byte level: diffoscope (pinned container) on every file whose bytes differ.
#
# Results go to build/probe-<arch>/; summary.txt is the headline. Exit status
# is 0 only if the two images are bit-for-bit identical.
set -euo pipefail
. "$(dirname "$0")/lib.sh"

arch="$(rpm_arch "$(uname -m)")"; skip_build=0; diffoscope=1
while [ $# -gt 0 ]; do
  case "$1" in
    --arch) arch="$(rpm_arch "$2")"; shift 2 ;;
    --skip-build) skip_build=1; shift ;;
    --no-diffoscope) diffoscope=0; shift ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done
out="$ROOT/build/probe-$arch"

# Freeze the inputs once, so a commit landing between the two builds cannot
# change SOURCE_DATE_EPOCH or the revision label of only one of them.
SOURCE_DATE_EPOCH="$(source_date_epoch)"; SOURCE_REVISION="$(source_revision)"
export SOURCE_DATE_EPOCH SOURCE_REVISION

if [ "$skip_build" = 0 ]; then
  rm -rf "$out"
  "$ROOT/tools/build.sh" --arch "$arch" --no-cache --tag probe-a
  "$ROOT/tools/build.sh" --arch "$arch" --no-cache --tag probe-b
fi
mkdir -p "$out"

status=0
in_builder "$arch" bash /src/tools/in-builder/compare-images.sh "$arch" "build/probe-$arch" || status=$?

# Byte-level view of every file whose content differs.
if [ "$diffoscope" = 1 ] && [ -d "$out/report/files/a" ]; then
  "$RUNTIME" run --rm --platform linux/amd64 \
    -v "$out/report/files:/files:ro" -v "$out:/out" "$DIFFOSCOPE_IMAGE" \
    --text /out/diffoscope.txt --max-report-size 20000000 /files/a /files/b || true
  echo "diffoscope report: $out/diffoscope.txt"
fi

echo
cat "$out/report/summary.txt" | head -20
exit "$status"
