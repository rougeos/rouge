#!/bin/bash
# E5: time fallocate and hole punching of NOCOW image files, 1 to 64 GiB, on a 70 GiB outer btrfs.
# fallocate only writes metadata, so the sparse outer file grows by megabytes, not gigabytes.
. "$(dirname "$0")/lib.sh"
trap teardown EXIT
setup_outer 70G
meta() { btrfs filesystem usage -b $OM | awk '/^Metadata,/{getline; print $0}' | head -1; btrfs filesystem df -b $OM | awk -F'used=' '/Metadata/{print $2}'; }
t() { local a b; a=$(date +%s.%N); "$@"; b=$(date +%s.%N); echo "$b - $a" | bc; }
for g in 1 4 16 64; do
  f=$(make_image t$g ${g}G)
  sync; drop=$(t sync)
  tf=$(t fallocate -l ${g}G $f)
  ts=$(t sync)
  ext=$(filefrag $f | awk '{print $2}')
  m=$(btrfs filesystem df -b $OM | awk -F'used=' '/^Metadata/{print $2}')
  tp=$(t fallocate -p -o 0 -l ${g}G $f)
  ts2=$(t sync)
  log "${g} GiB: fallocate ${tf}s (+sync ${ts}s), $ext extents, outer metadata used now $m bytes; punch all ${tp}s (+sync ${ts2}s); allocated after punch $(mib $(alloc_of $f)) MiB"
  rm -f $f; sync
done
# 16 GiB in 1 MiB steps (small extents), to see the cost of bounding extent size
f=$(make_image steps 16G)
a=$(date +%s.%N)
python3 -I - $f <<'EOF'
import os, sys
fd = os.open(sys.argv[1], os.O_RDWR)
step = 1 << 20
for off in range(0, 16 << 30, step):
    os.posix_fallocate(fd, off, step)
os.close(fd)
EOF
sync; b=$(date +%s.%N)
log "16 GiB in 1 MiB steps: $(echo "$b - $a" | bc)s, $(filefrag $f | awk '{print $2}') extents, outer metadata used $(btrfs filesystem df -b $OM | awk -F'used=' '/^Metadata/{print $2}')"
a=$(date +%s.%N); fallocate -p -o 0 -l 16G $f; sync; b=$(date +%s.%N)
log "punch all of it: $(echo "$b - $a" | bc)s"
log "outer backing file on the machine's disk: $(du -h $OUT | cut -f1)"
