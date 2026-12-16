#!/bin/bash
# E6: "allocate when opened, trim when closed" (homed's default) on a btrfs outer partition.
# Each cycle: fallocate the image's holes (sign-in), mount without discard, write 8 MiB, sync,
# fstrim the inner fs (sign-out trim), unmount. Measure the outer partition's used space.
# Usage: e6-...sh whole|steps   (whole: one fallocate call; steps: 1 MiB calls, small extents)
. "$(dirname "$0")/lib.sh"
trap teardown EXIT
MODE=$1; CYCLES=${2:-10}
setup_outer 8G
f=$(make_image alice 2G)
used() { btrfs filesystem usage -b $OM | awk '/^ *Used:/{print $2; exit}'; }
alloc() {
  if [ $MODE = whole ]; then fallocate -l 2G $f
  else python3 -I - $f <<'EOF'
import os, sys
fd = os.open(sys.argv[1], os.O_RDWR)
for off in range(0, 2 << 30, 1 << 20):
    os.posix_fallocate(fd, off, 1 << 20)
os.close(fd)
EOF
  fi
}
first=1
for c in $(seq 1 $CYCLES); do
  a=$(date +%s.%N); alloc; b=$(date +%s.%N)
  if [ $first = 1 ]; then MKFS=1; first=0; else MKFS=0; fi
  MKFS=$MKFS INNEROPTS=compress=zstd:1,nodiscard open_image alice
  dd if=/dev/urandom of=$S/mnt-alice/c$c bs=1M count=8 status=none; sync -f $S/mnt-alice/c$c
  tr=$(fstrim -v $S/mnt-alice | awk '{print $2, $3}')
  close_image alice; sync
  log "cycle $c: fallocate $(echo "$b - $a" | bc)s; trimmed $tr; image allocated $(mib $(alloc_of $f)) MiB; outer used $(mib $(used)) MiB; extents $(filefrag $f | awk '{print $2}')"
done
