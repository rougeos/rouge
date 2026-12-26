#!/bin/sh
# Integrity test G23, inside the machine: idle sleep's system half (D166,
# D430). Run as a unit of its own, with every sign-in ended, the console's too,
# since each keeps the computer awake. logind's two minutes are 8 s here, the
# image's times 14 s, the suspend is a stand-in that notes itself, and the
# compositor is a sign-in of type wayland whose idle hint this script sets.
# Writes "name=ok" or "name=fail" to /run/g23/result, and its evidence to
# /run/g23/log. A step that sets up and fails ends the run.
set -u
d=/run/g23
mkdir -p $d
exec >$d/log 2>&1
: >$d/result
: >$d/slept
rm -f $d/watch
area=/var/lib/rouge/area/services/sleep
history=$area/history
wait_file=/run/rouge/sleep/idle-after
defaults=/usr/lib/rouge/idle-times.d
socket=/run/rouge-idle-guard/socket

must() {
    "$@" && return
    echo "setup=fail" >>$d/result
    echo "--- setup: $* failed"
    exit 1
}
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
# Nothing sleeps for 20 s, well over twice the two minutes' stand-in.
stays() { n=$(slept); sleep 20; [ "$(slept)" = "$n" ]; }
# Waits up to 10 s for the file to say $1.
says() {
    i=0
    until grep -qx "$1" $wait_file 2>/dev/null; do
        [ $i -lt 10 ] || return 1
        sleep 1
        i=$((i + 1))
    done
}
why_is() { sleep 2; tail -n 1 $history; tail -n 1 $history | grep -q " why=$1\$"; }
sessions() { loginctl list-sessions --no-legend | awk '{print $1}'; }
sign_in() { systemd-run --collect --unit="g23-$1" -p PAMName=login -E XDG_SESSION_TYPE="$1" -E XDG_SESSION_CLASS=user sleep 900 && sleep 3; }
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
# A call of com.rougeos.Sleep by a person, in a sign-in of their own.
as() {
    who=$1 method=$2
    shift 2
    systemd-run --quiet --collect --wait --pipe -p PAMName=login -p User="$who" \
        varlinkctl call --json=short $socket "com.rougeos.Sleep.$method" "$@" 2>&1
}
says_in() { echo "$2" | grep -q -- "$1"; }

gettys=$(systemctl list-units --plain --no-legend --state=active 'getty@*' 'serial-getty@*' | awk '{print $1}')
restore() {
    # Nothing orders a sleep while the stand-in goes.
    systemctl stop rouge-idle-guard.socket rouge-idle-guard g23-watch g23-wayland g23-tty g23-hold 2>/dev/null
    rm -rf /run/systemd/logind.conf.d/90-g23.conf /run/systemd/system/rouge-idle-guard.service.d/90-g23.conf
    rm -f $area/times
    umount $defaults 2>/dev/null
    systemctl daemon-reload
    systemctl restart systemd-logind
    rm -f /run/systemd/system/systemd-suspend.service.d/90-g23.conf
    systemctl daemon-reload
    systemctl start rouge-idle-guard.socket rouge-idle-guard
    userdel g23plain 2>/dev/null
    systemctl unmask --runtime $gettys
    systemctl start $gettys
}
# The line the test waits for on the machine's console.
done_word() { restore; echo "g23: done" >/dev/console; }
trap done_word EXIT
start=$(date +%s)
logind_wait() {
    printf '[Login]\nIdleActionSec=%s\n' "$1" >/run/systemd/logind.conf.d/90-g23.conf
    systemctl restart systemd-logind
}

check image_says_never says never
must mountpoint -q /var/lib/rouge/area
must systemctl is-active -q rouge-idle-guard
pid=$(systemctl show -p MainPID --value rouge-idle-guard)
must mount -t tmpfs -o mode=0755 g23 $defaults
printf 'battery=14\nplugged=14\n' >$defaults/70-g23.conf
must mkdir -p /run/systemd/logind.conf.d /run/systemd/system/systemd-suspend.service.d /run/systemd/system/rouge-idle-guard.service.d
printf '[Login]\nIdleActionSec=8s\n' >/run/systemd/logind.conf.d/90-g23.conf
printf '[Service]\nExecStart=\nExecStart=/bin/sh -c "echo >>/run/g23/slept"\n' >/run/systemd/system/systemd-suspend.service.d/90-g23.conf
must systemctl daemon-reload
must systemctl mask --runtime $gettys
must systemctl stop $gettys
for s in $(sessions); do loginctl terminate-session "$s"; done
# The guard is not reloaded: it has to notice the new logind itself.
must systemctl restart systemd-logind
check logind_restart_noticed says 6
check same_guard [ "$(systemctl show -p MainPID --value rouge-idle-guard)" = "$pid" ]
loginctl list-sessions --no-pager
check the_file [ "$(stat -c '%a %U' $wait_file)" = '644 root' ]

must sign_in wayland
must [ -n "$(graphical)" ]
must idle false
check in_use_stays stays

n=$(slept)
must idle true
check idle_sleeps sleeps $((n + 1)) 25
check why_idle why_is idle
# Nobody touches anything after that wake: the hint simply stays.
check nobody_sleeps_again sleeps $((n + 2)) 25
check why_nobody why_is nobody
must idle false
sleep 3

n=$(slept)
must systemctl suspend
check hand_sleeps sleeps $((n + 1)) 15
check hand_has_no_why why_is ''

must systemd-run --collect --unit=g23-hold systemd-inhibit --what=idle --mode=block sleep 300
sleep 2
must idle true
check inhibitor_holds stays
n=$(slept)
must systemctl stop g23-hold
sleep 4
check inhibitor_gone_not_at_once [ "$(slept)" = "$n" ]
check inhibitor_gone_sleeps sleeps $((n + 1)) 25
must idle false
sleep 3

must sign_in tty
must idle true
check console_stays stays
n=$(slept)
must systemctl stop g23-tty
check console_gone_sleeps sleeps $((n + 1)) 25
must idle false
sleep 3

printf '[Service]\nRestart=no\n' >/run/systemd/system/rouge-idle-guard.service.d/90-g23.conf
must systemctl daemon-reload
must idle true
must systemctl kill -s KILL rouge-idle-guard
check killed_stays stays
check killed_no_file [ ! -e $wait_file ]
rm /run/systemd/system/rouge-idle-guard.service.d/90-g23.conf
must idle false
must systemctl daemon-reload
systemctl reset-failed rouge-idle-guard
must systemctl start rouge-idle-guard
must says 6

must useradd -M g23plain
must systemd-run --quiet --collect --unit=g23-watch -p StandardOutput=file:$d/watch \
    varlinkctl call --more --json=short $socket com.rougeos.Sleep.Watch '{}'
sleep 2
check person_reads says_in '"battery":14,"plugged":14,"may_set":false' "$(as g23plain GetTimes '{}')"
check person_may_not_set says_in NotAllowed "$(as g23plain SetTimes '{"plugged":1800}')"
check admin_may says_in '"may_set":true' "$(as dev GetTimes '{}')"
# The same administrator, from a sandbox with both of Flatpak's marks.
box="echo '[Application]' | systemd-run --user --scope --quiet --unit=app-flatpak-org.g23.Box-1.scope \
bwrap --tmpfs / --ro-bind /usr /usr --ro-bind /etc /etc --ro-bind /run /run --symlink usr/bin /bin --symlink usr/lib /lib \
--symlink usr/lib64 /lib64 --proc /proc --dev /dev --ro-bind-data 9 /.flatpak-info varlinkctl call --json=short $socket"
boxed() { systemd-run --quiet --collect --wait --pipe -p PAMName=login -p User=dev sh -c "$box com.rougeos.Sleep.$1 '$2' 9<&0" 2>&1; }
r=$(boxed GetTimes '{}')
echo "$r"
check sandbox_reads says_in '"may_set":false' "$r"
r=$(boxed SetTimes '{"plugged":1800}')
echo "$r"
check sandbox_may_not_set says_in NotAllowed "$r"

must idle true
as dev SetTimes '{"plugged":0}'
check never_said says never
check never_stays stays
# A wake that nobody follows, with never and the hint still true.
n=$(slept)
must systemctl suspend
check never_wake_sleeps sleeps $((n + 2)) 25
check never_wake_why why_is nobody
must idle false
sleep 3
as dev SetTimes '{"plugged":300}'
check one_time_is_set says 292
check the_other_stays grep -qx plugged=300 $area/times
sleep 1
check watcher_is_told sh -c "grep -q '\"plugged\":0,' $d/watch && grep -q '\"plugged\":300,' $d/watch"
cat $d/watch
echo 'battery=1' >$area/times
systemctl reload rouge-idle-guard
check bad_setting_is_never says never
rm -f $area/times
systemctl reload rouge-idle-guard
must says 6

must logind_wait infinity
sleep 3
busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager IdleActionUSec
check infinity_says_never says never
as dev SetTimes '{"plugged":600}'
sleep 2
check infinity_with_a_time_says_never says never
must idle true
n=$(slept)
must systemctl suspend
must sleeps $((n + 1)) 15
check infinity_stays stays
must idle false
echo "took $(($(date +%s) - start)) s"

systemctl status --no-pager rouge-idle-guard | tail -n 8
journalctl -b --no-pager -u rouge-idle-guard | tail -n 20
echo "finished=ok" >>$d/result
