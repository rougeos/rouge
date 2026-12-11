#!/usr/bin/env bash
# Guest, step 1 (fifth part; spec 04 proof step 3): with homed's host-side record copy
# and blob directory gone (an empty "cards/"), can the user still sign in from the
# image alone? What does `homectl adopt` need?
#   01e-adopt.sh U PW
set -uo pipefail
OUT=/opt/proof/results; exec > >(tee -a "$OUT/01e-adopt.log") 2>&1
u=$1; pw=$2
homectl inspect $u | grep -q 'State: active' && { mountpoint -q /home/$u/user && { mount -o remount,bind,rw /home/$u; umount /home/$u/{apps,config,user}; }; homectl deactivate $u; }
echo "== $(date -u +%T) remove host copies"
homectl unregister $u; echo "unregister rc=$?"
ls /var/lib/systemd/home/ /var/cache/systemd/home/
homectl list
echo "== adopt the image"
homectl adopt /home/$u.home; echo "adopt rc=$?"
homectl list; homectl inspect $u | grep -E 'State|Real|Storage'
echo "== sign in from the image alone"
t=$(date +%s%N); PASSWORD="$pw" timeout 90 homectl activate $u </dev/null; echo "activate rc=$? $(( ($(date +%s%N)-t)/1000000 )) ms"
homectl inspect $u | grep -E 'State|Real|Local Sig|Service'
ls /var/lib/systemd/home/ /var/cache/systemd/home/
journalctl -u systemd-homed -n 30 --no-pager | grep -iE "fixat|sign|adopt|accept" | tail -6
homectl deactivate $u
