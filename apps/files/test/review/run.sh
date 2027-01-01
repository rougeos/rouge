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
# The disk as a power cut would leave it, right after the copy is called done.
for fs in btrfs ext4; do
  for job in crash crashfile; do
    echo "== $job $fs"
    box $fs $job.mjs
    cp --sparse=always "build/volumes/$fs.img" "build/volumes/after-$fs.img"
    mkdir -p "build/volumes/after-$fs"
    sudo mount -o loop "build/volumes/after-$fs.img" "build/volumes/after-$fs"
    a=build/volumes/after-$fs/$job
    echo "PROBE $job $fs: after the cut, entries at the destination: $(sudo find $a/To -mindepth 1 | wc -l), in the source: $(sudo find $a/From -mindepth 1 | wc -l); differences:"
    sudo diff -rq --no-dereference $a/From $a/To 2>&1 | head -5
    echo "PROBE $job $fs: lines of difference $(sudo diff -rq --no-dereference $a/From $a/To 2>&1 | wc -l)"
    sudo umount "build/volumes/after-$fs"; rm "build/volumes/after-$fs.img"
    sudo rm -rf build/volumes/$fs/$job build/volumes/$fs/review-*
  done
done
for fs in btrfs ext4; do
  echo "== $fs"
  probe $fs words.mjs
  probe $fs ends.mjs
  probe $fs show.mjs
done
for fs in ext4 btrfs; do
  for n in 1000 4000 16000; do LIMIT=700 probe $fs many.mjs $n 500; done
done
exit 0
