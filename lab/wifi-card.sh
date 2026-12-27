#!/bin/bash
# Lab helper: the Wi-Fi helper (wpa_supplicant) under its own user (T2201), with
# the machine's own card: does it find the networks that it finds as it comes,
# without our settings? The image may have those settings or not.
#
#   lab/wifi-card.sh          runs it on the lab machine; about two minutes
#   lab/wifi-card.sh print    prints what it would run there
#
# It lists the networks near by three times: with the helper as it comes, under
# its own user, and there again after Wi-Fi was off and on. It joins nothing: where
# a Wi-Fi network is saved, or Wi-Fi is off, it stops before it does anything. The
# wired network is not touched. At the end, also when the connection breaks,
# it takes its files away and starts the helper as it was; all of them are in
# memory, so a restart of the machine brings everything back too.
#
# It prints counts, never the name or the address of a network. Exit status 0:
# the same base stations were found, but for a few at the edge.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"

guest() {
  # The image's own files, for an image that does not have them yet.
  printf 'unit_file=%q\n' "$(cat "$root/os/files/network/50-rouge-wifi.conf")"
  printf 'user_file=%q\n' "$(cat "$root/os/files/network/sysusers/rouge-wifi.conf")"
  cat <<'GUEST'
unit=wpa_supplicant.service
folder=/run/systemd/system/$unit.d
# By this name it stands in the place of the image's own.
drop=$folder/50-rouge-wifi.conf
bus=/etc/dbus-1/system.d/zz-rouge-wifi-card.conf
found=/run/rouge-wifi-card

die() { echo "wifi-card: $*" >&2; exit 2; }

runs() {  # the user that the helper runs as
  local pid
  pid=$(systemctl show -P MainPID $unit)
  if [ "$pid" = 0 ]; then echo "not running"; else id -nu "$(awk '/^Uid/ {print $2}' "/proc/$pid/status")"; fi
}

again() {  # the unit's settings are read again, and the helper started again
  systemctl daemon-reload
  busctl call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig >/dev/null
  since=$(date '+%F %T')
  systemctl restart $unit || echo "  the helper did not start"
}

ask() {  # PATH INTERFACE PROPERTY...: of the helper itself
  busctl get-property fi.w1.wpa_supplicant1 "/fi/w1/wpa_supplicant1$1" "fi.w1.wpa_supplicant1$2" "${@:3}" 2>/dev/null
}

paths() { grep -o '/[A-Z][A-Za-z]*/[0-9/A-Za-z]*'; }

look() {  # NAME: every base station that three looks find, into a file; and what the log says
  local i path at begun=$SECONDS
  for i in $(seq 40); do
    for at in $(ask '' '' Interfaces | paths); do
      [ "$(ask "$at" .Interface Ifname)" != "s \"$card\"" ] || path=$at
    done
    [ -z "${path:-}" ] || break
    sleep 0.5
  done
  for i in 1 2 3; do
    busctl call fi.w1.wpa_supplicant1 "/fi/w1/wpa_supplicant1$path" fi.w1.wpa_supplicant1.Interface Scan 'a{sv}' 1 Type s active >/dev/null 2>&1
    sleep 7
    # The kernel remembers what was near for a while: only what was heard
    # since this look began counts.
    for at in $(ask "$path" .Interface BSSs | paths); do
      ask "$at" .BSS BSSID Frequency Age | tr '\n' ' ' | awk -v most=$((SECONDS - begun)) \
        'NF == 12 && $12 < most { print $3 "." $4 "." $5 "." $6 "." $7 "." $8, ($10 < 3000 ? "2.4" : $10 < 5925 ? "5" : "6") }'
    done
  done | sort -u > "$found/$1"
  echo "$1: the helper runs as $(runs)"
  echo "  base stations: $(wc -l < "$found/$1"), by band: $(cut -d' ' -f2 "$found/$1" | sort | uniq -c | awk '{ printf "%s%s GHz %d", (NR > 1 ? ", " : ""), $2, $1 }')"
  echo "  the log's lines about something that failed:"
  journalctl -q -o cat -u $unit --since "$since" | grep -iE "denied|not permitted|read-only|can(not|'t) open|fail|error" \
    | sed -E 's/([0-9a-f]{2}:){5}[0-9a-f]{2}/(address)/g; s/ssid=.*/ssid=(name)/I' | sort | uniq -c | head -20 | sed 's/^/  /'
}

compare() {  # NAME: against the first list
  local all missing bands
  all=$(wc -l < "$found/as-it-comes")
  missing=$(comm -23 "$found/as-it-comes" "$found/$1" | wc -l)
  bands=$(comm -23 <(cut -d' ' -f2 "$found/as-it-comes" | sort -u) <(cut -d' ' -f2 "$found/$1" | sort -u) | tr '\n' ' ')
  echo "$1: $missing of the first list's $all are not in it, $(comm -13 "$found/as-it-comes" "$found/$1" | wc -l) are new"
  [ "$all" -gt 0 ] || { echo "  the first list is empty: this says nothing"; ok=no; }
  [ -z "$bands" ] || { echo "  nothing at all in a band where the first list has some: $bands"; ok=no; }
  [ $((missing * 4)) -le "$all" ] || { echo "  more than a quarter is missing"; ok=no; }
}

put_back() {
  local now
  rm -f "$drop" "$bus"
  rmdir "$folder" 2>/dev/null
  [ -z "$made_folder" ] || rmdir "${bus%/*}" 2>/dev/null
  again
  [ -z "$made_user" ] || sed -i '/^rouge-wifi:/d' /etc/passwd /etc/group /etc/shadow /etc/gshadow
  nmcli radio wifi on
  rm -rf "$found"
  sleep 2
  now=$(runs)
  if [ "$now" = "$was" ] && [ "$(systemctl show -P DropInPaths $unit)" = "$drops" ] && [ "$(nmcli radio wifi)" = enabled ]; then
    echo "put back: the helper runs as $now, as before"
  else
    echo "NOT AS BEFORE: the helper runs as $now, before it was $was. A restart of the machine brings it back"
    exit 1
  fi
}

main() {
  export LC_ALL=C
  # It goes on to its end when the connection breaks.
  trap '' PIPE HUP
  card=$(ls -d /sys/class/net/*/phy80211 2>/dev/null | cut -d/ -f5 | head -1)
  [ -n "$card" ] || die "no Wi-Fi card"
  [ "$(nmcli radio wifi)" = enabled ] || die "Wi-Fi is off"
  ! nmcli -g TYPE connection show | grep -q wireless || die "a Wi-Fi network is saved here, which would be left and joined"
  [ ! -e "$drop" ] && [ ! -e "$bus" ] || die "something is left of an earlier run: restart the machine first"
  echo "the card: $(basename "$(readlink "/sys/class/net/$card/device/driver")"), $(uname -r)"
  ok=yes made_user='' made_folder=''
  was=$(runs) drops=$(systemctl show -P DropInPaths $unit)
  trap put_back EXIT
  mkdir -p "$found" "$folder"
  [ -d "${bus%/*}" ] || { mkdir -p "${bus%/*}"; made_folder=yes; }
  grep -q '^rouge-wifi:' /etc/passwd || { made_user=yes; printf '%s\n' "$user_file" | systemd-sysusers -; }
  printf '%s\n' '<busconfig>' '<policy user="root"><allow own="fi.w1.wpa_supplicant1"/></policy>' \
    '<policy user="rouge-wifi"><allow own="fi.w1.wpa_supplicant1"/></policy>' '</busconfig>' > "$bus"
  ln -s /dev/null "$drop"
  again
  look as-it-comes
  rm "$drop"
  printf '%s\n' "$unit_file" > "$drop"
  again
  look own-user
  nmcli radio wifi off
  sleep 3
  nmcli radio wifi on
  look own-user-after-off-and-on
  compare own-user
  compare own-user-after-off-and-on
  echo "the same networks under its own user: $ok"
  [ $ok = yes ]
}
main
exit
GUEST
}

case "${1:-}" in
  print) guest ;;
  "") guest | "$root/lab/ssh.sh" 'bash -s' ;;
  *) sed -n '2,/^set -eu/{/^set -eu/d;s/^# \{0,1\}//;p;}' "$0" >&2; exit 2 ;;
esac
