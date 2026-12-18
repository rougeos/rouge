#!/bin/bash
# E8 (T188, round two): why a shrink of a folder grown to 1 TB is refused at
# its target, and what a refused try costs. A 1 TB sparse btrfs is made at
# 1 GiB (as a folder is), grown, given 8 MiB, shrunk (as at a first
# sign-out), grown again, given 24 MiB and 300 small files, then shrunk to a
# series of sizes, each timed, with the chunks' places on the device printed
# between. Run as root: e8-shrink-floor.sh SCRATCH_DIR (on a file system that
# takes a 1 TB sparse file).
set -u
d=${1:?scratch dir}/e8; rm -rf "$d"; mkdir -p "$d/m"
truncate -s 1T "$d/f"; lo=$(losetup -f --show "$d/f")
mkfs.btrfs -q -f -K -b 1G "$lo"; mount -o compress=zstd:1,nodiscard "$lo" "$d/m"
btrfs subvolume create "$d/m/user" >/dev/null
show() {
  echo "--- $1: device size $(btrfs inspect-internal dump-super "$lo" | awk '/^dev_item.total_bytes/{print $2/1048576}') MiB; chunks (place on the device, length, type):"
  btrfs inspect-internal dump-tree -t chunk "$lo" | awk '/length/ && /type/{for(i=1;i<=NF;i++){if($i=="length")l=$(i+1); if($i=="type")t=$(i+1)}} /stripe 0 devid/{for(i=1;i<=NF;i++) if($i=="offset") print "   at", $(i+1)/1048576, "MiB,", l/1048576, "MiB,", t}'
  btrfs filesystem df -b "$d/m" | sed 's/^/   /'
}
try() {
  sync; btrfs filesystem sync "$d/m"
  local a=$(date +%s.%N)
  if btrfs filesystem resize 1:$1 "$d/m" >/dev/null 2>"$d/err"; then r=ok; else r=$(sed 's/.*: //' "$d/err"); fi
  echo "shrink to $1: $r ($(echo "$(date +%s.%N) - $a" | bc) s)"
}
btrfs filesystem resize max "$d/m" >/dev/null; show "made at 1 GiB, grown to 1 TB"
head -c 8M /dev/urandom > "$d/m/user/a"; sync
try 256M; show "after the first shrink"
btrfs filesystem resize max "$d/m" >/dev/null
for i in 1 2 3; do head -c 8M /dev/urandom > "$d/m/user/b$i"; done
mkdir -p "$d/m/user/many"; for i in $(seq 300); do echo "$i" > "$d/m/user/many/$i"; done; sync
show "grown again, 24 MiB and 300 files written"
echo "the device's bytes in chunks (DEV_INFO): $(btrfs device usage -b "$d/m" | awk '/single|DUP/{s+=$NF} END{print s/1048576}') MiB"
for t in 264M 512M 1G 1151M 1164M; do try $t; done; show "after the second shrink"
for t in 264M 512M; do try $t; done
umount "$d/m"; losetup -d "$lo"; rm -rf "$d"
