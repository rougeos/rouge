#!/usr/bin/env bash
# Review probes of Paste (T3072), second round. On a hosted runner:
#   os/tools/hosted start --arm64 --setup disks kit/files-copy-review -- apps/files/test/review/run.sh
set -uo pipefail
repo=$(cd "$(dirname "$0")/../../../.." && pwd)
cd "$repo"
mkdir -p build/volumes/broken
for spec in ext4:8G small-btrfs:300M small-ext4:300M btrfs:4G; do
  name=${spec%:*}; fs=${name#small-}
  truncate -s "${spec#*:}" "build/volumes/$name.img"
  "mkfs.$fs" -q "build/volumes/$name.img"
  mkdir -p "build/volumes/$name"
  sudo mount -o loop "build/volumes/$name.img" "build/volumes/$name"
  sudo chmod 0777 "build/volumes/$name"
done
# A volume whose middle of A/2 cannot be read.
truncate -s 200M build/volumes/bad.img
loop=$(sudo losetup -f --show build/volumes/bad.img)
sectors=$(sudo blockdev --getsz "$loop")
echo "0 $sectors linear $loop 0" | sudo dmsetup create review
sudo mkfs.ext4 -q /dev/mapper/review
sudo mount /dev/mapper/review build/volumes/broken
sudo mkdir build/volumes/broken/A
for i in 1 2 3; do sudo dd if=/dev/urandom of=build/volumes/broken/A/$i bs=1M count=8 status=none; done
sudo sync
start=$(sudo filefrag -v build/volumes/broken/A/2 | awk '$1=="0:"{gsub(/\./,"",$4); print $4}')
sudo umount build/volumes/broken
bad=$(( start * 8 + 8000 ))
sudo dmsetup suspend review
printf '0 %s linear %s 0\n%s 8 error\n%s %s linear %s %s\n' "$bad" "$loop" "$bad" $((bad+8)) $((sectors-bad-8)) "$loop" $((bad+8)) | sudo dmsetup load review
sudo dmsetup resume review
sudo mount -o ro,noload /dev/mapper/review build/volumes/broken
kit/tests/ci/box.sh start --rust
kit/tests/ci/box.sh run 'cd .. && tools/yarn install --immutable >/dev/null && cd kit && crates/node-host/build-addon.sh >/dev/null'
probe() { # fs, script, args...
  local fs=$1; shift
  kit/tests/ci/box.sh run "cd ../apps/files && FILES_TEST_ROOT=/src/build/volumes/$fs FILES_SMALL_ROOT=/src/build/volumes/small-$fs \
    KIT_ADDON=/src/kit/target/addon/kit_node_host.node timeout -k 5 ${LIMIT:-600} node test/review/$*" 2>&1 | grep -v ExperimentalWarning
  echo "-- $fs $* ended $?"
  sudo rm -rf build/volumes/"$fs"/review-* build/volumes/small-"$fs"/*-*
}
probe ext4 broken.mjs
probe ext4 changing.mjs
probe ext4 full.mjs
probe btrfs full.mjs
for n in 1000 4000 16000; do LIMIT=700 probe ext4 many.mjs $n 500; done
sudo umount build/volumes/broken; sudo dmsetup remove review
exit 0
