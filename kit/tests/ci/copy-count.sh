#!/usr/bin/env bash
# Measures, on GitHub's runner, a copy's count of what reached the disk (copy-count.py): on btrfs as a
# person's home is mounted, on ext4, and on a stick's file system on a device with a fixed speed. The
# devices take their writing past the runner's own memory. Judges nothing: it prints lines to read.
#
#   kit/tests/ci/copy-count.sh      # needs sudo, docker and the box started (box.sh); about three minutes
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$(docker inspect -f '{{.Image}}' kit-box)
dir=$(mktemp -d); t0=$SECONDS; loops=() slow=()
finish() {
  for v in btrfs ext4 ${slow[@]+"${slow[@]}"}; do mountpoint -q "$dir/$v" && sudo umount "$dir/$v"; done
  for l in ${loops[@]+"${loops[@]}"}; do sudo losetup -d "$l"; done
  for v in ${slow[@]+"${slow[@]}"}; do echo 0 | sudo tee "/sys/kernel/config/nullb/$v/power" >/dev/null; sudo rmdir "/sys/kernel/config/nullb/${v:?}"; done
  rm -rf "${dir:?}"
}
trap 'finish || true' EXIT
measure() { # measure NAME VOLUME DEVICE KIND MIB SECONDS [docker's options]
  local args=("${@:1:6}"); shift 6
  docker run --rm --network none -u "$(id -u):$(id -g)" "$@" -v "$repo:/src:ro" -v "$dir:/v" "$image" \
    timeout 60 python3 /src/kit/tests/ci/copy-count.py "${args[0]}" "/v/${args[1]}" "${args[@]:2}" || echo "COUNT ${args[0]}: failed"
}

for v in "btrfs compress=zstd:1" "ext4 defaults"; do
  read -r fs options <<<"$v"
  mkdir "$dir/$fs"; truncate -s 1G "$dir/$fs.img"; "mkfs.$fs" -q "$dir/$fs.img"
  device=$(sudo losetup --direct-io=on -f --show "$dir/$fs.img"); loops+=("$device")
  sudo mount -o "$options" "$device" "$dir/$fs"; sudo chown "$(id -u):$(id -g)" "$dir/$fs"
  echo "COUNT $fs: $(losetup -n -O NAME,DIO "$device"), $(findmnt -n -o OPTIONS "$dir/$fs")"
done

# The container's own limit, on a file system whose late writing it covers.
device=${loops[1]}
measure "ext4 at 5 MB/s" ext4 "${device#/dev/}" random 24 1 --device-write-bps "$device:5mb"
measure "ext4 at 20 MB/s" ext4 "${device#/dev/}" random 48 1 --device-write-bps "$device:20mb"

# Disks in memory that the kernel holds to a speed. `stick` has the queue of a USB stick: one write at a
# time, in the order of the disk; `queue` takes 64 and ends the newest first. Such a disk gets a number
# of bytes to write every 20 ms, 105 KB at 5 MB/s, and never does a write that is larger: so 32 KB each.
sudo modprobe null_blk nr_devices=0 2>/dev/null || {
  sudo apt-get install -y -q --no-install-recommends "linux-modules-extra-$(uname -r)" >/dev/null 2>&1 || true
  sudo modprobe null_blk nr_devices=0 || true
}
for v in "stick 20 1 48" "stick 5 1 24" "queue 20 64 48" "queue 5 64 24"; do
  read -r kind speed depth mib <<<"$v"; name=$kind$speed; made=/sys/kernel/config/nullb/$name
  sudo mkdir "$made" 2>/dev/null || { echo "COUNT exfat, $kind at $speed MB/s: not measured, no such device"; continue; }
  slow+=("$name")
  for pair in size=256 blocksize=512 memory_backed=1 max_sectors=64 "hw_queue_depth=$depth" "mbps=$speed" power=1; do echo "${pair#*=}" | sudo tee "$made/${pair%%=*}" >/dev/null; done
  for _ in $(seq 1 20); do [ ! -b "/dev/$name" ] || break; sleep 0.1; done
  [ "$kind" != stick ] || echo mq-deadline | sudo tee "/sys/block/$name/queue/scheduler" >/dev/null
  mkdir "$dir/$name"
  if sudo timeout 20 mkfs.exfat "/dev/$name" >/dev/null && sudo mount -o "uid=$(id -u)" "/dev/$name" "$dir/$name"; then
    echo "COUNT exfat, $kind at $speed MB/s: $(cd "/sys/block/$name/queue" && grep -H . nr_requests max_sectors_kb scheduler | tr '\n' ' ')"
    measure "exfat, $kind at $speed MB/s" "$name" "$name" random "$mib" 1
  else
    echo "COUNT exfat, $kind at $speed MB/s: not measured, no file system"
  fi
done
echo "copy-count.sh: $((SECONDS - t0)) s"
