#!/bin/sh
# Integrity test G23, inside the machine: idle sleep's system half (D166,
# D430). Run as a unit of its own, with every sign-in ended, the console's too,
# since each keeps the computer awake. logind's wait is 8 s here, the suspend
# is a stand-in that notes itself, and the compositor is a sign-in of type
# wayland whose idle hint this script sets. Writes "name=ok" or "name=fail"
# to /run/g23/result, and its evidence to /run/g23/log.
set -u
d=/run/g23
mkdir -p $d
exec >$d/log 2>&1
: >$d/result
: >$d/slept
area=/var/lib/rouge/area/services/sleep
history=$area/history
wait_file=/run/rouge/sleep/idle-after

check() {
    name=$1
    shift
    if "$@"; then echo "$name=ok" >>$d/result; else echo "$name=fail" >>$d/result; fi
    echo "--- $name: $(tail -n 1 $d/result), slept $(slept)"
}
slept() { wc -l <$d/slept; }
# Waits up to $2 s for the count of sleeps to reach $1.
sleeps() {
    i=0
    while [ "$(slept)" -lt "$1" ]; do
        [ $i -lt "$2" ] || return 1
        sleep 1
        i=$((i + 1))
    done
}
# Nothing sleeps for 20 s, well over twice logind's wait.
stays() { n=$(slept); sleep 20; [ "$(slept)" = "$n" ]; }
holds() { systemd-inhibit --list --no-pager --no-legend 2>/dev/null | grep -q "Rouge.*idle"; }
not_holds() { ! holds; }
sessions() { loginctl list-sessions --no-legend | awk '{print $1}'; }
sign_in() { systemd-run --collect --unit="g23-$1" -p PAMName=login -E XDG_SESSION_TYPE="$1" -E XDG_SESSION_CLASS=user sleep 600; sleep 3; }
graphical() {
    for s in $(sessions); do
        [ "$(loginctl show-session "$s" -p Type --value)" = wayland ] && echo "$s" && return
    done
}
# The stand-in compositor's word.
idle() {
    path=$(busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager GetSession s "$(graphical)" | cut -d'"' -f2)
    busctl call org.freedesktop.login1 "$path" org.freedesktop.login1.Session SetIdleHint b "$1"
}

gettys=$(systemctl list-units --plain --no-legend --state=active 'getty@*' 'serial-getty@*' | awk '{print $1}')
restore() {
    rm -rf /run/systemd/logind.conf.d/90-g23.conf /run/systemd/system/systemd-suspend.service.d/90-g23.conf
    rm -f $area/times
    systemctl daemon-reload
    systemctl restart systemd-logind
    systemctl stop g23-wayland g23-tty 2>/dev/null
    systemctl reload rouge-idle-guard
    systemctl unmask --runtime $gettys
    systemctl start $gettys
}
trap restore EXIT

check image_says_never sh -c "grep -qx never $wait_file"
mkdir -p /run/systemd/logind.conf.d /run/systemd/system/systemd-suspend.service.d
printf '[Login]\nIdleAction=suspend\nIdleActionSec=8s\n' >/run/systemd/logind.conf.d/90-g23.conf
printf '[Service]\nExecStart=\nExecStart=/bin/sh -c "echo >>/run/g23/slept"\n' >/run/systemd/system/systemd-suspend.service.d/90-g23.conf
systemctl daemon-reload
# The record has made it at this start; where nothing has yet, we do.
mkdir -p -m 700 $area
printf 'battery=12\nplugged=12\n' >$area/times
systemctl mask --runtime $gettys
systemctl stop $gettys
for s in $(sessions); do loginctl terminate-session "$s"; done
# A restart: logind sets up its idle action only as it starts.
systemctl restart systemd-logind
sleep 3
systemctl reload rouge-idle-guard
sleep 2
loginctl list-sessions --no-pager
check the_file sh -c "grep -qx 4 $wait_file && [ \"\$(stat -c '%a %U' $wait_file)\" = '644 root' ]"
check nobody_signed_in_holds holds
check nobody_signed_in_stays stays

sign_in wayland
check graphical_lets_go not_holds
idle false
check in_use_stays stays
# The session's unit takes the word back of a compositor that has ended.
idle true
/usr/libexec/rouge-test/session/session-down root
check ended_takes_it_back stays

idle true
check idle_sleeps sleeps $(($(slept) + 1)) 25
idle false
sleep 2
tail -n 1 $history
check why_idle sh -c "tail -n 1 $history | grep -q ' why=idle$'"
# At a wake the compositor says "not idle" and at once "idle".
idle true
check nobody_sleeps_again sleeps $(($(slept) + 1)) 25
idle false
sleep 2
tail -n 1 $history
check why_nobody sh -c "tail -n 1 $history | grep -q ' why=nobody$'"

sign_in tty
check console_holds holds
idle true
check console_stays stays
n=$(slept)
systemctl stop g23-tty
check console_gone_sleeps sleeps $((n + 1)) 25
idle false

systemctl stop rouge-idle-guard
sleep 2
check stopped_no_file sh -c "[ ! -e $wait_file ]"
check stopped_holds sh -c "systemctl is-active -q rouge-idle-hold.service"
idle true
check stopped_stays stays
idle false
systemctl start rouge-idle-guard
sleep 2
check started_stands_down sh -c "! systemctl is-active -q rouge-idle-hold.service && grep -qx 4 $wait_file"

# The call (com.rougeos.Sleep), by a person, then by an administrator (dev is
# in wheel). The sleeping is checked above, so logind is left as it is.
as() {
    who=$1 method=$2
    shift 2
    systemd-run --quiet --collect --wait --pipe -p PAMName=login -p User="$who" \
        varlinkctl call --json=short /run/rouge-idle-guard/socket "com.rougeos.Sleep.$method" "$@" 2>&1
}
useradd -M g23plain
check person_reads sh -c 'echo "$1" | grep -q "\"battery\":12,\"plugged\":12"' - "$(as g23plain GetTimes '{}')"
check person_may_not_set sh -c 'echo "$1" | grep -q NotAllowed' - "$(as g23plain SetTimes '{"battery":600,"plugged":1800}')"
systemd-run --quiet --collect --unit=g23-watch -p StandardOutput=file:$d/watch \
    varlinkctl call --more --json=short /run/rouge-idle-guard/socket com.rougeos.Sleep.Watch '{}'
sleep 2
as dev SetTimes '{"battery":600,"plugged":0}'
sleep 2
check admin_sets sh -c "grep -qx plugged=never $area/times && grep -qx never $wait_file"
as dev SetTimes '{"battery":600,"plugged":300}'
sleep 2
check set_reaches_the_file grep -qx 292 $wait_file
check watcher_is_told sh -c "grep -q '\"plugged\":0}' $d/watch && grep -q '\"plugged\":300}' $d/watch"
cat $d/watch
systemctl stop g23-watch
userdel g23plain

systemctl status --no-pager rouge-idle-guard | tail -n 8
journalctl -b --no-pager -u rouge-idle-guard -u rouge-sleep-record | tail -n 20
