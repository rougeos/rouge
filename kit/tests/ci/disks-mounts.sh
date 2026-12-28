#!/usr/bin/env bash
# Whether an opened folder is the root of a mount, and what keeps a volume busy, on real mounts
# (packages/system/test/disksMounts.mjs; T2035). On GitHub's runner, after the unit suite: mounting
# takes root and the loop devices, which the suites' container has not, so one of its own image is
# started with them.
#
#   kit/tests/ci/disks-mounts.sh     # needs docker and the box started (box.sh), and the native module
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$(docker inspect -f '{{.Image}}' kit-box)
exec docker run --rm --privileged -v /dev:/dev -v "$repo:/src" -w /src/kit \
  -e KIT_ADDON=/src/kit/target/addon/kit_node_host.node "$image" bash -lc '
    set -euo pipefail
    command -v mkfs.vfat >/dev/null || dnf install -y -q dosfstools >/dev/null
    d=/tmp/disks; m=$d/media
    mkdir -p $m/vol $m/plain $m/bound $m/held/vol $m/hidden/vol $d/root $d/person
    for n in vol held hidden; do truncate -s 16M $d/$n.img; mkfs.vfat $d/$n.img >/dev/null; done
    mount -o loop $d/vol.img $m/vol; mkdir $m/vol/inside; mount --bind $m/vol/inside $m/bound
    mount -o loop $d/held.img $m/held/vol; echo x >$m/held/vol/file
    mount -o loop $d/hidden.img $m/hidden/vol
    chmod 755 $d $m $m/hidden/vol; chmod 711 $m/hidden; chown 4000 $d/person
    code=0
    node packages/system/test/disksMounts.mjs $d || code=1
    setpriv --reuid=4000 --regid=4000 --clear-groups node packages/system/test/disksMounts.mjs $d --person || code=1
    # TEMPORARY (T2035): each fault put in, to see its line go red. Not for main.
    cp packages/system/src/disks.ts /tmp/disks.ts.keep
    fault() { # fault NAME OLD NEW
      cp /tmp/disks.ts.keep packages/system/src/disks.ts
      F_OLD=$2 F_NEW=$3 node -e "const fs=require(\"fs\"),p=\"packages/system/src/disks.ts\",s=fs.readFileSync(p,\"utf8\"); if(s.split(process.env.F_OLD).length!==2) throw new Error(\"not once\"); fs.writeFileSync(p,s.replace(process.env.F_OLD,()=>process.env.F_NEW))"
      mountpoint -q $m/vol || mount -o loop $d/vol.img $m/vol; mountpoint -q $m/bound || mount --bind $m/vol/inside $m/bound
      mountpoint -q $m/held/vol || mount -o loop $d/held.img $m/held/vol; mountpoint -q $m/hidden/vol || mount -o loop $d/hidden.img $m/hidden/vol
      echo "=== fault $1"
      node packages/system/test/disksMounts.mjs $d 2>&1 || true
      setpriv --reuid=4000 --regid=4000 --clear-groups node packages/system/test/disksMounts.mjs $d --person 2>&1 || true
      cp /tmp/disks.ts.keep packages/system/src/disks.ts
    }
    fault always-root "return own !== undefined && above !== undefined && own !== above;" "return own !== undefined;"
    fault by-device "const [own, above] = [await mountOf(folder.fd), await mountOf(parent.fd)];" "const { fstatSync } = process.getBuiltinModule(\"node:fs\"); const [own, above] = [fstatSync(folder.fd).dev, fstatSync(parent.fd).dev];"
    fault no-o-path "O_PATH | constants.O_DIRECTORY" "constants.O_DIRECTORY"
    fault never-let-go "if (!isHere || isMissed) letGo.abort();" "if (isMissed) letGo.abort();"
    umount $m/bound $m/vol $m/hidden/vol $m/held/vol 2>/dev/null || true
    exit $code'
