#!/bin/sh
# Lays web-probe out as a Flatpak app, in the folder that `flatpak build-export` reads (README.md).
#
#   pack.sh PROGRAM FOLDER ARCH PLATFORM_BRANCH
#
# Its one permission is the network, so that "no network" in the smaller sandbox is seen to be the
# smaller sandbox's doing. It needs a platform that has /usr/bin/flatpak-spawn, as the stock one does.
set -eu
[ $# = 4 ] || { echo "pack.sh PROGRAM FOLDER ARCH PLATFORM_BRANCH" >&2; exit 2; }
[ ! -e "$2" ] || { echo "pack.sh: $2 is there already" >&2; exit 2; }
mkdir -p "$2/files/bin" "$2/export"
cp "$1" "$2/files/bin/web-probe"
chmod 755 "$2/files/bin/web-probe"
cat > "$2/metadata" <<END
[Application]
name=com.rougeos.Test.WebProbe
runtime=org.freedesktop.Platform/$3/$4
command=web-probe

[Context]
shared=network;
END
