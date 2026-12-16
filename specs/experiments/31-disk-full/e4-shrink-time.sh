#!/bin/bash
# E4: what a sign-out shrink costs. An 8 GiB backed folder holds 6 GiB in 60 files; every
# other file is deleted (3 GiB freed, scattered); the inner btrfs is shrunk online to 4 GiB
# (relocating what lies above), the image's tail is punched, and the inner fs is trimmed.
. "$(dirname "$0")/lib.sh"
trap teardown EXIT
setup_outer 10G
f=$(make_image alice 8G)
python3 -I - $f <<'EOF'
import os, sys
fd = os.open(sys.argv[1], os.O_RDWR)
for off in range(0, 8 << 30, 1 << 20):
    os.posix_fallocate(fd, off, 1 << 20)
os.close(fd)
EOF
used() { btrfs filesystem usage -b $OM | awk '/^ *Used:/{print $2; exit}'; }
INNEROPTS=compress=zstd:1,nodiscard open_image alice
head -c $((100<<20)) /dev/urandom > $S/rnd
a=$(date +%s.%N)
for i in $(seq -w 1 60); do cp $S/rnd $S/mnt-alice/f$i; done; sync
b=$(date +%s.%N); log "wrote 6000 MiB in $(echo "$b - $a" | bc)s; outer used $(mib $(used)) MiB"
for i in $(seq -w 1 2 60); do rm $S/mnt-alice/f$i; done; sync; btrfs filesystem sync $S/mnt-alice
sleep 2
btrfs filesystem usage -b $S/mnt-alice | awk '/Device allocated|Used:/{print "  inner", $0}' | head -3
a=$(date +%s.%N)
btrfs filesystem resize 4G $S/mnt-alice; rc=$?
b=$(date +%s.%N)
fallocate -p -o $((4<<30)) -l $((4<<30)) $f; sync
c=$(date +%s.%N)
log "shrink 8 -> 4 GiB rc=$rc in $(echo "$b - $a" | bc)s; tail punch $(echo "$c - $b" | bc)s; image allocated $(mib $(alloc_of $f)) MiB; outer used $(mib $(used)) MiB"
a=$(date +%s.%N); tr=$(fstrim -v $S/mnt-alice | awk '{print $2,$3}'); sync; b=$(date +%s.%N)
log "trim of the inner fs (sign-out): $tr in $(echo "$b - $a" | bc)s; image allocated $(mib $(alloc_of $f)) MiB; outer used $(mib $(used)) MiB"
# sign-in again: back the 4 GiB fs in 1 MiB pieces
a=$(date +%s.%N)
python3 -I - $f <<'EOF'
import os, sys
fd = os.open(sys.argv[1], os.O_RDWR)
for off in range(0, 4 << 30, 1 << 20):
    os.posix_fallocate(fd, off, 1 << 20)
os.close(fd)
EOF
sync; b=$(date +%s.%N)
log "re-backing the 4 GiB fs at sign-in: $(echo "$b - $a" | bc)s; image allocated $(mib $(alloc_of $f)) MiB; outer used $(mib $(used)) MiB"
sum=0; for i in $(seq -w 2 2 60); do cmp -s $S/rnd $S/mnt-alice/f$i || sum=$((sum+1)); done
log "files differing from the source: $sum of 30"
rm -f $S/rnd
