#!/usr/bin/env bash
# What the desktop's portal holds a volume with (desktop/portal/src/disks/holds.rs, T2325): one O_PATH
# handle on its root, taken in a mount namespace of its own, as the portal's unit has one. While it is
# open the volume cannot be unmounted, and as soon as it is closed it can.
#
#   disks-hold.sh FOLDER    (as root in a container that may mount; run by disks-mounts.sh)
set -euo pipefail
d=$1/hold
mkdir -p "$d"
# Shared, so that what is mounted later reaches the namespace of the holder, as on a system.
mount --bind "$d" "$d"
mount --make-shared "$d"
mkdir "$d/vol"
truncate -s 16M "$d/vol.img"
mkfs.vfat "$d/vol.img" >/dev/null
mkfifo "$d/say" "$d/hear"

unshare --mount --propagation slave python3 -c '
import os, sys
d = sys.argv[1]
say = lambda word: open(d + "/say", "w").write(word)
hear = lambda: open(d + "/hear").read()
say("apart"); hear()
held = os.open(d + "/vol", os.O_PATH | os.O_DIRECTORY | os.O_NOFOLLOW)
assert os.fstat(held).st_dev != os.stat(d).st_dev, "not the volume"
say("held"); hear()
os.close(held)
say("closed"); hear()
' "$d" &
holder=$!

heard() { [ "$(timeout 20 cat "$d/say")" = "$1" ] || { echo "FAIL: the holder did not say $1"; exit 1; }; }
go() { echo go >"$d/hear"; }
code=0
heard apart
mount -o loop "$d/vol.img" "$d/vol"
go
heard held
if umount "$d/vol" 2>"$d/why"; then
  echo "FAIL: a volume was unmounted under an O_PATH handle on its root"; code=1
elif grep -q busy "$d/why"; then
  echo "ok: an O_PATH handle on the root keeps the volume: $(cat "$d/why")"
else
  echo "FAIL: not unmounted, and not as busy: $(cat "$d/why")"; code=1
fi
go
heard closed
if umount "$d/vol"; then echo "ok: unmounted at once when the handle is closed"
elif [ "$code" = 0 ]; then echo "FAIL: still busy after the handle was closed"; code=1; fi
go
wait "$holder"
umount "$d"
exit "$code"
