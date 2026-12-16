#!/bin/sh
# Downloads the Chromium Embedded Framework's minimal binary distribution that this crate is
# built against (the official automated builds), checks it, and unpacks it into DEST
# (default: build/cef under the repository). The binaries never enter the repository.
#
#   crates/web-cef/fetch.sh [DEST]
#   export CEF_PATH=DEST/<distribution>    # read by the `cef` crate's build script
#   export KIT_CEF_DIR=$CEF_PATH/Release   # read at run time
set -eu

VERSION="158.0.7+g8900448+chromium-158.0.8127.108"

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)   PLATFORM=macosarm64; SHA1=065a3f6ef3b792f634a000043e66904435a40b9f ;;
  Linux-aarch64)  PLATFORM=linuxarm64; SHA1=3631929f252895b585ed044fa4c3ee26d1d6727d ;;
  Linux-x86_64)   PLATFORM=linux64;    SHA1=8254a68ce46a6eff19c76ad964dcab5f5d50b02d ;;
  *) echo "no pinned distribution for $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

HERE=$(cd "$(dirname "$0")" && pwd)
DEST=${1:-$HERE/../../../build/cef}
NAME="cef_binary_${VERSION}_${PLATFORM}_minimal"
URL="https://cef-builds.spotifycdn.com/$(printf %s "$NAME" | sed 's/+/%2B/g').tar.bz2"

mkdir -p "$DEST"
cd "$DEST"
if [ ! -d "$NAME" ]; then
  curl -fL --retry 3 -o "$NAME.tar.bz2" "$URL"
  echo "$SHA1  $NAME.tar.bz2" | shasum -a 1 -c -
  tar xjf "$NAME.tar.bz2"
  rm "$NAME.tar.bz2"
fi
echo "CEF_PATH=$DEST/$NAME"
