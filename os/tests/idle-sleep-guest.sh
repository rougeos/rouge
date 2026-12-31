#!/bin/sh
# Integrity test G23, inside the machine: idle sleep's system half (D166,
# D430). Run as a unit of its own, with every sign-in ended, the console's too,
# since each keeps the computer awake. logind's two minutes are 8 s here, the
# image's times 14 s, the suspend is a stand-in that notes itself, and the
# compositor is a sign-in of type wayland whose idle hint this script sets.
# Who may change the times is asked anew each time: g23admin loses the right
# while a program of theirs watches, and that program asks for a change.
# Writes "name=ok" or "name=fail" to /run/g23/result, and its evidence to
# /run/g23/log. A step that sets up and fails ends the run.
set -u
d=/run/g23
mkdir -p $d
exec >$d/log 2>&1
: >$d/result
: >$d/slept
rm -f $d/watch $d/taken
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
# Nothing sleeps for 12 s, half as long again as the two minutes' stand-in.
stays() { n=$(slept); sleep 12; [ "$(slept)" = "$n" ]; }
# After something against a sleep ended: not before the wait, then a sleep.
after_wait() {
    n=$(slept)
    sleep 5
    [ "$(slept)" = "$n" ] && sleeps $((n + 1)) 20
}
# Waits up to 10 s for the file to say $1.
says() {
    i=0
    until grep -qx "$1" $wait_file 2>/dev/null; do
        [ $i -lt 10 ] || return 1
        sleep 1
        i=$((i + 1))
    done
}
# The record's last line, one written since `mark`, says why=$1.
mark() { lines=$(cat $history 2>/dev/null | wc -l); }
why_is() {
    sleep 2
    tail -n 1 $history
    [ "$(wc -l <$history)" -gt "$lines" ] && tail -n 1 $history | grep -q " why=$1\$"
}
# A sleep by hand, and at its wake the desktop's word: not idle, at once idle.
by_hand() {
    n=$(slept)
    must systemctl suspend
    must sleeps $((n + 1)) 15
    sleep 2
    mark
    must idle false
    must idle true
}
hint_is() {
    i=0
    until [ "$(busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager IdleHint)" = "b $1" ]; do
        [ $i -lt 15 ] || return 1
        sleep 1
        i=$((i + 1))
    done
}
sessions() { loginctl list-sessions --no-legend | awk '{print $1}'; }
sign_in() {
    name=$1
    # A console has a terminal: logind tells its idle time by it.
    set -- --collect --unit="g23-$name" -p PAMName=login -E XDG_SESSION_TYPE="$name" -E XDG_SESSION_CLASS=user
    [ "$name" != tty ] || set -- "$@" -p TTYPath=/dev/tty9 -p StandardInput=tty
    systemd-run "$@" sleep 900 && sleep 3
}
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

# Somebody at a console, who goes again: the last wake is forgotten.
forget() {
    must sign_in tty
    must systemctl stop g23-tty
    sleep 2
}

gettys=$(systemctl list-units --plain --no-legend --state=active 'getty@*' 'serial-getty@*' | awk '{print $1}')
restore() {
    # Nothing orders a sleep while the stand-in goes.
    systemctl stop rouge-idle-guard.socket rouge-idle-guard g23-watch g23-wayland g23-tty g23-hold 2>/dev/null
    rm -rf /run/systemd/logind.conf.d/90-g23.conf /run/systemd/system/rouge-idle-guard.service.d/90-g23.conf
    rm -f $area/times
    umount $defaults /sys/power/suspend_stats/success 2>/dev/null
    systemctl daemon-reload
    systemctl restart systemd-logind
    rm -f /run/systemd/system/systemd-suspend.service.d/90-g23.conf
    systemctl daemon-reload
    systemctl start rouge-idle-guard.socket rouge-idle-guard
    userdel g23plain 2>/dev/null
    userdel g23admin 2>/dev/null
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

check image_says_a_time says 1680
must mountpoint -q /var/lib/rouge/area
# The stand-in suspend counts its successes as the kernel does, in a file laid
# over the kernel's; while fail is there, it counts none.
echo 0 >$d/success
rm -f $d/fail
cat >$d/suspend <<'END'
echo >>/run/g23/slept
read -r n </run/g23/success
[ -e /run/g23/fail ] || echo $((n + 1)) >/run/g23/success
END
must mount --bind $d/success /sys/power/suspend_stats/success
must systemctl restart rouge-idle-guard
must systemctl is-active -q rouge-idle-guard
pid=$(systemctl show -p MainPID --value rouge-idle-guard)
must mount -t tmpfs -o mode=0755 g23 $defaults
printf 'battery=14\nplugged=14\n' >$defaults/70-g23.conf
must mkdir -p /run/systemd/logind.conf.d /run/systemd/system/systemd-suspend.service.d /run/systemd/system/rouge-idle-guard.service.d
printf '[Login]\nIdleActionSec=8s\n' >/run/systemd/logind.conf.d/90-g23.conf
printf '[Service]\nExecStart=\nExecStart=/bin/sh /run/g23/suspend\n' >/run/systemd/system/systemd-suspend.service.d/90-g23.conf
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
mark
must idle true
check idle_sleeps sleeps $((n + 1)) 25
check why_idle why_is idle
# The desktop's word at that wake, which nobody follows.
mark
must idle false
must idle true
check nobody_sleeps_again sleeps $((n + 2)) 25
check why_nobody why_is nobody
must idle false
sleep 3

n=$(slept)
mark
must systemctl suspend
check hand_sleeps sleeps $((n + 1)) 15
check hand_has_no_why why_is ''

must systemd-run --collect --unit=g23-hold systemd-inhibit --what=idle --mode=block sleep 300
sleep 2
must idle true
check inhibitor_holds stays
must systemctl stop g23-hold
check inhibitor_gone_waits after_wait
must idle false
sleep 1
# One taken and given back within a second, shortly before the moment.
n=$(slept)
must idle true
sleep 6
must systemd-inhibit --what=idle --mode=block sleep 0.3
sleep 5
check brief_inhibitor_starts_again [ "$(slept)" = "$n" ]
must sleeps $((n + 1)) 15
must idle false
sleep 3

must sign_in tty
must idle true
check console_hint_true hint_is true
check console_stays stays
must systemctl stop g23-tty
check console_gone_waits after_wait
must idle false
sleep 3

printf '[Service]\nRestart=no\n' >/run/systemd/system/rouge-idle-guard.service.d/90-g23.conf
must systemctl daemon-reload
must idle true
must systemctl kill -s KILL rouge-idle-guard
check killed_stays stays
check killed_no_file [ ! -e $wait_file ]
rm /run/systemd/system/rouge-idle-guard.service.d/90-g23.conf
must systemctl daemon-reload
systemctl reset-failed rouge-idle-guard
# With the hint already true.
must systemctl start rouge-idle-guard
check restarted_waits after_wait
must idle false
must says 6

# An administrator of the test's own: not every TEST machine has an account.
must useradd -M g23plain
must useradd -M -G wheel g23admin
must systemd-run --quiet --collect --unit=g23-watch -p StandardOutput=file:$d/watch \
    varlinkctl call --more --timeout=infinity --json=short $socket com.rougeos.Sleep.Watch '{}'
sleep 2
check person_reads says_in '"battery":14,"plugged":14,"may_set":false' "$(as g23plain GetTimes '{}')"
check person_may_not_set says_in NotAllowed "$(as g23plain SetTimes '{"plugged":1800}')"
check admin_may says_in '"may_set":true' "$(as g23admin GetTimes '{}')"
# The same administrator, from a sandbox with both of Flatpak's marks.
box="echo '[Application]' | systemd-run --user --scope --quiet --unit=app-flatpak-org.g23.Box-1.scope \
bwrap --tmpfs / --ro-bind /usr /usr --ro-bind /etc /etc --ro-bind /run /run --symlink usr/bin /bin --symlink usr/lib /lib \
--symlink usr/lib64 /lib64 --proc /proc --dev /dev --ro-bind-data 9 /.flatpak-info varlinkctl call --json=short $socket"
boxed() { systemd-run --quiet --collect --wait --pipe -p PAMName=login -p User=g23admin sh -c "$box com.rougeos.Sleep.$1 '$2' 9<&0" 2>&1; }
r=$(boxed GetTimes '{}')
echo "$r"
check sandbox_reads says_in '"may_set":false' "$r"
r=$(boxed SetTimes '{"plugged":1800}')
echo "$r"
check sandbox_may_not_set says_in NotAllowed "$r"

# The right taken while a program of theirs watches, in a sign-in that began with
# it: the next message says no, and so does a change that this program asks for.
cat >$d/held.sh <<'EOF2'
id -nG
varlinkctl call --more --timeout=infinity --json=short "$1" com.rougeos.Sleep.Watch '{}' &
while [ ! -e "$2/taken" ]; do sleep 0.2; done
sleep 2
id -nG
varlinkctl call --json=short "$1" com.rougeos.Sleep.SetTimes '{"plugged":1800}'
kill $!
EOF2
chmod 755 $d/held.sh
systemd-run --quiet --collect --wait --pipe -p PAMName=login -p User=g23admin sh $d/held.sh $socket $d >$d/held 2>&1 &
sleep 3
must usermod -G '' g23admin
must varlinkctl call --json=short $socket com.rougeos.Sleep.SetTimes '{"battery":700}'
: >$d/taken
wait $!
cat $d/held
check right_taken_in_its_session sh -c "[ \$(grep -cw wheel $d/held) = 2 ]"
check right_taken_watcher_told sh -c "grep -q '\"battery\":14,.*\"may_set\":true' $d/held && grep -q '\"battery\":700,.*\"may_set\":false' $d/held"
check right_taken_may_not_set sh -c "grep -q NotAllowed $d/held && ! grep -q plugged=1800 $area/times"
must usermod -G wheel g23admin
must varlinkctl call --json=short $socket com.rougeos.Sleep.SetTimes '{"battery":600}'

# Never, long after the last wake as far as the guard knows.
forget
must idle true
as g23admin SetTimes '{"plugged":0}'
check never_says_a_time says 1680
check never_stays stays
check never_hint_true hint_is true
# A wake that nobody follows, with never.
by_hand
check never_wake_sleeps sleeps $((n + 2)) 25
check never_wake_why why_is nobody
must idle false
sleep 3
forget
# A sleep that failed is not a wake.
: >$d/fail
by_hand
rm -f $d/fail
check failed_sleep_is_no_wake stays
must idle false
sleep 3
# A wake, and then somebody at a console, who goes again.
by_hand
must sign_in tty
must systemctl stop g23-tty
check never_after_a_console stays
must idle false
sleep 3
as g23admin SetTimes '{"battery":900}'
as g23admin SetTimes '{"plugged":300}'
check one_time_is_set says 292
check the_other_stays grep -qx battery=900 $area/times
sleep 1
check watcher_is_told sh -c "grep -q '\"plugged\":0,' $d/watch && grep -q '\"plugged\":300,' $d/watch"
cat $d/watch
must logind_wait infinity
sleep 3
busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager IdleActionUSec
check infinity_says_a_time says 1680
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
