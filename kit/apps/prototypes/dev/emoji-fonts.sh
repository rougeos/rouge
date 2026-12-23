#!/bin/sh
# Dev-only trial (T131), on its branch only: not to land as it is. Fetches the emoji fonts the
# trial compares (kit/apps/prototypes/emoji), each pinned by its sha256: public downloads of the
# fonts' own release (Noto Emoji, tag v2026-09-24-unicode18_0, SIL Open Font License 1.1). They
# are never tracked: they go to DEST (default: build/t131/fonts of this checkout, gitignored).
#   kit/apps/prototypes/dev/emoji-fonts.sh [DEST] [NAME...]   (no NAME: the default set)
set -eu
dest=${1:-$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/build/t131/fonts}; [ $# -gt 0 ] && shift
mkdir -p "$dest"
tag=v2026-09-24-unicode18_0
media=https://media.githubusercontent.com/media/googlefonts/noto-emoji/$tag
raw=https://raw.githubusercontent.com/googlefonts/noto-emoji/$tag

pin() {
  case $1 in
    Noto-3D-128.ttf) echo "$media/3D/fonts/$1 6f4312a7c02d0c9de88095ee65e320ffe9316d2d8d56e4c515e7181fca5ed439" ;;
    Noto-3D-192.ttf) echo "$media/3D/fonts/$1 278e14dfc2c7f528f42a7e7d34eb1e302250d6b400e0fceb07a4ad2da72b617a" ;;
    Noto-3D-watch.ttf) echo "$media/3D/fonts/$1 d5934469c144a951d26be9ae7173a702a6231418e18bfb395fbda3683891838c" ;;
    NotoColorEmoji.ttf) echo "$raw/2D/fonts/$1 15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44" ;;
    Noto-COLRv1.ttf) echo "$raw/2D/fonts/$1 b8e25ea68db82f9e4d0aee921f4420be2be39887bd5c893a2ad98710531f9d0c" ;;
    *) echo "unknown font: $1" >&2; exit 2 ;;
  esac
}

[ $# -gt 0 ] || set -- Noto-3D-128.ttf Noto-3D-watch.ttf NotoColorEmoji.ttf Noto-COLRv1.ttf
for name in "$@"; do
  set -- $(pin "$name")
  url=$1 want=$2
  out=$dest/$name
  if [ -f "$out" ] && [ "$(sha256sum "$out" 2>/dev/null | cut -d' ' -f1 || shasum -a 256 "$out" | cut -d' ' -f1)" = "$want" ]; then
    echo "have $name"; continue
  fi
  curl -fsSL --retry 3 -o "$out.part" "$url"
  got=$( (sha256sum "$out.part" 2>/dev/null || shasum -a 256 "$out.part") | cut -d' ' -f1)
  if [ "$got" != "$want" ]; then
    rm -f "$out.part"; echo "sha256 mismatch for $name: $got" >&2; exit 1
  fi
  mv "$out.part" "$out"; echo "got $name"
done
