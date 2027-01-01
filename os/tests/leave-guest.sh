#!/bin/bash
# Inside the TEST image, as root (integrity test LV1, task T878): a restart
# asked of the login service while a person is signed in and working.
#   before   makes and signs in the account, opens a session and starts, in
#            that person's own service manager: `stubborn`, which ignores
#            the order to end and writes a line every 50 ms; `saver`, which
#            takes 3 s to save when it is told to end; and 150 MB written and
#            not yet on the disk
#            Each notes when it is told to end.
#   restart  asks the login service, over its Varlink socket, and says when
#            in the journal
#   after    (at the next start) signs in again and prints what is there,
#            and what the journal of the start before says
u=lv1; pw=lv1-password; f=/home/$u/files
as_user() { systemd-run -q -M "$u@" --user "$@"; }
case "$1" in
before)
    NEWPASSWORD=$pw rouge-accounts create $u --size 1G >/dev/null; echo "create $?"
    PASSWORD=$pw rouge-accounts signin $u >/dev/null; echo "signin $?"
    systemd-run -q --unit=lv1-session -p User=$u -p PAMName=rouge-signin -E XDG_SESSION_CLASS=user -E XDG_SESSION_TYPE=tty sleep infinity
    for _ in $(seq 100); do systemctl -q is-active "user@$(id -u $u).service" && break; sleep 0.2; done
    cat > /run/stubborn <<'E2'
#!/bin/bash
# The times are bash's own: the order to end goes to every process of the unit, and
# a `date` ended by it leaves a line without its time, or none.
trap 'e=${EPOCHREALTIME/[.,]/}; echo "${e%???}" >> "$1/stubborn.told"' TERM HUP INT
n=0; while :; do n=$((n + 1)); t=${EPOCHREALTIME/[.,]/}; echo "$n ${t%???}" >> "$1/stubborn"; sleep 0.05; done
E2
    cat > /run/saver <<'E2'
#!/bin/bash
trap 'e=${EPOCHREALTIME/[.,]/}; echo "${e%???}" > "$1/saver.told"; sleep 3; seq 1 200000 > "$1/saved.new" && mv "$1/saved.new" "$1/saved"; exit 0' TERM
while :; do sleep 0.1; done
E2
    chmod 755 /run/stubborn /run/saver
    as_user --unit=stubborn bash /run/stubborn $f; as_user --unit=saver bash /run/saver $f
    sleep 2
    echo "session $(loginctl list-sessions --no-legend | awk -v u=$u '$3 == u && / user /' | wc -l)"
    echo "programs $(systemctl -M "$u@" --user is-active stubborn saver | tr '\n' ' ')"
    ;;
restart)
    # When the account service begins to close, and when it has: its own log
    # is in memory, so a copy goes to the disk as its unit stops.
    mkdir -p /run/systemd/system/rouge-accounts.service.d
    printf '[Service]\nExecStopPost=-+/bin/sh -c "cp /run/rouge/accounts/ops.log /var/lib/rouge/machine/lv1-ops.log"\n' > /run/systemd/system/rouge-accounts.service.d/99-lv1.conf
    systemctl daemon-reload
    systemd-run -q --wait --pipe --uid=$u sh -c "head -c 150M /dev/urandom > $f/big && sha256sum < $f/big > $f/big.sum"
    echo "big-written $(stat -c %s $f/big 2>&1)"
    logger -t lv1 "asked $(date +%s%3N)"
    echo "person-times: order restart"
    varlinkctl call /run/systemd/io.systemd.Login io.systemd.Shutdown.Reboot '{}'; echo "accepted $?"
    ;;
after)
    PASSWORD=$pw rouge-accounts signin $u >/dev/null; echo "signin $?"
    echo "asked $(journalctl -b -1 -o cat --no-pager -t lv1 | awk '/^asked/{t=$2} END{print t}')"
    echo "told $(head -1 $f/stubborn.told)"
    echo "stubborn $(tail -1 $f/stubborn)"
    echo "stubborn-lines $(awk 'NF != 2 || $1 != NR {bad++} END {print NR, bad + 0}' $f/stubborn)"
    echo "saved $(seq 1 200000 | cmp - $f/saved >/dev/null 2>&1 && echo whole || ls $f/saved* 2>&1 | tr '\n' ' ')"
    echo "big $([ "$(stat -c %s $f/big 2>/dev/null)" = 157286400 ] && [ -s $f/big.sum ] && [ "$(sha256sum < $f/big)" = "$(cat $f/big.sum)" ] && echo whole || echo NOT)"
    echo "closed $(journalctl -b -1 -o cat --no-pager -u rouge-accounts.service | grep -o '{.*"signed_out".*}' | tail -1)"
    echo "stopped $(journalctl -b -1 -o short-unix --no-pager -u rouge-accounts.service | awk '/Stopped |Failed with result/{t=$1} END{print t}')"
    echo "timeouts $(journalctl -b -1 -o cat --no-pager -u rouge-accounts.service | grep -c 'timed out')"
    # Seconds after the request, for whoever reads the evidence.
    t0=$(journalctl -b -1 -o cat --no-pager -t lv1 | awk '/^asked/{t=$2} END{printf "%.3f", t / 1000}')
    since() { awk -v z="$t0" '{t = $1; $1 = ""; if (t > 1e17) t /= 1e9; else if (t > 1e11) t /= 1e3; if (t >= z - 1) printf "%8.3f%s\n", t - z, $0}'; }
    echo "== timeline, in seconds after the request"
    { sed 's/$/ stubborn: told to end/' $f/stubborn.told | head -5
      sed 's/$/ saver: told to end/' $f/saver.told
      stat -c '%.Y saver: its file is saved' $f/saved
      tail -1 $f/stubborn | awk '{print $2, "stubborn: its last line, number " $1}'
      grep -E '"op":"signout-all"' /var/lib/rouge/machine/lv1-ops.log | sed -E 's/.*"t":"([0-9]+)".*/\1 account service: &/' | cut -c1-300
      journalctl -b -1 -o short-unix --no-pager | grep -E 'user@|User Manager|stubborn|saver|lv1|rouge-accounts|Account service|home|login|session|Reached target|Unmounted|Rebooting|reboot' | cut -c1-200
      journalctl -b 0 -o short-unix --no-pager | grep -m1 'Linux version' | cut -c1-90 | sed 's/kernel:/the next start, kernel:/'
    } 2>/dev/null | since | sort -n | head -150
    rouge-accounts signout $u >/dev/null; echo "signout $?"
    ;;
esac
