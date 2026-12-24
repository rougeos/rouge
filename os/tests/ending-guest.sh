#!/bin/bash
# Inside the TEST image, as root (integrity test LV3, task T1223): the word
# the compositor is given before a sign-out ends the first program. A
# stand-in listens where the compositor will (ending-standin.py, run by the
# person's own service manager) and notes when it is called; `told`, a
# program of the person's, notes when it is told to end.
#   signouts   the account, and a sign-out with each stand-in and with none;
#              then a session that only ends
#   reboot     signs in, starts a program that holds a "delay" line of the
#              login service from the person's manager, and asks for a restart
#   after      (at the next start) what the line's holder was told, and when
u=lv3; pw=lv3-password; f=/home/$u/user; log=/var/tmp/lv3
as_user() { systemd-run -q -M "$u@" --user --collect "$@"; }
now() { date +%s%3N; }
signin() {
    PASSWORD=$pw rouge-accounts signin $u >/dev/null || return
    systemd-run -q --collect --unit=lv3-session -p User=$u -p PAMName=rouge-signin -E XDG_SESSION_CLASS=user -E XDG_SESSION_TYPE=tty sleep infinity
    for _ in $(seq 100); do systemctl -M "$u@" --user is-system-running 2>/dev/null | grep -qE 'running|degraded' && return; sleep 0.1; done
    return 1
}
# The person's two programs. $1: what the stand-in does, or "none".
programs() {
    uid=$(id -u $u)
    rm -f $log/called $log/told $log/ready
    as_user --unit=told bash -c "trap 'date +%s%3N > $log/told; exit 0' TERM; while :; do sleep 0.05; done"
    [ "$1" = none ] && return
    as_user --unit=standin python3 /run/lv3-standin.py "$1" "/run/user/$uid/rouge-compositor/session" $log
    for _ in $(seq 100); do [ -e $log/ready ] && return; sleep 0.1; done
    return 1
}
# One sign-out, and what was seen of it.
signout() {
    if ! signin || ! programs "$1"; then echo "$1 setup=failed"; return; fi
    since=$(date '+%Y-%m-%d %H:%M:%S.%6N')
    a=$(now); rouge-accounts signout $u >/dev/null 2>&1; rc=$?; b=$(now)
    called=$(head -1 $log/called 2>/dev/null); told=$(head -1 $log/told 2>/dev/null)
    # When the unit had ended: the service manager says so once no process
    # of it is left.
    over=$(journalctl --since "$since" -o short-unix --no-pager _PID=1 |
        awk '/rouge-accounts-ending@.*(Deactivated|Failed with result)/ {printf "%.0f", $1 * 1000; exit}')
    echo "$1 setup=ok over=$over rc=$rc took=$((b - a)) called=${called% *} by=${called#* } told=$told" \
        "uid=$(id -u $u) unit=$(journalctl --since "$since" -o cat --no-pager _PID=1 | grep -c "rouge-accounts-ending@")" \
        "failed=$(systemctl list-units --all --no-legend 'rouge-accounts-ending@*' | wc -l)" \
        "left=$(pgrep -u $u | wc -l)"
}
case "$1" in
signouts)
    mkdir -p $log; chmod 1777 $log
    NEWPASSWORD=$pw rouge-accounts create $u --size 1G >/dev/null; echo "create $?"
    for how in answer silent junk flood close gone none file link; do signout $how; done
    # The session's end alone, the person still signed in.
    if signin && programs answer; then
        since=$(date '+%Y-%m-%d %H:%M:%S.%6N')
        loginctl terminate-session "$(loginctl list-sessions --no-legend | awk -v u=$u '$3 == u && / user / {print $1; exit}')"
        # The person's manager stays for UserStopDelaySec= after the last
        # session (60 s where 50-rouge-session.conf is): its programs are told
        # after that. Waited for up to 90 s.
        for _ in $(seq 900); do [ -e $log/told ] && break; sleep 0.1; done
        sleep 2
        echo "end setup=ok told=$(head -1 $log/told) called=$(head -1 $log/called 2>/dev/null)" \
            "unit=$(journalctl --since "$since" -o cat --no-pager _PID=1 | grep -c "rouge-accounts-ending@")"
        rouge-accounts signout $u >/dev/null 2>&1
    else echo "end setup=failed"; fi
    echo "security $(systemd-analyze security --no-pager rouge-accounts-ending@$(id -u $u).service 2>&1 | tail -1)"
    ;;
reboot)
    signin; echo "signin $?"
    rm -f $f/word $f/told
    # Taken by the person's manager, outside the login session: what the
    # compositor will do.
    cat > /run/lv3-holder <<E2
#!/bin/bash
exec 3< <(gdbus monitor --system --dest org.freedesktop.login1)
while read -r line <&3; do
    case "\$line" in *PrepareForShutdown*true*) date +%s%3N > $f/word; break ;; esac
done
E2
    chmod 755 /run/lv3-holder
    as_user --unit=holder systemd-inhibit --what=shutdown --mode=delay --who=lv3 --why="LV3" /run/lv3-holder
    as_user --unit=told bash -c "trap 'date +%s%3N > $f/told; exit 0' TERM; while :; do sleep 0.05; done"
    sleep 2
    # A line that is refused ends the holder: then its own words say why.
    echo "holder $(systemctl -M "$u@" --user is-active holder)"
    journalctl -b -o cat --no-pager _SYSTEMD_USER_UNIT=holder.service | tail -3 | sed 's/^/holder said: /'
    echo "line $(systemd-inhibit --list --no-legend --no-pager | grep -c lv3)"
    logger -t lv3 "asked $(now)"
    systemctl reboot; echo "accepted $?"
    ;;
after)
    PASSWORD=$pw rouge-accounts signin $u >/dev/null; echo "signin $?"
    echo "asked $(journalctl -b -1 -o cat --no-pager -t lv3 | awk '/^asked/{t=$2} END{print t}')"
    echo "word $(cat $f/word 2>/dev/null)"
    echo "told $(cat $f/told 2>/dev/null)"
    rouge-accounts signout $u >/dev/null; echo "signout $?"
    ;;
esac
