#!/usr/bin/env bash
# The transfer and folder copy tests of Files on a btrfs volume, as an installed system's, and on an ext4 one, with a
# small volume of each for a copy to fill (T3072). On a hosted runner, which has sudo:
#   os/tools/hosted start --both --setup disks kit/<branch> -- apps/files/test/onVolumes.sh
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$repo"
mkdir -p build/volumes
for fs in btrfs ext4; do
  for volume in "$fs:2G" "small-$fs:300M"; do
    name=${volume%:*}
    truncate -s "${volume#*:}" "build/volumes/$name.img"
    "mkfs.$fs" -q "build/volumes/$name.img"
    mkdir -p "build/volumes/$name"
    sudo mount -o loop "build/volumes/$name.img" "build/volumes/$name"
    sudo chmod 0777 "build/volumes/$name"
  done
done
# Mounted before the box starts, so that the box sees them.
kit/tests/ci/box.sh start --rust
# For the tests of folders with entries for named users.
docker exec -u 0 "${KIT_BOX_NAME:-kit-box}" sh -c 'command -v setfacl >/dev/null || dnf -qy install acl >/dev/null'
kit/tests/ci/box.sh run 'cd .. && tools/yarn install --immutable >/dev/null && cd kit && crates/node-host/build-addon.sh >/dev/null'
failed=0
for fs in btrfs ext4; do
  echo "== $fs"
  kit/tests/ci/box.sh run "cd ../apps/files && FILES_TEST_ROOT=/src/build/volumes/$fs FILES_SMALL_ROOT=/src/build/volumes/small-$fs \
    KIT_ADDON=/src/kit/target/addon/kit_node_host.node \
    node --test --test-reporter=spec --test-concurrency=1 test/transfer*.test.mjs test/useTransfers.test.mjs test/folderCopy.test.mjs" || failed=1
done
exit $failed
