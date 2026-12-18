#!/usr/bin/env bash
# Fetches the framework's fonts into kit/fonts/files/ (gitignored; font files are never
# committed), or into the folder given (the CI's prepared image keeps them in /opt/kit-fonts;
# tests/ci/setup-fedora.sh). Both are under the SIL Open Font License 1.1, whose text is kept next to them.
#
#   fonts/fetch.sh [FOLDER]
#
#   Inter 4.1        the interface font (D62)    InterVariable.ttf, InterVariable-Italic.ttf
#   Fira Code 6.2    the code font (D62)         FiraCode-VF.ttf; ligatures are turned off
#                                                by the renderer for monospace text
#
# Every download is checked against the SHA-256 below. Needs curl and python3.
# The framework finds the files through KIT_FONT_INTERFACE and KIT_FONT_CODE, which the
# launcher (packages/cli/node/launch.mjs) sets to these files when they exist.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:-$here/files}
mkdir -p "$out"
tmp=$(mktemp -d "$out/.dl.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

fetch() { # url sha256 file
  # Every error is retried, a refused connection included (plain --retry gives up on one: a run
  # on main lost five jobs to a single refusal, 2026-12-18). Bounded: two minutes an attempt, five
  # more attempts.
  curl -sSLf --connect-timeout 20 --max-time 120 --retry 5 --retry-delay 4 --retry-all-errors -o "$3" "$1"
  echo "$2  $3" | sha256sum -c --quiet - 2>/dev/null || echo "$2  $3" | shasum -a 256 -c --quiet - \
    || { echo "checksum mismatch for $1" >&2; exit 1; }
}

# Extract named members of a zip into $out (python3's zipfile, so unzip is not needed).
extract() { # zip member...
  python3 -I - "$out" "$@" <<'EOF'
import sys, zipfile, os
out, z, names = sys.argv[1], sys.argv[2], sys.argv[3:]
with zipfile.ZipFile(z) as f:
    for n in names:
        with f.open(n) as src, open(os.path.join(out, os.path.basename(n)), "wb") as dst:
            dst.write(src.read())
EOF
}

fetch https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip \
  9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e "$tmp/inter.zip"
extract "$tmp/inter.zip" InterVariable.ttf InterVariable-Italic.ttf
python3 -I -c 'import sys,zipfile; open(sys.argv[2],"wb").write(zipfile.ZipFile(sys.argv[1]).read("LICENSE.txt"))' \
  "$tmp/inter.zip" "$out/Inter-LICENSE.txt"

fetch https://github.com/tonsky/FiraCode/releases/download/6.2/Fira_Code_v6.2.zip \
  0949915ba8eb24d89fd93d10a7ff623f42830d7c5ffc3ecbf960e4ecad3e3e79 "$tmp/fira.zip"
extract "$tmp/fira.zip" variable_ttf/FiraCode-VF.ttf
fetch https://raw.githubusercontent.com/tonsky/FiraCode/6.2/LICENSE \
  1d41e10031ab125302780a05ec4c91d218e47db0c7e37cf315cce5e608cdc25c "$out/FiraCode-LICENSE.txt"

touch "$out/.complete"
ls -la "$out"
