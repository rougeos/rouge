#!/usr/bin/env bash
# Guest, step 1 (third part): the layout homed accepts. homed derives its idmapped
# mount from the on-disk owner of the home's top directory, so a root-owned top
# directory breaks every file below it (01b). Here the top directory stays owned
# by the user and is made immutable (chattr +i) instead. Which homed operations
# survive that, and does a root helper that lifts +i around them work?
#   01c-immutable.sh U PW NEWPW
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/01c-immutable.log") 2>&1
u=$1; pw=$2; npw=$3; H=/home/$u
act() { PASSWORD="$1" timeout 60 homectl activate "$u" </dev/null; echo "activate rc=$?"; }
x() { echo "+ $*"; "$@" </dev/null; echo "[rc=$?]"; }
echo "== $(date -u +%T) $u"
homectl inspect "$u" | grep -q 'State: active' || act "$pw"
for d in apps config user; do [ -e $H/$d ] || btrfs subvolume create $H/$d >/dev/null; chown $u:$u $H/$d; chmod 700 $H/$d; done
rm -f $H/.bash_logout $H/.bash_profile $H/.bashrc
chmod 755 $H; x chattr +i $H; ls -la $H; lsattr -d $H
echo "-- user cannot add, rename, remove, chmod in the root:"
runuser -u $u -- touch $H/.x; runuser -u $u -- mv $H/user $H/u2; runuser -u $u -- chmod 777 $H
echo "-- deactivate / activate with +i set:"
x homectl deactivate $u; act "$pw"; lsattr -d $H
echo "-- homectl update while ACTIVE, +i set (homed rewrites ~/.identity):"
x homectl update $u --real-name="Changed One"
echo "-- same while INACTIVE, +i set:"
x homectl deactivate $u
PASSWORD="$pw" x homectl update $u --real-name="Changed Two"
act "$pw"; homectl inspect $u | grep -E 'Real Name|State'
echo "-- root helper lifts +i around the operation (password change while active):"
x chattr -i $H
PASSWORD="$pw" NEWPASSWORD="$npw" x homectl passwd $u
x chattr +i $H
x homectl deactivate $u; act "$npw"; homectl inspect $u | grep -E 'State|Passwords'
journalctl -u systemd-homed --since "-5min" --no-pager | grep -E 'Failed|failed|identity' | tail -10
