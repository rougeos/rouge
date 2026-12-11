#!/usr/bin/env bash
# Guest, step 7 restore: one file and a whole tree from a snapshot in the history area,
# by reflink; also through a container's bind mount and an idmapped mount.
#   07-restore.sh USER PW FSROOT [containers]   (containers: only the container part)
set -uo pipefail
u=$1; pw=$2; FSROOT=$3
OUT=/opt/proof/results; exec > >(tee -a "$OUT/07-restore.log") 2>&1
H=/home/$u; HIST=$FSROOT/history; S=$HIST/restore-src-$$
ms() { echo $(( ($(date +%s%N)-$1)/1000000 )); }
uss() { sshpass -p "$pw" ssh -o StrictHostKeyChecking=no -o PubkeyAuthentication=no \
        -o PreferredAuthentications=password,keyboard-interactive "$u@localhost" "$@"; }
btrfs subvolume snapshot -r $FSROOT/$u/user $S >/dev/null
echo "big file: $(du -h --apparent-size $S/bench/big.img | cut -f1)"
if [ "${4:-}" != containers ]; then
echo "== damage, then restore one file (the 3 GiB image) by reflink, root, host paths"
dd if=/dev/urandom of=$H/user/bench/big.img bs=1M count=1 conv=notrunc status=none
t=$(date +%s%N); cp --reflink=always $S/bench/big.img $H/user/bench/big.img.restored && mv $H/user/bench/big.img.restored $H/user/bench/big.img; echo "restore big.img: $(ms $t) ms"
cmp $S/bench/big.img $H/user/bench/big.img && echo "identical"
echo "== restore one small file"
echo damaged > $H/user/bench/src/m00/p00/f000001.txt
t=$(date +%s%N); cp --reflink=always -p $S/bench/src/m00/p00/f000001.txt $H/user/bench/src/m00/p00/f000001.txt; echo "restore small file: $(ms $t) ms"
cmp $S/bench/src/m00/p00/f000001.txt $H/user/bench/src/m00/p00/f000001.txt && echo identical
echo "== restore a whole tree (src/, 200,000 files) as a reflinked copy"
rm -rf $H/user/bench/src.restored
t=$(date +%s%N); cp -a --reflink=always $S/bench/src $H/user/bench/src.restored; sync; echo "cp -a --reflink 200k files: $(ms $t) ms"
diff -rq $S/bench/src $H/user/bench/src.restored | head -3; echo "diff done"
rm -rf $H/user/bench/src.restored
echo "== restore the whole user/ subvolume by swapping in a writable snapshot (root helper, user signed out of agents)"
t=$(date +%s%N); btrfs subvolume snapshot $S $FSROOT/$u/user.new >/dev/null; echo "writable snapshot: $(ms $t) ms (the swap itself is two renames on the raw view; not done here, user/ is mounted)"
btrfs subvolume delete $FSROOT/$u/user.new >/dev/null
fi
echo "== through a rootless container (keep-id): snapshot bind-mounted read-only, user/ read-write"
# the raw view is owned by 65534 on disk (homed idmaps it); give the snapshot the same idmap
uid=$(id -u $u); gid=$(id -g $u)
mkdir -p /run/proof/snapview; mount --bind -o ro,X-mount.idmap="u:65534:$uid:1 g:65534:$gid:1" $S /run/proof/snapview
ls -ln /run/proof/snapview | head -2
uss "podman run --rm --userns=keep-id -v /run/proof/snapview:/snap:ro -v $H/user:$H/user localhost/proof-flatpak sh -c 't=\$(date +%s%N); cp --reflink=always /snap/bench/big.img $H/user/big.ctr && echo \"in-container reflink of 3 GiB: \$(( (\$(date +%s%N)-t)/1000000 )) ms\"; stat -c \"owner %u\" $H/user/big.ctr'" 2>&1 | tail -3
echo "== through a rootful --userns=auto container with an idmapped mount"
podman run --rm --userns=auto --user $(id -u $u):$(id -g $u) \
  --mount "type=bind,src=$S,dst=/snap,ro=true,idmap=uids=@65534-$(id -u $u)-1;gids=@65534-$(id -g $u)-1" \
  --mount "type=bind,src=$FSROOT/$u/user,dst=$H/user,idmap=uids=@65534-$(id -u $u)-1;gids=@65534-$(id -g $u)-1" \
  registry.fedoraproject.org/fedora:45 sh -c "t=\$(date +%s%N); cp --reflink=always /snap/bench/big.img $H/user/big.idm && echo \"idmapped reflink of 3 GiB: \$(( (\$(date +%s%N)-t)/1000000 )) ms\"" 2>&1 | tail -3
stat -c 'host view owner %U' $H/user/big.idm 2>&1
echo "shared extents (reflinks share data): $(btrfs filesystem du -s $H/user/bench/big.img $H/user/big.* 2>/dev/null | tail -4 | awk '{print $1,$2,$3,$4}' | tr '\n' ';')"
rm -f $H/user/big.ctr $H/user/big.idm; umount /run/proof/snapview
btrfs subvolume delete $S >/dev/null
