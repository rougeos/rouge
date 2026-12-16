#!/usr/bin/env bash
# Checks that vendor/tiwi is Tiwi 4.0.0 with tiwi-core-entry.patch applied, and nothing else.
#
#   vendor/check-tiwi.sh [TIWI_CHECKOUT]
#
# Without an argument it downloads the 4.0.0 source from the public repository into a temporary
# folder. The only difference allowed besides the patch: the vendored files import each other as
# "./x.ts" where upstream uses its "#/x.ts" alias.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if [ $# -ge 1 ]; then
  cp -R "$1" "$tmp/tiwi"
else
  # The "Release tiwi 4.0.0" commit (the repository has no tag for it).
  curl -fsSL https://codeload.github.com/baqhub/tiwi/tar.gz/4c054585a99bcf6bb833edb32465c8c0a6bd5781 | tar -xz -C "$tmp"
  mv "$tmp"/tiwi-* "$tmp/tiwi"
fi
grep -q '"version": "4.0.0"' "$tmp/tiwi/package.json" || { echo "not Tiwi 4.0.0" >&2; exit 1; }

(cd "$tmp/tiwi" && patch -s -p1 < "$here/tiwi-core-entry.patch")
status=0
for f in tiwi.ts types.ts elements.ts; do
  sed 's#from "\#/\([a-z]*\)\.ts"#from "./\1.ts"#' "$tmp/tiwi/src/$f" > "$tmp/$f"
  if ! diff -u "$tmp/$f" "$here/tiwi/$f"; then status=1; fi
done
diff -q "$tmp/tiwi/LICENSE" "$here/tiwi/LICENSE" || status=1
[ $status -eq 0 ] && echo "vendor/tiwi is Tiwi 4.0.0 plus tiwi-core-entry.patch"
exit $status
