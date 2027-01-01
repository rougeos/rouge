#!/usr/bin/env bash
# Review probes of Paste (T3072), on btrfs and ext4 volumes. On a hosted runner:
#   os/tools/hosted start --arm64 --setup disks kit/files-copy-review -- apps/files/test/review/run.sh
set -uo pipefail
repo=$(cd "$(dirname "$0")/../../../.." && pwd)
cd "$repo"
mkdir -p build/volumes
for spec in btrfs:8G ext4:8G small-btrfs:300M small-ext4:300M; do
  name=${spec%:*}; fs=${name#small-}
  truncate -s "${spec#*:}" "build/volumes/$name.img"
  if [ "$spec" = ext4:8G ]; then mkfs.ext4 -q -N 1500000 "build/volumes/$name.img"; else "mkfs.$fs" -q "build/volumes/$name.img"; fi
  mkdir -p "build/volumes/$name"
  sudo mount -o loop "build/volumes/$name.img" "build/volumes/$name"
  sudo chmod 0777 "build/volumes/$name"
done
kit/tests/ci/box.sh start --rust
kit/tests/ci/box.sh run 'cd .. && tools/yarn install --immutable >/dev/null && cd kit && crates/node-host/build-addon.sh >/dev/null'
probe() { # fs, script, args...
  local fs=$1; shift
  kit/tests/ci/box.sh run "cd ../apps/files && FILES_TEST_ROOT=/src/build/volumes/$fs FILES_SMALL_ROOT=/src/build/volumes/small-$fs \
    KIT_ADDON=/src/kit/target/addon/kit_node_host.node timeout -k 5 ${LIMIT:-600} node test/review/$*" 2>&1 | grep -v ExperimentalWarning
  echo "-- $fs $* ended $?"
  sudo rm -rf build/volumes/"$fs"/review-* build/volumes/small-"$fs"/*-*
}
# The disk as a power cut would leave it, right after the copy is called done.
for fs in btrfs ext4; do
  echo "== crash $fs"
  kit/tests/ci/box.sh run "cd ../apps/files && FILES_TEST_ROOT=/src/build/volumes/$fs KIT_ADDON=/src/kit/target/addon/kit_node_host.node node test/review/crash.mjs"
  cp --sparse=always "build/volumes/$fs.img" "build/volumes/after-$fs.img"
  mkdir -p "build/volumes/after-$fs"
  sudo mount -o loop "build/volumes/after-$fs.img" "build/volumes/after-$fs"
  a=build/volumes/after-$fs/crash
  echo "PROBE crash $fs: after the cut, files at the destination: $(sudo find $a/To -type f | wc -l) of 200; differing:"
  sudo diff -rq $a/From/A $a/To/A 2>&1 | head -5
  sudo diff -rq $a/From/A $a/To/A 2>&1 | wc -l
  sudo umount "build/volumes/after-$fs"; rm "build/volumes/after-$fs.img"
  sudo rm -rf build/volumes/$fs/crash build/volumes/$fs/review-*
done
for fs in btrfs ext4; do
  echo "== $fs"
  probe $fs words.mjs
  probe $fs ends.mjs
  probe $fs full.mjs
  probe $fs big.mjs
done
for n in 2000 8000 20000; do LIMIT=900 probe ext4 many.mjs $n 600; done
probe ext4 trees.mjs
exit 0
