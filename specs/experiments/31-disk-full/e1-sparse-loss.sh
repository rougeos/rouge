#!/bin/bash
# E1: reproduce the silent loss with a sparse image on a full outer partition.
. "$(dirname "$0")/lib.sh"
trap teardown EXIT
setup_outer 4G
f=$(make_image alice 4G)
open_image alice
dd if=/dev/urandom of=$S/mnt-alice/before bs=1M count=100 status=none; sync
log "image allocated after 100M: $(mib $(alloc_of $f)) MiB; outer free $(mib $(outer_free)) MiB"
fill_outer
log "outer free now $(mib $(outer_free)) MiB"
dmesg -c >/dev/null
dd if=/dev/urandom of=$S/mnt-alice/after bs=1M count=200 status=none; log "dd write rc=$?"
log "inner df says: $(df -B1M --output=avail $S/mnt-alice | tail -1) MiB available"
sync -f $S/mnt-alice/after; log "syncfs rc=$?"
grep -q ' ro,' <(grep mnt-alice /proc/mounts) && log "inner is READ-ONLY" || log "inner still rw"
dmesg | grep -iE 'btrfs|loop|critical|I/O' | head -8
close_image alice; log "umount rc=$?"
MKFS=0 INNEROPTS=ro open_image alice 2>&1 | tail -1; ls -la $S/mnt-alice/ 2>/dev/null; close_image alice 2>/dev/null
rm -rf $OM/fill; sync; log "outer space freed: $(mib $(outer_free)) MiB"
MKFS=0 open_image alice
ls -la $S/mnt-alice/
close_image alice
