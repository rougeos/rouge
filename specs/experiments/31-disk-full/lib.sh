# Shared helpers for the disk-full experiments. Sourced by each eN-*.sh script.
# Runs as root inside the OrbStack machine. Everything lives under $S.
set -u
S=/var/tmp/adf-scratch
OUT=$S/outer.img        # the outer partition, as a sparse file
OM=$S/outer             # where the outer btrfs is mounted
H=$OM/@homes            # the images' subvolume
mkdir -p $S $OM

log() { echo "[$(date +%T.%N | cut -c1-12)] $*"; }

# setup_outer SIZE: a fresh outer btrfs of SIZE (e.g. 8G) with @homes
setup_outer() {
  rm -f $OUT; truncate -s "$1" $OUT
  mkfs.btrfs -q -f $OUT >/dev/null
  OLOOP=$(losetup --find --show $OUT)
  mount -o discard=async $OLOOP $OM
  btrfs subvolume create $H >/dev/null
  log "outer: $1 on $OLOOP"
}

# make_image NAME SIZE: an empty NOCOW file of apparent SIZE
make_image() {
  local f=$H/$1.home
  touch $f; chattr +C $f; truncate -s "$2" $f
  echo $f
}

# open_image NAME [mkfs-extra]: loop + dm-crypt (random key) + btrfs, mounted at $S/mnt-NAME
open_image() {
  local n=$1 f=$H/$1.home
  local l; l=$(losetup --find --show $f)
  local sec; sec=$(blockdev --getsz $l)
  [ -f $S/key-$n ] || head -c 64 /dev/urandom | od -An -tx1 | tr -d ' \n' > $S/key-$n
  local key; key=$(cat $S/key-$n)
  dmsetup create adf-$n --table "0 $sec crypt aes-xts-plain64 $key 0 $l 0 2 allow_discards sector_size:4096"
  dmsetup mknodes adf-$n
  if [ "${MKFS:-1}" = 1 ]; then mkfs.btrfs -q -f -K -L $n /dev/mapper/adf-$n >/dev/null; fi
  mkdir -p $S/mnt-$n
  mount -o ${INNEROPTS:-compress=zstd:1,discard=async} /dev/mapper/adf-$n $S/mnt-$n || { echo "MOUNT FAILED"; echo "$l" > $S/loop-$n; exit 1; }
  echo "$l" > $S/loop-$n
}

close_image() {
  local n=$1
  umount $S/mnt-$n 2>/dev/null; local rc=$?
  dmsetup remove adf-$n 2>/dev/null || dmsetup remove --force adf-$n
  losetup -d $(cat $S/loop-$n) 2>/dev/null
  return $rc
}

# fill_outer: fill the outer fs (data, then metadata with small files) until ENOSPC
fill_outer() {
  mkdir -p $OM/fill
  local i=0
  while fallocate -l 64M $OM/fill/big$i 2>/dev/null; do i=$((i+1)); done
  while fallocate -l 1M $OM/fill/mid$i 2>/dev/null; do i=$((i+1)); done
  dd if=/dev/zero of=$OM/fill/tail bs=4k 2>/dev/null
  # metadata: files with large xattrs until ENOSPC
  python3 -I $(dirname ${BASH_SOURCE[0]})/fillmeta.py $OM/fill/meta; local j=done
  sync
  log "outer filled: $i preallocations, $j small files"
}

outer_free() { btrfs filesystem usage -b $OM 2>/dev/null | awk '/Free \(estimated\)/{print $3}'; }
alloc_of() { du -B1 "$1" | cut -f1; }   # bytes allocated to a file
mib() { echo $(( $1 / 1048576 )); }

teardown() {
  for m in $S/mnt-*; do [ -d "$m" ] && umount -l "$m" 2>/dev/null; done
  for d in $(dmsetup ls 2>/dev/null | awk '/^adf-/{print $1}'); do dmsetup remove --force $d; done
  for lf in $S/loop-*; do [ -f "$lf" ] && losetup -d $(cat $lf) 2>/dev/null; rm -f $lf; done
  umount $OM 2>/dev/null || umount -l $OM
  for l in $(losetup -j $OUT | cut -d: -f1); do losetup -d $l; done
  for l in $(losetup -a | grep adf-scratch | cut -d: -f1); do losetup -d $l; done
  rm -f $OUT $S/key-*; rmdir $S/mnt-* 2>/dev/null
  log "teardown done; loops left: $(losetup -a | grep -c adf-scratch), maps left: $(dmsetup ls | grep -c adf-)"
}
