#!/usr/bin/env bash
# Guest, step 1 (fourth part): read-only home root enforced by mounts only, so
# nothing persists on disk: after activation a root helper bind-mounts apps/,
# config/, user/ onto themselves and remounts the home root read-only. Before
# any homed operation that writes ~/.identity it lifts that, and re-applies after.
#   01d-rofs.sh U PW NEWPW
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/01d-rofs.log") 2>&1
u=$1; pw=$2; npw=$3; H=/home/$u
x() { echo "+ $*"; "$@" </dev/null; echo "[rc=$?]"; }
act() { PASSWORD="$1" timeout 60 homectl activate "$u" </dev/null; echo "activate rc=$?"; }
lock_root() {   # what the session helper does after activation
  for d in apps config user; do mountpoint -q $H/$d || mount --bind $H/$d $H/$d; done
  mount -o remount,bind,ro $H
}
unlock_root() { # before a homed operation, and at sign-out
  mount -o remount,bind,rw $H
  for d in apps config user; do umount $H/$d 2>/dev/null; done
}
echo "== $(date -u +%T) $u"
homectl inspect $u | grep -q 'State: active' || act "$pw"
for d in apps config user; do [ -e $H/$d ] || btrfs subvolume create $H/$d >/dev/null; chown $u:$u $H/$d; chmod 700 $H/$d; done
rm -f $H/.bash_logout $H/.bash_profile $H/.bashrc; chmod 755 $H
x lock_root; findmnt -R -o TARGET,OPTIONS $H | cut -c1-60
echo "-- the user and root, writing in the root:"
runuser -u $u -- touch $H/.x; touch $H/.x; runuser -u $u -- mv $H/user $H/u2; runuser -u $u -- touch $H/user/ok && echo "user/ writable"
echo "-- homed deactivate with the submounts still in place:"
t0=$(date +%s%N); x homectl deactivate $u; echo "deactivate $(( ($(date +%s%N)-t0)/1000000 )) ms"
findmnt -R $H; ls /dev/mapper; homectl inspect $u | grep State
act "$pw"; x lock_root
echo "-- homectl update with the root read-only (expected to fail, and must not damage anything):"
x homectl update $u --real-name="Changed RO"
homectl inspect $u | grep -E 'Real Name|State'
echo "-- the helper protocol: unlock, operate, lock"
x unlock_root
x homectl update $u --real-name="Changed RW"
PASSWORD="$pw" NEWPASSWORD="$npw" x homectl passwd $u
x lock_root
x unlock_root; x homectl deactivate $u
act "$npw"; homectl inspect $u | grep -E 'Real Name|State|Passwords'
journalctl -u systemd-homed --since "-5min" --no-pager | grep -E 'Failed|failed' | tail -10
