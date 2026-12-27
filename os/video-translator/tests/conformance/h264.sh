#!/bin/sh
# Fetches the public H.264 conformance films that h264.tsv lists, and holds each against its
# checksum: tests/conformance/h264.sh FOLDER [RESULT]
# FOLDER is where they go, outside the repository: a film is never kept in it. With RESULT, only
# the films with that result are fetched (passes, fails, refused, untried). Some 4 GB in all.
set -eu
list=$(cd "$(dirname "$0")" && pwd)/h264.tsv
mkdir -p "${1:?a folder for the films}"
into=$(cd "$1" && pwd)
repository=$(git -C "$(dirname "$list")" rev-parse --show-toplevel)
case "$into/" in
"$repository"/build/*) ;;
"$repository"/*) echo "the films do not go into the repository" >&2; exit 1 ;;
esac

sum() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

from=https://www.itu.int/wftp3/av-arch/jvt-site/draft_conformance
tab=$(printf '\t')
grep -v '^#' "$list" | {
    failed=0
    while IFS=$tab read -r folder file digest stream profile colour size scan result why; do
        [ -z "${2:-}" ] || [ "$result" = "$2" ] || continue
        to=$into/$folder.$file
        if [ ! -f "$to" ]; then
            curl -fsSL --retry 3 --max-time 1500 -o "$to.part" "$from/$folder/$file" &&
                mv "$to.part" "$to" || { echo "not fetched: $folder/$file" >&2; failed=1; continue; }
        fi
        [ "$(sum "$to")" = "$digest" ] || { echo "wrong checksum: $folder/$file" >&2; failed=1; }
    done
    exit $failed
}
