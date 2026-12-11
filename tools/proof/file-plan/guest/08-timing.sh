#!/usr/bin/env bash
# Guest, step 8 and step 7 (who may snapshot): sign-in time, I/O inside the LUKS home vs
# outside, and whether the user can snapshot user/ without root.
#   08-timing.sh USER PW
set -uo pipefail
u=$1; pw=$2; H=/home/$u
OUT=/opt/proof/results; exec > >(tee -a "$OUT/08-timing.log") 2>&1
ms() { echo $(( ($(date +%s%N)-$1)/1000000 )); }
uss() { sshpass -p "$pw" ssh -o StrictHostKeyChecking=no -o PubkeyAuthentication=no \
        -o PreferredAuthentications=password,keyboard-interactive "$u@localhost" "$@"; }
unlock() { mountpoint -q $H/user && { mount -o remount,bind,rw $H; umount $H/apps $H/config $H/user; }; umount /run/proof/$u-fsroot 2>/dev/null; true; }
echo "== unprivileged snapshot of user/ by the user (no root helper)"
uss "btrfs subvolume snapshot -r ~/user ~/user/.snap-test 2>&1; btrfs subvolume delete ~/user/.snap-test 2>&1 | tail -1" | sed 's/^/  /'
uss "btrfs subvolume snapshot -r ~/user ~/apps/snap-test 2>&1; btrfs subvolume delete ~/apps/snap-test 2>&1 | tail -1" | sed 's/^/  /'
echo "== I/O throughput: fio, 1 GiB file, direct I/O, inside the LUKS home vs /var/tmp (same disk, no LUKS)"
for d in $H/user /var/tmp; do
  for spec in "read:1M" "write:1M" "randread:4k" "randwrite:4k"; do
    rw=${spec%:*}; bs=${spec#*:}
    r=$(fio --name=t --filename=$d/fio.tput --size=1G --rw=$rw --bs=$bs --direct=1 --ioengine=libaio \
        --iodepth=16 --runtime=15 --time_based --output-format=json 2>/dev/null | python3 -c "
import json,sys; j=json.load(sys.stdin)['jobs'][0]; k='read' if 'read' in '$rw' else 'write'
print(f\"{j[k]['bw']/1024:.0f} MiB/s {j[k]['iops']:.0f} IOPS\")")
    echo "  $d $rw bs=$bs: $r"
  done
  rm -f $d/fio.tput
done
echo "== sign-in: homectl activate/deactivate, 3 rounds"
unlock; homectl deactivate $u
for i in 1 2 3; do
  t=$(date +%s%N); PASSWORD="$pw" homectl activate $u </dev/null; a=$(ms $t)
  t=$(date +%s%N); homectl deactivate $u; d=$(ms $t)
  echo "  round $i: activate ${a} ms, deactivate ${d} ms"
done
echo "== sign-in over ssh with a password (PAM + homed activation + first command), 3 rounds"
for i in 1 2 3; do
  t=$(date +%s%N); uss true; echo "  ssh sign-in round $i: $(ms $t) ms"; sleep 2
  for k in $(seq 30); do homectl inspect $u | grep -q 'State: active' || break; sleep 1; done
  homectl deactivate $u 2>/dev/null
done
