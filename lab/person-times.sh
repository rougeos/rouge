#!/bin/bash
# Lab helper: the five waits of task T1136 on the lab machine, one line each,
# to set beside the test machines' (os/tests/person_times.py). Run from the
# Mac while the machine runs our TEST or dev image from its internal disk:
#
#   lab/person-times.sh
#
# It makes a throwaway account, signs it in, starts its session, signs it out,
# wipes it and restarts the machine once. It changes no setting, stages
# nothing and never powers the machine off. It refuses to start when a restart
# might not come back to what runs now: an update is staged, or a USB disk is
# attached. At most about five minutes.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
ssh() { "$root/lab/ssh.sh" "$@"; }
host="${LAB_HOST:-$(cat "$root/build/lab/host")}"
port="${LAB_SSH_PORT:-22}"
die() { echo "lab/person-times.sh: $*" >&2; exit 1; }

ssh 'command -v rouge-session >/dev/null' || die "no SSH, or an image with no rouge-session"
# The KVM's virtual drive is always there; with nothing in it its size is 0.
ssh '! lsblk -bdnro TRAN,SIZE | grep -q "^usb [1-9]"' || die "a USB disk is attached: a restart may start it (lab/msd.sh detach)"
ssh 'bootc status --json' | python3 -c 'import json,sys; sys.exit(bool(json.load(sys.stdin)["status"]["staged"]))' \
  || die "an update is staged: a restart would start it"
ssh '! systemctl list-units --no-legend "rouge-session@*" | grep -q " running "' || die "a session is running"

user=pt$((RANDOM % 9000 + 1000))
password=pt-$RANDOM$RANDOM$RANDOM
remove() { ssh "rouge-accounts signout $user >/dev/null 2>&1; rouge-accounts wipe $user >/dev/null 2>&1" || true; }
trap remove EXIT
ssh "NEWPASSWORD=$password rouge-accounts create $user --size 1G >/dev/null" || die "the account was not made"
# On the machine's own clock. The session is ready when every piece of the
# shell is in; the screen is drawn a moment later.
ssh "now() { cut -d' ' -f1 /proc/uptime; }; since() { awk -v a=\$1 -v b=\$(now) 'BEGIN { printf \"%.1f\", b - a }'; }
     a=\$(now)
     if PASSWORD=$password rouge-accounts signin $user >/dev/null && rouge-session start $user >/dev/null; then
       echo \"sign-in: \$(since \$a) s, to the session ready (not to the screen)\"
     else echo 'sign-in: failed'; fi
     a=\$(now)
     if rouge-accounts signout $user >/dev/null; then echo \"sign-out: \$(since \$a) s\"; else echo 'sign-out: failed'; fi"
remove
trap - EXIT

# By this computer's clock: from the order until SSH has gone and answers again.
restart=$(python3 - "$host" "$port" "$root/lab/ssh.sh" <<'PY'
import socket, subprocess, sys, time
host, port, ssh = sys.argv[1], int(sys.argv[2]), sys.argv[3]

def answers():
    try:
        with socket.create_connection((host, port), timeout=1) as s:
            s.settimeout(1)
            return s.recv(4) == b"SSH-"
    except OSError:
        return False

t0 = time.time()
subprocess.run([ssh, "systemctl reboot"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=30)
for wanted in (False, True):
    while answers() != wanted:
        if time.time() - t0 > 180:
            sys.exit("lab/person-times.sh: " + ("no SSH 180 s after the restart was ordered" if wanted
                                                else "the machine did not go down in 180 s"))
        time.sleep(0.5)
print(f"restart: {time.time() - t0:.1f} s, to SSH answering again")
PY
)
echo "$restart"
ssh 'systemctl is-system-running --wait >/dev/null 2>&1 || true
     journalctl -b -1 -o short-monotonic --no-pager 2>/dev/null | awk "
       match(\$0, /[0-9]+\\.[0-9]+/) { t = substr(\$0, RSTART, RLENGTH) }
       /System is rebooting/ { a = t }
       END { if (a == \"\") print \"shut-down: not known (the journal of the start before is not kept)\"
             else printf \"shut-down: %.1f s, as the first part of the restart, to the journal'\''s last line\\n\", t - a }"
     echo "start: $(systemd-analyze 2>/dev/null | head -1 | sed "s/^Startup finished in //")"'
