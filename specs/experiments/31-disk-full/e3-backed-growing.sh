#!/bin/bash
# E3/E4: "the inner file system sees the truth" by bounding it to what is allocated.
# The image's apparent size is large (300 GiB, beyond btrfs's third superblock copy at 256 GiB),
# only its first N bytes are allocated, and the inner btrfs is made N bytes big (mkfs -b) and
# mounted without discard. Then: fill the outer partition (data and metadata), write into the
# folder until it is full, check where the error lands; grow by a step online; shrink online and
# punch the tail; check that nothing was lost and what the outer partition got back.
. "$(dirname "$0")/lib.sh"
trap teardown EXIT
setup_outer 6G
f=$(make_image alice 300G)
STEP=$((512<<20))
fallocate -o 0 -l 1G $f                              # the folder's first backed 1 GiB
used() { btrfs filesystem usage -b $OM | awk '/^ *Used:/{print $2; exit}'; }
log "image apparent 300 GiB, allocated $(mib $(alloc_of $f)) MiB"
MKFS=0 INNEROPTS=compress=zstd:1,nodiscard
l=$(losetup --find --show $f); sec=$(blockdev --getsz $l)
head -c 64 /dev/urandom | od -An -tx1 | tr -d ' \n' > $S/key-alice
dmsetup create adf-alice --table "0 $sec crypt aes-xts-plain64 $(cat $S/key-alice) 0 $l 0 2 allow_discards sector_size:4096"
dmsetup mknodes adf-alice; echo $l > $S/loop-alice
mkfs.btrfs -q -f -K -b 1G -L alice /dev/mapper/adf-alice
mkdir -p $S/mnt-alice; mount -o $INNEROPTS /dev/mapper/adf-alice $S/mnt-alice || exit 1
log "inner: size $(btrfs filesystem show --raw $S/mnt-alice | awk '/devid/{print $4}') bytes; df avail $(df -B1M --output=avail $S/mnt-alice | tail -1) MiB"
dd if=/dev/urandom of=$S/mnt-alice/keep bs=1M count=100 status=none; sync
sha_keep=$(sha256sum < $S/mnt-alice/keep)
fill_outer
log "outer free $(mib $(outer_free)) MiB, outer used $(mib $(used)) MiB"
dmesg -c > /dev/null

# 1. write until the folder is full
dd if=/dev/urandom of=$S/mnt-alice/big bs=1M count=2000 2>&1 | tail -2 | head -1; log "dd rc=${PIPESTATUS[0]}"
log "big is $(mib $(stat -c %s $S/mnt-alice/big)) MiB as written"
sync -f $S/mnt-alice/keep; log "syncfs rc=$?"
sha_big=$(sha256sum < $S/mnt-alice/big)
log "kernel: $(dmesg | grep -ciE 'critical space|io error|aborted|readonly') loop/btrfs errors"

# 2. grow by one step: free some outer space (as if another user deleted files), back the step, resize
rm -f $OM/fill/big1? 2>/dev/null; sync; log "outer free after another user deletes 640 MiB: $(mib $(outer_free)) MiB"
cur=$(btrfs filesystem show --raw $S/mnt-alice | awk '/devid/{print $4}')
a=$(date +%s.%N)
fallocate -o $cur -l $STEP $f && btrfs filesystem resize $((cur+STEP)) $S/mnt-alice >/dev/null
b=$(date +%s.%N)
log "grew by 512 MiB in $(echo "$b - $a" | bc)s; inner df avail $(df -B1M --output=avail $S/mnt-alice | tail -1) MiB"
fill_outer   # full again
dd if=/dev/urandom of=$S/mnt-alice/big2 bs=1M count=2000 2>&1 | tail -2 | head -1
sync -f $S/mnt-alice/keep; log "syncfs rc=$?"
sha_big2=$(sha256sum < $S/mnt-alice/big2)
log "kernel: $(dmesg | grep -ciE 'critical space|io error|aborted|readonly') loop/btrfs errors"

# 3. shrink: delete the big files, shrink the inner fs online to 768 MiB, punch the image's tail
rm -f $S/mnt-alice/big $S/mnt-alice/big2; sync -f $S/mnt-alice/keep
btrfs filesystem sync $S/mnt-alice
before=$(alloc_of $f); ub=$(used)
target=$((768<<20))
a=$(date +%s.%N)
btrfs filesystem resize $target $S/mnt-alice; rc=$?
b=$(date +%s.%N)
fallocate -p -o $target -l $((300*1024*1024*1024 - target)) $f || { log "punch failed with the outer partition full; freeing some metadata (5000 small files) and retrying"; find $OM/fill/meta -type f | head -5000 | xargs rm -f; sync; fallocate -p -o $target -l $((300*1024*1024*1024 - target)) $f; }; sync
c=$(date +%s.%N)
log "shrink to 768 MiB rc=$rc in $(echo "$b - $a" | bc)s, punch $(echo "$c - $b" | bc)s; image allocated $(mib $before) -> $(mib $(alloc_of $f)) MiB; outer used $(mib $ub) -> $(mib $(used)) MiB"
log "kernel: $(dmesg | grep -ciE 'critical space|io error|aborted|readonly') loop/btrfs errors"
echo after-shrink > $S/mnt-alice/last; sync -f $S/mnt-alice/last; log "write after shrink, syncfs rc=$?"
umount $S/mnt-alice; log "umount rc=$?"
mount -o $INNEROPTS /dev/mapper/adf-alice $S/mnt-alice || exit 1
[ "$(sha256sum < $S/mnt-alice/keep)" = "$sha_keep" ] && log "keep intact" || log "keep DAMAGED"
[ -f $S/mnt-alice/last ] && log "last write present" || log "last write LOST"
btrfs scrub start -B $S/mnt-alice 2>&1 | grep -iE 'summary|error' | head -2
log "kernel at the end: $(dmesg | grep -ciE 'critical space|io error|aborted|readonly') loop/btrfs errors"
