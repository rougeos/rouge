#!/bin/bash
# Inside the TEST image, as root (integrity test LV1, task T878): a restart
# asked of the login service while a person is signed in and working.
#   before   makes and signs in the account, opens a session and starts, in
#            that person's own service manager: `stubborn`, which ignores
#            the order to end and writes a line every 50 ms; `saver`, which
#            takes 3 s to save when it is told to end; and 150 MB written and
#            not yet on the disk
#   restart  asks the login service, over its Varlink socket as rouge-leave
#            will, and says when in the journal
#   after    (at the next start) signs in again and prints what is there,
#            and what the journal of the start before says
u=lv1; pw=lv1-password; f=/home/$u/user
as_user() { systemd-run -q -M "$u@" --user "$@"; }
case "$1" in
before)
    NEWPASSWORD=$pw rouge-accounts create $u --size 1G >/dev/null; echo "create $?"
    PASSWORD=$pw rouge-accounts signin $u >/dev/null; echo "signin $?"
    systemd-run -q --unit=lv1-session -p User=$u -p PAMName=rouge-signin -E XDG_SESSION_CLASS=user -E XDG_SESSION_TYPE=tty sleep infinity
    for _ in $(seq 100); do systemctl -q is-active "user@$(id -u $u).service" && break; sleep 0.2; done
    cat > /run/stubborn <<'E2'
#!/bin/bash
trap '' TERM HUP INT
n=0; while :; do n=$((n + 1)); echo "$n $(date +%s%3N)" >> "$1/stubborn"; sleep 0.05; done
E2
    cat > /run/saver <<'E2'
#!/bin/bash
trap 'sleep 3; seq 1 200000 > "$1/saved.new" && mv "$1/saved.new" "$1/saved"; exit 0' TERM
while :; do sleep 0.1; done
E2
    chmod 755 /run/stubborn /run/saver
    as_user --unit=stubborn bash /run/stubborn $f; as_user --unit=saver bash /run/saver $f
    sleep 2
    echo "session $(loginctl list-sessions --no-legend | grep -c " $u ")"
    echo "programs $(systemctl -M "$u@" --user is-active stubborn saver | tr '\n' ' ')"
    ;;
restart)
    runuser -u $u -- sh -c "head -c 150M /dev/urandom > $f/big; sha256sum < $f/big > $f/big.sum"
    logger -t lv1 "asked $(date +%s%3N)"
    varlinkctl call /run/systemd/io.systemd.Login io.systemd.Shutdown.Reboot '{}'; echo "accepted $?"
    ;;
after)
    PASSWORD=$pw rouge-accounts signin $u >/dev/null; echo "signin $?"
    echo "asked $(journalctl -b -1 -o cat --no-pager -t lv1 | awk '/^asked/{t=$2} END{print t}')"
    echo "stubborn $(tail -1 $f/stubborn)"
    echo "stubborn-lines $(awk 'NF != 2 || $1 != NR {bad++} END {print NR, bad + 0}' $f/stubborn)"
    echo "saved $(seq 1 200000 | cmp - $f/saved >/dev/null 2>&1 && echo whole || ls $f/saved* 2>&1 | tr '\n' ' ')"
    echo "big $([ "$(sha256sum < $f/big)" = "$(cat $f/big.sum)" ] && echo whole || echo NOT)"
    echo "closed $(journalctl -b -1 -o cat --no-pager -u rouge-accounts.service | grep -o '{.*"signed_out".*}' | tail -1)"
    echo "stopped $(journalctl -b -1 -o short-unix --no-pager -u rouge-accounts.service | awk '/Stopped |Failed with result/{t=$1} END{print t}')"
    echo "timeouts $(journalctl -b -1 -o cat --no-pager -u rouge-accounts.service | grep -c 'timed out')"
    echo "== the end of the start before"
    journalctl -b -1 -o short-unix --no-pager -u rouge-accounts.service -u systemd-logind.service -u 'user@*' -u lv1-session.service -t lv1 | tail -40
    echo "== its last lines"; journalctl -b -1 -o short-unix --no-pager | tail -6
    rouge-accounts signout $u >/dev/null; echo "signout $?"
    ;;
esac
