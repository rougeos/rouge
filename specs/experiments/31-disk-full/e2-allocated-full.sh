#!/bin/bash
# E2: a fully allocated (fallocate) NOCOW image on a full outer partition, data and metadata.
# Mode A: inner btrfs mounted without discard (allocation kept while open).
# Mode B: inner btrfs mounted with discard=async (the inner punches holes in its own allocation).
# SNAP=1: snapshot the images' subvolume before filling (as an OS-level snapshot would).
# Usage: e2-allocated-full.sh nodiscard|discard
. "$(dirname "$0")/lib.sh"
trap teardown EXIT
MODE=$1
setup_outer 4G
f=$(make_image alice 2G)
fallocate -l 2G $f
log "image allocated: $(mib $(alloc_of $f)) MiB"
if [ $MODE = discard ]; then INNEROPTS=compress=zstd:1,discard=async; else INNEROPTS=compress=zstd:1,nodiscard; fi
export INNEROPTS
open_image alice
dd if=/dev/urandom of=$S/mnt-alice/keep bs=1M count=50 status=none; sync
sha_keep=$(sha256sum < $S/mnt-alice/keep)
[ "${SNAP:-0}" = 1 ] && btrfs subvolume snapshot -r $H $OM/homes-snap >/dev/null && log "took a read-only snapshot of the images' subvolume"
fill_outer
log "outer free $(mib $(outer_free)) MiB; image allocated $(mib $(alloc_of $f)) MiB"
dmesg -c >/dev/null
fails=0
for round in 1 2 3 4 5; do
  # data churn: fill most of the inner fs, delete, write again (overwrites of
  # prealloc'd and already-written regions), small files (inner metadata), a snapshot.
  for k in 1 2 3; do
    dd if=/dev/urandom of=$S/mnt-alice/churn$k bs=1M count=400 status=none 2>/dev/null || log "round $round: write churn$k failed rc=$?"
  done
  mkdir -p $S/mnt-alice/small$round
  for i in $(seq 1 3000); do echo "$round $i" > $S/mnt-alice/small$round/$i || { log "small write failed"; break; }; done
  btrfs subvolume snapshot -r $S/mnt-alice $S/mnt-alice/snap$round >/dev/null 2>&1 || log "inner snapshot failed"
  sync -f $S/mnt-alice/keep || { log "round $round: syncfs FAILED"; fails=$((fails+1)); }
  rm -f $S/mnt-alice/churn*; btrfs subvolume delete $S/mnt-alice/snap$round >/dev/null 2>&1
  sync -f $S/mnt-alice/keep || { log "round $round: syncfs after delete FAILED"; fails=$((fails+1)); }
  sleep 3
  ro=$(grep mnt-alice /proc/mounts | grep -c ' ro,')
  log "round $round: inner ro=$ro image allocated $(mib $(alloc_of $f)) MiB, inner avail $(df -B1M --output=avail $S/mnt-alice | tail -1) MiB"
  [ $ro = 1 ] && break
done
log "loop/btrfs errors in kernel log: $(dmesg | grep -ciE 'critical space|io error|aborted|forced readonly')"
dmesg | grep -iE 'critical space|aborted|forced readonly' | head -3
echo last > $S/mnt-alice/last; sync -f $S/mnt-alice/last
close_image alice; log "umount rc=$?"
rm -rf $OM/fill; sync
MKFS=0 INNEROPTS=compress=zstd:1 open_image alice
[ "$(sha256sum < $S/mnt-alice/keep)" = "$sha_keep" ] && log "keep intact" || log "keep DAMAGED"
[ -f $S/mnt-alice/last ] && log "last write present" || log "last write LOST"
btrfs scrub start -B $S/mnt-alice 2>&1 | grep -iE 'error|summary' | head -3
close_image alice
