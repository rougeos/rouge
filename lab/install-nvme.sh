#!/bin/bash
# Lab helper: copy the disk our TEST image is running from (the KVM's virtual
# USB drive) onto the machine's internal disk, and grow the main partition to
# fill it. Lab tooling, not the product's installer (spec 25 says what a real
# installer needs). Run from the Mac while the machine runs our image from the
# virtual drive and answers lab/ssh.sh:
#
#   lab/install-nvme.sh /dev/nvme0n1 --wipe
#
# ERASES the whole target disk. Afterwards restart into the internal disk
# (F12, the KIOXIA entry: while the virtual drive is attached, a plain
# restart may start the virtual drive again), check over SSH that /sysroot
# is on the internal disk, and only then detach the virtual drive
# (lab/msd.sh detach): detaching the disk the system runs from pulls its
# root away. The firmware finds systemd-boot on the internal disk through
# the fallback path EFI/BOOT/BOOTX64.EFI.
#
# The copy gets new partition-table and partition identifiers and a new
# btrfs filesystem identifier, so it never clashes with the virtual drive it
# was copied from when both are attached: systemd finds the root partition
# on the disk systemd-boot started from (Discoverable Partitions), and btrfs
# refuses two mounted filesystems with one identifier.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
dst="${1:?target disk, for example /dev/nvme0n1}"
[ "${2:-}" = "--wipe" ] || { echo "refusing: add --wipe to erase $dst"; exit 2; }
"$root/lab/ssh.sh" bash -s -- "$dst" <<'REMOTE'
set -eu
dst="$1"
# The disk the running system came from: the parent of the partition mounted
# at /sysroot (bootc's root, the btrfs partition).
srcpart=$(findmnt -rno SOURCE /sysroot | sed 's/\[.*//')
src="/dev/$(lsblk -no PKNAME "$srcpart")"
echo "source: $src ($srcpart), target: $dst"
[ -b "$dst" ] || { echo "$dst is not a block device"; exit 1; }
[ "$src" != "$dst" ] || { echo "target is the running disk"; exit 1; }
if lsblk -rno MOUNTPOINTS "$dst" | grep -q .; then echo "$dst has mounted partitions"; exit 1; fi
ssize=$(blockdev --getsize64 "$src"); dsize=$(blockdev --getsize64 "$dst")
[ "$dsize" -ge "$ssize" ] || { echo "target smaller than source"; exit 1; }
lsblk -o NAME,SIZE,TYPE,MODEL "$dst"
echo "wiping $dst"
wipefs -a -q "$dst"* 2>/dev/null || true
blkdiscard -f "$dst" 2>/dev/null || echo "(no discard)"
t0=$(date +%s)
dd if="$src" of="$dst" bs=16M iflag=direct oflag=direct status=none
sync
echo "copied $ssize bytes in $(( $(date +%s) - t0 )) s"
# The backup partition table to the end of the larger disk, new identifiers,
# and partition 2 (the root, Discoverable Partitions type) grown to the end.
sfdisk --quiet --relocate gpt-bak-std "$dst"
sfdisk --quiet --disk-id "$dst" "$(uuidgen)"
sfdisk --quiet --part-uuid "$dst" 1 "$(uuidgen)"
sfdisk --quiet --part-uuid "$dst" 2 "$(uuidgen)"
echo ', +' | sfdisk --quiet --no-reread -N 2 "$dst"
blockdev --rereadpt "$dst"
udevadm settle
case "$dst" in *[0-9]) p="${dst}p" ;; *) p="$dst" ;; esac
# A new btrfs identifier (rewrites the metadata; the copy is not mounted).
btrfstune -f -u "${p}2"
mnt=$(mktemp -d)
mount -o subvol=/ "${p}2" "$mnt"
btrfs -q filesystem resize max "$mnt"
echo "toplevel: $(ls "$mnt" | tr '\n' ' ')"
btrfs filesystem usage -b "$mnt" | sed -n 's/^ *Device size: *//p' | sed 's/^/btrfs device size: /'
umount "$mnt"; rmdir "$mnt"
sync
sfdisk --dump "$dst" | sed -E 's/(label-id: |uuid=)[^,]*/\1…/g'
echo "done: restart into the internal disk (F12), check /sysroot, then detach the virtual drive"
REMOTE
