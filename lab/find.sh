#!/usr/bin/env bash
# Lab helper: is the test machine still at the address in build/lab/host? It
# looks for its hardware address (build/lab/mac) from the KVM, which sits on
# the same network: every address there is pinged, and one counts only if the
# machine answers at it. It changes nothing.
#
#   lab/find.sh           prints one word: same, other or none
#   lab/find.sh --write   and with "other" writes the new address to build/lab/host
#
# An address is never printed. The KVM's own SSH login is used, with KVM_HOST
# and KVM_PASS from the repo's gitignored .env.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
if [ -n "${LAB_FIND_ASKPASS:-}" ]; then # ssh asks this script for the password
  set -a; . "$root/.env" > /dev/null; set +a
  printf '%s\n' "$KVM_PASS"; exit
fi
[ $# = 0 ] || [ "$*" = --write ] || { echo "usage: $0 [--write]" >&2; exit 2; }
set -a; . "$root/.env" > /dev/null; set +a
kvm="${KVM_HOST#*://}"; kvm="${kvm%%/*}"
mac="$(tr 'A-F' 'a-f' < "$root/build/lab/mac" | tr -d ' \n')"
old="$(cat "$root/build/lab/host")"
[[ $mac =~ ^([0-9a-f]{2}:){5}[0-9a-f]{2}$ && $old =~ ^([0-9]+\.){3}[0-9]+$ ]] ||
  { echo "$0: build/lab/mac or build/lab/host does not hold an address" >&2; exit 2; }
found="$(LAB_FIND_ASKPASS=1 SSH_ASKPASS="$root/lab/find.sh" SSH_ASKPASS_REQUIRE=force \
  ssh -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile="$root/build/lab/known_hosts.kvm" \
    -o PubkeyAuthentication=no -o NumberOfPasswordPrompts=1 -o LogLevel=ERROR -o ConnectTimeout=8 "root@$kvm" "
      for i in \$(seq 254); do ping -c1 -W1 ${old%.*}.\$i > /dev/null 2>&1 & done; wait
      for a in \$(grep -i '$mac' /proc/net/arp | cut -d' ' -f1); do
        ping -c1 -W2 \$a > /dev/null 2>&1 && echo \$a; done; true" < /dev/null)" ||
  { echo "$0: the KVM did not let us look" >&2; exit 1; }
case $'\n'"$found"$'\n' in
  $'\n\n') echo none ;;
  *$'\n'"$old"$'\n'*) echo same ;;
  *) echo other
     if [ "$*" = --write ]; then printf '%s\n' "${found##*$'\n'}" > "$root/build/lab/host"; fi ;;
esac
