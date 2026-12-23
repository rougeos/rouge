#!/usr/bin/env bash
# Measures, on GitHub's runner, a copy's count of what reached the disk (copy-count.py): on btrfs as a
# person's home is mounted, on ext4, and on a stick's file system on a device with a fixed speed. The
# devices take their writing past the runner's own memory. Judges nothing: it prints lines to read.
#
#   kit/tests/ci/copy-count.sh      # needs sudo, docker and the box started (box.sh); about two minutes
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$(docker inspect -f '{{.Image}}' kit-box)
dir=$(mktemp -d); t0=$SECONDS; loops=() ; slow=/sys/kernel/config/nullb/slow
finish() {
  for v in btrfs ext4 stick; do mountpoint -q "$dir/$v" && sudo umount "$dir/$v"; done
  for l in ${loops[@]+"${loops[@]}"}; do sudo losetup -d "$l"; done
  if [ -d "$slow" ]; then echo 0 | sudo tee "$slow/power" >/dev/null; sudo rmdir "$slow"; fi
  rm -rf "${dir:?}"
}
trap 'finish || true' EXIT
measure() { # measure NAME VOLUME DEVICE KIND MIB SECONDS [docker's options]
  local args=("${@:1:6}"); shift 6
  docker run --rm --network none -u "$(id -u):$(id -g)" "$@" -v "$repo:/src:ro" -v "$dir:/v" "$image" \
    python3 /src/kit/tests/ci/copy-count.py "${args[0]}" "/v/${args[1]}" "${args[@]:2}" || echo "COUNT ${args[0]}: failed"
}

for v in "btrfs compress=zstd:1" "ext4 defaults"; do
  read -r fs options <<<"$v"
  mkdir "$dir/$fs"; truncate -s 1G "$dir/$fs.img"; "mkfs.$fs" -q "$dir/$fs.img"
  device=$(sudo losetup --direct-io=on -f --show "$dir/$fs.img"); loops+=("$device")
  sudo mount -o "$options" "$device" "$dir/$fs"; sudo chown "$(id -u):$(id -g)" "$dir/$fs"
  echo "COUNT $fs: $(losetup -n -O NAME,DIO "$device"), $(findmnt -n -o OPTIONS "$dir/$fs")"
  measure "$fs" "$fs" "${device#/dev/}" random 192 20
  [ "$fs" != btrfs ] || measure "$fs.text" "$fs" "${device#/dev/}" text 192 12
done

# A stick of 20 MB/s: a disk in memory that the kernel holds to that speed.
sudo modprobe null_blk nr_devices=0 2>/dev/null || {
  sudo apt-get install -y -q --no-install-recommends "linux-modules-extra-$(uname -r)" >/dev/null 2>&1 || true
  sudo modprobe null_blk nr_devices=0 || true
}
if sudo mkdir "$slow" 2>/dev/null; then
  for pair in size=512 blocksize=512 memory_backed=1 mbps=20 power=1; do echo "${pair#*=}" | sudo tee "$slow/${pair%%=*}" >/dev/null; done
  sudo udevadm settle
  # Named after its folder, or numbered by an older kernel.
  device=slow; [ -b /dev/slow ] || device=nullb$(sudo cat "$slow/index")
  mkdir "$dir/stick"
  if sudo mkfs.exfat "/dev/$device" >/dev/null && sudo mount -o "uid=$(id -u)" "/dev/$device" "$dir/stick"; then
    measure "exfat at 20 MB/s" stick "$device" random 64 30
  else
    echo "COUNT exfat at 20 MB/s: not measured, no file system on /dev/$device"
  fi
else
  echo "COUNT exfat at 20 MB/s: not measured, this kernel has no such device"
fi
# The same speed by the container's own limit, on a file system whose late writing it covers.
device=${loops[1]}
measure "ext4 at 20 MB/s" ext4 "${device#/dev/}" random 64 30 --device-write-bps "$device:20mb"
echo "copy-count.sh: $((SECONDS - t0)) s"
