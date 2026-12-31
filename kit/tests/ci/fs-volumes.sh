#!/usr/bin/env bash
# The lasting identity of items (`identify_entries`, crates/core/src/fs/identity.rs) on volumes of
# their own, which a test cannot mount: what a volume mounted again answers for the same items, and
# for one made again under its name; then the checks of every file operation (crates/core/src/fs*) on
# btrfs and ext4, with FAT and exFAT beside them; then what holding an item does on a volume that is
# unmounted, mounted again, read only, and pulled out. On GitHub's runner, after the unit-rust suite, whose test program and example it runs in
# the suite's container; the volumes are images mounted by the runner.
#
#   kit/tests/ci/fs-volumes.sh      # needs sudo, docker and the box started (box.sh)
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
image=$(docker inspect -f '{{.Image}}' kit-box)
dir=$(mktemp -d); t0=$SECONDS; failed=0
unmount() { mountpoint -q "$dir/$1" && sudo umount "$dir/$1"; }
hang=
puller=
trap '[ -z "$hang" ] || { sudo umount -l "$dir/hangs"; sudo kill "$hang"; } || true
  [ -z "$puller" ] || kill "$puller" 2>/dev/null || true
  unmount pull || true; [ ! -e /dev/mapper/kit-pull ] || sudo dmsetup remove --force kit-pull || true
  [ -z "${loop:-}" ] || sudo losetup -d "$loop" || true
  for v in btrfs ext4 exfat vfat ntfs small disk; do unmount $v || true; done; rm -rf "$dir"' EXIT

check() { # check NAME yes|no SEEN
  if [ "$2" = yes ]; then echo "PASS fs-volumes.$1: $3"; else echo "FAIL fs-volumes.$1: $3"; failed=$((failed + 1)); fi
}
identified() { grep -cE ': [0-9a-f]{36,}$' <<<"$1" || true; } # of ANSWER: how many have an identity
same() { if [ "$1" = "$2" ]; then echo yes; else echo no; fi; }
differ() { if [ -n "$1" ] && [ -n "$2" ] && [ "$1" != "$2" ]; then echo yes; else echo no; fi; }
# A container for each look: one started earlier does not see a volume mounted since.
inside() { docker run --rm --network none -u "$(id -u):$(id -g)" -v "$repo:/src" -v "$dir:/v" -w /v "$image" "$@"; }
identify() { inside /src/kit/target/debug/examples/identify "$@"; }
of() { sed -n "s/^$2: \([0-9a-f]\{36,\}\)$/\1/p" <<<"$1"; } # of ANSWER NAME: its identity, if it has one
mount_() { sudo mount -o loop "$dir/$1.img" "$dir/$1" ${2:+-o "$2"}; }

missing=()
command -v mkfs.btrfs >/dev/null || missing+=(btrfs-progs)
command -v mkfs.exfat >/dev/null || missing+=(exfatprogs)
command -v mkfs.vfat >/dev/null || missing+=(dosfstools)
command -v mkntfs >/dev/null || missing+=(ntfs-3g)
[ ${#missing[@]} = 0 ] || sudo apt-get install -y -q --no-install-recommends "${missing[@]}" >/dev/null

for fs in btrfs ext4; do
  mkdir "$dir/$fs"; truncate -s 256M "$dir/$fs.img"; "mkfs.$fs" -q "$dir/$fs.img"
  mount_ "$fs"; sudo chown "$(id -u):$(id -g)" "$dir/$fs"
  echo one >"$dir/$fs/a"; mkdir "$dir/$fs/folder"; echo one >"$dir/$fs/last"
  first=$(identify "$fs" a folder last)
  check "$fs.identified" "$(same "$(identified "$first")" 4)" "$(tr '\n' ' ' <<<"$first")"
  unmount "$fs"; mount_ "$fs"
  again=$(identify "$fs" a folder last)
  check "$fs.mounted-again.the-same" "$(same "4 $first" "$(identified "$again") $again")" "$(tr '\n' ' ' <<<"$again")"
  # The last one made, gone, and the volume mounted again: btrfs then gives its number again.
  number=$(stat -c %i "$dir/$fs/last"); rm "$dir/$fs/last"
  unmount "$fs"; mount_ "$fs"
  echo one >"$dir/$fs/last"
  other=$(identify "$fs" last)
  check "$fs.made-again.another" "$(differ "$(of "$first" last)" "$(of "$other" last)")" "number $number, then $(stat -c %i "$dir/$fs/last"); $(tail -1 <<<"$other")"
done
sudo btrfs subvolume snapshot "$dir/btrfs" "$dir/btrfs/snapshot" >/dev/null
here=$(identify btrfs a) restored=$(identify btrfs/snapshot a)
check btrfs.snapshot.another "$(differ "$(of "$here" a)" "$(of "$restored" a)")" "$(tr '\n' ' ' <<<"$here $restored")"

# Sticks: their file systems make an item's number up at each mount.
sticks=
for fs in exfat vfat; do
  mkdir "$dir/$fs"; truncate -s 64M "$dir/$fs.img"; "mkfs.$fs" "$dir/$fs.img" >/dev/null
  # As a desktop mounts a stick: the person's own, and FAT's names in UTF-8.
  options="uid=$(id -u)"; [ $fs = vfat ] && options+=,utf8
  if ! why=$(mount_ "$fs" "$options" 2>&1); then
    echo "UNJUDGED fs-volumes.$fs.unavailable: this runner does not mount it: $why"; continue
  fi
  sticks+=${sticks:+:}/v/$fs
  echo one >"$dir/$fs/a"
  answer=$(identify "$fs" a none)
  check "$fs.unavailable" "$(same "$(grep -c 'cannot prove which item it is$' <<<"$answer")" 2)" "$(tr '\n' ' ' <<<"$answer")"
  check "$fs.not-there.missing" "$(same "$(tail -1 <<<"$answer")" "none: the item is not there")" "$(tail -1 <<<"$answer")"
done

# NTFS, which the kernel's own driver mounts, as the base does. Small: a check fills it.
ntfs=
mkdir "$dir/ntfs"; truncate -s 64M "$dir/ntfs.img"; mkntfs -q -F -Q "$dir/ntfs.img" >/dev/null
if why=$(sudo mount -t ntfs3 -o "loop,uid=$(id -u),gid=$(id -g),iocharset=utf8" "$dir/ntfs.img" "$dir/ntfs" 2>&1); then
  ntfs=/v/ntfs
else
  echo "UNJUDGED fs-volumes.ntfs.unavailable: this runner does not mount it: $why"
fi

# A volume that a copy fills.
mkdir "$dir/small"; truncate -s 16M "$dir/small.img"; mkfs.ext4 -q "$dir/small.img"; mount_ small
sudo chown "$(id -u):$(id -g)" "$dir/small"

# A disk that one check alone writes to: what a copy counts is held against the disk's own statistics.
mkdir "$dir/disk"; truncate -s 128M "$dir/disk.img"
mkfs.ext4 -q -E lazy_itable_init=0,lazy_journal_init=0 "$dir/disk.img"; mount_ disk
sudo chown "$(id -u):$(id -g)" "$dir/disk"

# A mount that never answers: a file system whose program reads no question. Whatever looks into it
# waits until it is unmounted, `mountpoint` and `ls` too.
mkdir "$dir/hangs"
sudo python3 -c '
import ctypes, os, sys, time
at, uid, gid = sys.argv[1:]
fuse = os.open("/dev/fuse", os.O_RDWR)
options = f"fd={fuse},rootmode=40000,user_id={uid},group_id={gid},allow_other"
libc = ctypes.CDLL(None, use_errno=True)
if libc.mount(b"hangs", at.encode(), b"fuse", 0, options.encode()):
    sys.exit("no mount that hangs: " + os.strerror(ctypes.get_errno()))
time.sleep(600)' "$dir/hangs" "$(id -u)" "$(id -g)" &
hang=$!
for _ in $(seq 50); do ! grep -q " $dir/hangs " /proc/mounts || break; sleep 0.1; done
check hangs.mounted "$(grep -q " $dir/hangs " /proc/mounts && echo yes || echo no)" "a mount that does not answer"

# The unit-rust suite's test program, in the folder it was built in.
program='for f in $(ls -t /src/kit/target/debug/deps/kit_core-* | grep -v "\.d$"); do
  if [ -x "$f" ] && "$f" --list 2>/dev/null | grep -q "^fs::identity::"; then exec "$f" "$@"; fi
done; echo "no test program of kit-core"; exit 1'

# Every file operation's own checks, and that of a new name chosen in a dialog, with btrfs (a person's
# home) and then ext4 as the temporary folder they work in.
for fs in btrfs ext4; do
  out=$(inside env TMPDIR="/v/$fs" KIT_FS_VOLUMES="/v/$fs" KIT_FS_SMALL=/v/small KIT_FS_DISK=/v/disk KIT_FS_HANGS=/v/hangs KIT_FS_STICKS="$sticks" \
    KIT_FS_SUBVOLUME=/v/btrfs:snapshot \
    bash -c "$program" test fs:: file_requests::choice::tests::on_any_disk --nocapture 2>&1) && ok=yes || ok=no
  grep -E "^/v/.*(numbers|names in|identities)|^Way |^full in|^on a (stick|disk|mount|subvolume)|^held [0-9]|^a new name in|skipped" <<<"$out" || true
  [ $ok = yes ] || { grep -A3 'panicked at' <<<"$out" || true; tail -60 <<<"$out"; }
  check "$fs.all-checks" "$ok" "$(grep -E '^test result' <<<"$out" || echo 'no result')"
done
# Holds on a volume that is unmounted, mounted again and read only. The check mounts it itself, in a
# container that may: a mount made out here is one of the container's own too, which this one's
# unmount would not find busy.
own=
for fs in vfat exfat; do
  mkdir "$dir/own-$fs"; truncate -s 64M "$dir/own-$fs.img"; "mkfs.$fs" "$dir/own-$fs.img" >/dev/null
  own+=${own:+:}/v/own-$fs.img=/v/own-$fs
done
out=$(docker run --rm --privileged --network none -u 0 -v /dev:/dev -v "$repo:/src" -v "$dir:/v" -w /v "$image" \
  env KIT_FS_OWN="$own" bash -c "$program" test fs::held::tests::a_volume_of_its_own --exact --nocapture 2>&1) && ok=yes || ok=no
grep -E "^on a mount" <<<"$out" || true
[ $ok = yes ] || tail -40 <<<"$out"
check holds.own-volume "$([ $ok = yes ] && [ "$(grep -c '^on a mount' <<<"$out")" = 6 ] && echo yes || echo no)" "$(grep -E '^test result' <<<"$out" || echo 'no result')"

# Which folders of an external disk an app is given: the test makes its mounts in a namespace of
# its own, which the suites' container refuses, and takes the btrfs snapshot above for a subvolume. Root
# there is nobody to the runner's own files, so the way to the volume is opened to all.
chmod o+x "$dir"
out=$(docker run --rm --privileged --network none -u 0 -v "$repo:/src" -v "$dir:/v" -w /v "$image" \
  env KIT_MOUNTS=needed KIT_FS_SUBVOLUME=/v/btrfs:snapshot bash -c "$program" test file_requests::choice::tests::an_external_disk_is_never_given_whole --exact --nocapture 2>&1) && ok=yes || ok=no
[ $ok = yes ] || tail -40 <<<"$out"
check disk.never-whole "$([ $ok = yes ] && grep -q '^test result: ok. 1 passed' <<<"$out" && echo yes || echo no)" "$(grep -E '^test result' <<<"$out" | tail -1)"

# NTFS: its type number, the names that Windows does not allow, and its room.
if [ -n "$ntfs" ]; then
  out=$(inside env KIT_FS_NTFS="$ntfs" bash -c "$program" test fs::tests::on_ntfs --exact --nocapture 2>&1) && ok=yes || ok=no
  grep -E "^on ntfs" <<<"$out" || true
  [ $ok = yes ] || tail -40 <<<"$out"
  check ntfs.names-and-room "$([ $ok = yes ] && grep -q '^on ntfs' <<<"$out" && echo yes || echo no)" "$(grep -E '^test result' <<<"$out" || echo 'no result')"
fi

# A folder opened below an open one: a mount under it, and another disk that comes to the same path.
below=
for fs in btrfs ext4 vfat exfat; do
  for n in a b; do truncate -s 256M "$dir/below-$fs-$n.img"; "mkfs.$fs" "$dir/below-$fs-$n.img" >/dev/null; done
  below+=${below:+:}/v/below-$fs-a.img=/v/below-$fs-b.img=/v/below-$fs
done
out=$(docker run --rm --privileged --network none -u 0 -v /dev:/dev -v "$repo:/src" -v "$dir:/v" -w /v "$image" \
  env KIT_FS_BELOW="$below" bash -c "$program" test fs::below::tests::a_volume_replaced_at_its_path --exact --nocapture 2>&1) && ok=yes || ok=no
grep -E "^below " <<<"$out" || true
[ $ok = yes ] || tail -40 <<<"$out"
check below.replaced-volume "$([ $ok = yes ] && [ "$(grep -c '^below ' <<<"$out")" = 4 ] && echo yes || echo no)" "$(grep -E '^test result' <<<"$out" || echo 'no result')"

# Removing from a Trash with a folder and a file mounted inside the item: root in a container that
# may mount.
for fs in btrfs ext4; do
  out=$(docker run --rm --privileged --network none -u 0 -v "$repo:/src" -v "$dir:/v" -w /v "$image" \
    env KIT_TRASH_MOUNTS_IN="/v/$fs" bash -c "$program" test fs::remove::tests::what_is_mounted_inside_is_left_alone --exact --nocapture 2>&1) && ok=yes || ok=no
  grep -E "^mounts inside" <<<"$out" || true
  [ $ok = yes ] || tail -40 <<<"$out"
  check "$fs.remove.mounts-inside" "$([ $ok = yes ] && grep -q '^mounts inside' <<<"$out" && echo yes || echo no)" "$(grep -E '^test result' <<<"$out" || echo 'no result')"
done

# A Trash on a volume with no room left: a folder still goes (T2889).
for fs in ext4 btrfs; do
  mkdir "$dir/full-$fs"; truncate -s 200M "$dir/full-$fs.img"; "mkfs.$fs" -q "$dir/full-$fs.img"
  sudo mount -o loop "$dir/full-$fs.img" "$dir/full-$fs"; sudo chown "$(id -u):$(id -g)" "$dir/full-$fs"
  out=$(inside env KIT_TRASH_FULL="/v/full-$fs" bash -c "$program" test fs::remove::tests::on_a_full_volume_a_folder_still_goes --exact --nocapture 2>&1) && ok=yes || ok=no
  check "$fs.remove.full-volume" "$([ $ok = yes ] && grep -q '^full volume' <<<"$out" && echo yes || echo no)" "$(grep -E '^full volume|^test result|panicked' <<<"$out" | tr '\n' ' ' || echo 'no result')"
  sudo umount "$dir/full-$fs"
done

# TEMPORARY, reverted before landing: the removal's time and the clock, on volumes of their own.
release=${program//target\/debug/target\/release}
for fs in btrfs ext4; do
  mkdir "$dir/m-$fs"; truncate -s 6G "$dir/m-$fs.img"
  if [ $fs = ext4 ]; then mkfs.ext4 -q -N 900000 "$dir/m-$fs.img"; else mkfs.btrfs -q "$dir/m-$fs.img"; fi
  sudo mount -o loop "$dir/m-$fs.img" "$dir/m-$fs"; sudo chown "$(id -u):$(id -g)" "$dir/m-$fs"
  inside env TMPDIR="/v/m-$fs" KIT_FS_VOLUMES="/v/m-$fs" bash -c "$release" test fs::remove::tests::nothing_changed_after_the_start_has_an_earlier_time --exact --nocapture 2>&1 | grep -E "^clock on|panicked|test result" || true
  inside env KIT_TRASH_MEASURE="/v/m-$fs" bash -c "$release" test fs::remove::tests::measure --ignored --exact --nocapture 2>&1 | grep -E "MEASURE|panicked|test result" || true
  sudo umount "$dir/m-$fs"
done

# A disk pulled out while a copy writes to it: a device in front of the image that from then on
# answers every read and write with an error.
for fs in vfat exfat; do
  mkdir -p "$dir/pull" "$dir/word"; rm -f "$dir/word/now" "$dir/word/done"
  truncate -s 128M "$dir/pull-$fs.img"; "mkfs.$fs" "$dir/pull-$fs.img" >/dev/null
  loop=$(sudo losetup --find --show "$dir/pull-$fs.img"); sectors=$(sudo blockdev --getsz "$loop")
  sudo dmsetup create kit-pull --table "0 $sectors linear $loop 0"
  sudo mount -o "uid=$(id -u)" /dev/mapper/kit-pull "$dir/pull"
  ( until [ -e "$dir/word/now" ]; do sleep 0.1; done
    sudo dmsetup suspend --noflush --nolockfs kit-pull
    sudo dmsetup load kit-pull --table "0 $sectors error"
    sudo dmsetup resume kit-pull
    touch "$dir/word/done" ) &
  puller=$!
  out=$(inside env TMPDIR=/v/ext4 KIT_FS_PULLED=/v/pull KIT_FS_PULL=/v/word \
    bash -c "$program" test fs::copy::tests::a_disk_pulled_out_while_it_is_written --exact --nocapture 2>&1) && ok=yes || ok=no
  grep -E "^on a disk pulled out" <<<"$out" || true
  [ $ok = yes ] || tail -40 <<<"$out"
  check "$fs.pulled-out" "$([ $ok = yes ] && grep -q '^on a disk pulled out' <<<"$out" && echo yes || echo no)" "$(grep -E '^test result' <<<"$out" || echo 'no result')"
  kill "$puller" 2>/dev/null || true; puller=
  unmount pull; sudo dmsetup remove kit-pull; sudo losetup -d "$loop"; loop=
done
echo "fs-volumes.sh: $((SECONDS - t0)) s, $failed failed"
exit "$failed"
