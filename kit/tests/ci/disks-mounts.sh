#!/usr/bin/env bash
# Whether an opened folder is the root of a mount, and what keeps a volume busy, on real mounts
# (packages/system/test/disksMounts.mjs, T2035; disks-hold.sh, T2325). On GitHub's runner, after the unit suite: mounting
# takes root and the loop devices, which the suites' container has not, so one of its own image is
# started with them.
#
#   kit/tests/ci/disks-mounts.sh     # needs docker and the box started (box.sh), and the native module
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$(docker inspect -f '{{.Image}}' kit-box)
# On the first run after a change of the set-up there is no prepared image: what was installed is in the box alone.
docker run --rm "$image" bash -lc 'command -v node' >/dev/null || image=$(docker commit kit-box)
exec docker run --rm --privileged -v /dev:/dev -v "$repo:/src" -w /src/kit \
  -e KIT_ADDON=/src/kit/target/addon/kit_node_host.node "$image" bash -lc '
    set -euo pipefail
    command -v mkfs.vfat >/dev/null || dnf install -y -q dosfstools >/dev/null
    d=/tmp/disks; m=$d/media
    mkdir -p $m/vol $m/plain $m/held/vol $m/hidden/vol $d/root $d/person
    for n in vol held hidden; do truncate -s 16M $d/$n.img; mkfs.vfat $d/$n.img >/dev/null; done
    mount -o loop $d/vol.img $m/vol; mkdir $m/vol/inside $m/vol/bound; mount --bind $m/vol/inside $m/vol/bound
    mount -o loop $d/held.img $m/held/vol; echo x >$m/held/vol/file
    mount -o loop $d/hidden.img $m/hidden/vol
    chmod 755 $d $m $m/hidden/vol; chmod 711 $m/hidden; chown 4000 $d/person
    code=0
    node packages/system/test/disksMounts.mjs $d || code=1
    setpriv --reuid=4000 --regid=4000 --clear-groups node packages/system/test/disksMounts.mjs $d --person || code=1
    umount $m/vol/bound $m/vol $m/hidden/vol || true
    bash tests/ci/disks-hold.sh $d || code=1
    exit $code'
