#!/usr/bin/env bash
# Review probes of Paste (T3072), third round. On a hosted runner:
#   os/tools/hosted start --arm64 --setup disks kit/files-copy-review -- apps/files/test/review/run.sh
set -uo pipefail
repo=$(cd "$(dirname "$0")/../../../.." && pwd)
cd "$repo"
mkdir -p build/volumes
for spec in btrfs:8G ext4:8G; do
  name=${spec%:*}
  truncate -s "${spec#*:}" "build/volumes/$name.img"
  if [ "$name" = ext4 ]; then mkfs.ext4 -q -N 1000000 "build/volumes/$name.img"; else mkfs.btrfs -q "build/volumes/$name.img"; fi
  mkdir -p "build/volumes/$name"
  sudo mount -o loop "build/volumes/$name.img" "build/volumes/$name"
  sudo chmod 0777 "build/volumes/$name"
done
kit/tests/ci/box.sh start --rust
kit/tests/ci/box.sh run 'cd .. && tools/yarn install --immutable >/dev/null && cd kit && crates/node-host/build-addon.sh >/dev/null'
box() { kit/tests/ci/box.sh run "cd ../apps/files && FILES_TEST_ROOT=/src/build/volumes/$1 KIT_ADDON=/src/kit/target/addon/kit_node_host.node timeout -k 5 ${LIMIT:-600} node test/review/$2" 2>&1 | grep -v ExperimentalWarning; }
probe() { # fs, script, args...
  local fs=$1; shift
  box $fs "$*"
  echo "-- $fs $* ended $?"
  sudo rm -rf build/volumes/"$fs"/review-*
}
for fs in btrfs ext4; do probe $fs show.mjs; done
exit 0
