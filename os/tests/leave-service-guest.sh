#!/bin/bash
# Inside the TEST image, as root (integrity test LV2, task T878): the service
# rouge-leave, called by the programs of two people at one screen, Ann in
# front and Bob behind her, and by one in a session like the sign-in screen's.
#   calls   every call that ends without a restart: first with Bob signed in,
#           then, once he has signed out, with Ann alone; then a sign-out, a
#           sign-in while it is under way, and Ann back at the screen
#   restart Ann, alone, restarts the computer past a line of her own
#   after   (at the next start) what the start before says, and her folder
# Each line of output is a name and what was seen; os/tests/integrity.py
# (t_leave_service) says what it has to be.
# Only in a test's own virtual machine: it restarts the computer (os/tests/guest_lib.py, test_machine_only).
[ -d /usr/libexec/rouge-test ] && systemd-detect-virt --vm --quiet || { echo "leave-service-guest.sh: refused: not a test's virtual machine" >&2; exit 1; }
pw=lv2-password; L=/run/systemd/io.systemd.Login
export SYSTEMD_PAGER=cat
cat > /run/lv2-client.py <<'E2'
"""METHOD [PARAMETER [NEXT]]: the replies in short, each with the second it came at, on one line.
After "ready" it sends NEXT on the same connection, once /run/lv2/go is there."""
import json, os, select, socket, sys, time
t = time.monotonic(); s = socket.socket(socket.AF_UNIX); out = []
def say(what): out.append(f"{time.monotonic() - t:.1f} {what}")
def send(method, **more): s.sendall(json.dumps({"method": "com.rougeos.Leave." + method, "more": True, **more}).encode() + b"\0")
method, what, then = (sys.argv[1:] + [None, None])[:3]
try:
    s.connect("/run/rouge-leave/socket")
    k, _, v = (what or "").partition("=")
    send(method, **({"parameters": {k: v or True}} if what else {})); buf = b""; ready = False
    while True:
        if ready and then and os.path.exists("/run/lv2/go"): send(then); then = None
        if not select.select([s], [], [], 0.1)[0]: continue
        if not (b := s.recv(65536)): break
        buf += b
        while b"\0" in buf:
            m, buf = buf.split(b"\0", 1); m = json.loads(m)
            say(m["error"].rsplit(".", 1)[-1] + " " + json.dumps(m["parameters"], separators=(",", ":")) if "error" in m else m["parameters"]["state"])
            if out[-1].endswith(" ready"): ready = True; print("ready", file=open("/run/lv2/ready", "w"))
    if ready and out[-1].endswith(" ready"): say("closed")
except OSError as e: say(f"ended ({e.strerror})")
print("; ".join(out))
E2
cat > /run/lv2-silent.py <<'E2'
"""Four connections that send nothing and stay open for 12 s: how many are answered within 3 s."""
import socket, time
c = [socket.socket(socket.AF_UNIX) for _ in range(4)]
for s in c: s.connect("/run/rouge-leave/socket")
end, n = time.monotonic() + 3, 0
for s in c:
    s.settimeout(max(0.01, end - time.monotonic()))
    try: n += b"NotAllowed" in s.recv(999)
    except OSError: pass
print(n, flush=True)
time.sleep(12)
E2
cat > /run/lv2-loop <<'E2'
#!/bin/bash
# a program inside a person's session: runs what it is given
while true; do read -r c < "/run/lv2/ask-$1"; bash -c "$c" > "/run/lv2/out-$1" 2>&1; echo >> "/run/lv2/done-$1"; done
E2
cat > /run/lv2-leader <<'E2'
#!/usr/bin/python3 -I
"""The same for the sign-in screen's session. "itself ..." is a call that this program makes, which leads the session as the compositor does."""
import contextlib, runpy, subprocess, sys
while True:
    with open(f"/run/lv2/ask-{sys.argv[1]}") as f: c = f.readline().strip()
    with open(f"/run/lv2/out-{sys.argv[1]}", "w") as out, contextlib.redirect_stdout(out):
        first, *rest = c.split()
        if first == "itself":
            own, sys.argv = sys.argv, ["lv2-client.py", *rest]
            runpy.run_path("/run/lv2-client.py"); sys.argv = own
        else: subprocess.run(["bash", "-c", c], stdout=out, stderr=out)
    with open(f"/run/lv2/done-{sys.argv[1]}", "a") as f: print(file=f)
E2
chmod 755 /run/lv2-loop /run/lv2-leader
c="python3 -I /run/lv2-client.py"
# as PERSON COMMAND: inside their session, until it has ended (60 s at most)
as() {
    local n; n=$(wc -l < "/run/lv2/done-$1"); : > "/run/lv2/out-$1"; echo "$2" > "/run/lv2/ask-$1"
    for _ in $(seq 300); do [ "$(wc -l < "/run/lv2/done-$1")" -gt "$n" ] && break; sleep 0.2; done
    cat "/run/lv2/out-$1"
}
# session PERSON VT [PAM-SERVICE CLASS PROGRAM]: in front, as after switching to that person
session() {
    systemd-run -q --collect --unit="lv2-$1" -p User="$1" -p PAMName="${3:-rouge-signin}" -E XDG_SESSION_CLASS="${4:-user}" -E XDG_SESSION_TYPE=tty \
        -E XDG_SEAT=seat0 -E XDG_VTNR="$2" "/run/${5:-lv2-loop}" "$1"
    for _ in $(seq 100); do systemctl -q is-active "user@$(id -u "$1").service" && break; sleep 0.2; done
    chvt "$2"; sleep 1
}
# listed WHO USER: until the login service has that line (systemd-inhibit takes
# it a while after it is started)
listed() {
    for _ in $(seq 100); do systemd-inhibit --list --no-legend | awk -v w="$1" -v u="$2" '$1 == w && $3 == u' | grep -q . && return; sleep 0.1; done
    echo "no-line-of $1 $2"
}
# prepared NAME WHAT NEXT COMMAND: Ann prepares WHAT. Once that is ready COMMAND
# is run here, and then she sends NEXT.
prepared() {
    install -m 666 /dev/null /run/lv2/ready; rm -f /run/lv2/go
    (for _ in $(seq 100); do [ -s /run/lv2/ready ] && break; sleep 0.1; done; eval "$4"; : > /run/lv2/go) &
    echo "$1 $(as ann "$c Prepare what=$2 $3")"; wait
}
drop() { mkdir -p "/run/systemd/system/$1.d"; printf '[Service]\n%s\n' "$2" > "/run/systemd/system/$1.d/99-lv2.conf"; systemctl daemon-reload; }
undrop() { rm -r "/run/systemd/system/$1.d"; systemctl daemon-reload; }
case "$1" in
calls)
    mkdir -p /run/lv2
    for u in ann bob rouge-greeter; do
        [ $u = rouge-greeter ] || { NEWPASSWORD=$pw rouge-accounts create $u --size 1G >/dev/null; PASSWORD=$pw rouge-accounts signin $u >/dev/null; echo "signin-$u $?"; }
        mkfifo -m 666 /run/lv2/ask-$u; for f in out done; do install -m 666 /dev/null /run/lv2/$f-$u; done
    done
    session bob 8; session ann 9
    echo "sessions $(loginctl list-sessions --no-legend | awk '$4 == "seat0" && $3 != "root" {print $3}' | sort | tr '\n' ' ')"
    line() { as "$1" "systemd-inhibit --what=shutdown --mode=block --who=Files '--why=Copying 214 photos' sleep 9999 >/dev/null 2>&1 &"; }
    line bob; line ann; listed Files bob; listed Files ann
    echo "root $($c Restart)"
    echo "service $(systemd-run -q --wait --pipe --uid=rouge-example $c Restart 2>&1)"
    echo "behind $(as bob "$c Restart")"
    echo "behind-signout $(as bob "$c SignOut")"
    # Four of Bob's that say nothing: answered all the same. While they are
    # still open at his end, a fifth of his is answered too (four is the most
    # of one person's), and so is Ann.
    install -m 666 /dev/null /run/lv2/silent-out
    as bob "python3 -I /run/lv2-silent.py > /run/lv2/silent-out 2>&1 &" >/dev/null
    for _ in $(seq 50); do [ -s /run/lv2/silent-out ] && break; sleep 0.1; done
    echo "silent-fifth $(as bob "$c Restart")"; echo "silent-ann $(as ann "$c Restart")"
    echo "silent $(cat /run/lv2/silent-out) $(pgrep -u bob -f lv2-silent.py >/dev/null && echo open || echo ended)"
    # Both signs of a Flatpak app: its scope's name, and the mount. The answer
    # does not say by which of the two it was refused, or whether by another.
    cat > /run/lv2-box <<'E2'
#!/bin/bash
printf '[Application]\nname=org.example.Fake\n' > /tmp/lv2-info
export XDG_RUNTIME_DIR=/run/user/$(id -u)
exec systemd-run -q --user --scope --unit=app-flatpak-org.example.Fake-1 setpriv --ambient-caps=-all --inh-caps=-all bwrap --tmpfs / --ro-bind /usr /usr --ro-bind /etc /etc \
    --ro-bind /run /run --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --proc /proc --dev /dev \
    --ro-bind /tmp/lv2-info /.flatpak-info "$@"
E2
    chmod 755 /run/lv2-box
    echo "sandbox $(as ann "/run/lv2-box $c Restart")"
    # With Bob signed in: it takes an administrator, and no parameter goes past that.
    echo "others $(as ann "$c Restart")"
    echo "others-off $(as ann "$c ShutDown")"
    echo "others-past $(as ann "$c Restart evenWithOthers")"
    # Asked before anything is closed: the same answers. Bob in front for a
    # moment ends what Ann has prepared.
    echo "prepare-others $(as ann "$c Prepare what=restart")"; echo "prepare-behind $(as bob "$c Prepare what=signOut")"
    prepared ready-front signOut SignOut 'chvt 8; sleep 1; chvt 9; sleep 1'
    # Longer than programs may delay a restart that was taken (5 s).
    sleep 7
    echo "both-stay $(loginctl list-sessions --no-legend | awk '$4 == "seat0" && $3 != "root" {print $3}' | sort | tr '\n' ' ')$(for u in ann bob; do mountpoint -q /home/$u && echo -n 'open '; done)$(busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager PreparingForShutdown)"
    # The sign-in screen's session in front of both, then behind Ann's.
    session rouge-greeter 7 rouge-greeter greeter lv2-leader
    echo "greeter-others $(as rouge-greeter "itself Restart")"; echo "greeter-signout $(as rouge-greeter "itself SignOut")"
    # Another program of its user's, in that session too.
    echo "greeter-beside $(as rouge-greeter "$c Restart")"; echo "greeter-beside-prepares $(as rouge-greeter "$c Prepare what=restart")"; echo "greeter-hides $(as ann "$c Restart")"
    chvt 9; sleep 1; echo "greeter-behind $(as rouge-greeter "itself Restart")"
    systemctl stop lv2-rouge-greeter
    systemd-run -q --collect --unit=lv2-line systemd-inhibit --what=shutdown --mode=block --who=firmware "--why=Being written" sleep infinity; listed firmware root
    echo "held $(as ann "$c ShutDown")"; echo "prepare-held $(as ann "$c Prepare what=shutDown")"
    systemctl stop lv2-line
    # Bob's desktop crashes: until it is started again he has no session but his
    # service manager's. He is signed in, and it takes an administrator still.
    # bobs 1: his service manager's sessions that are not ending; bobs 0: his others.
    bobs() {
        loginctl list-sessions --no-legend | awk -v m="$1" '$3 == "bob" && ($6 ~ /^manager/) == m {print $1}' |
            while read -r s; do loginctl show-session "$s" -P State </dev/null 2>/dev/null; done | grep -vc closing
    }
    systemctl kill -s KILL lv2-bob; for _ in $(seq 50); do [ "$(bobs 0)" = 0 ] && break; sleep 0.1; done
    echo "crashed $(bobs 0) $(bobs 1) $(systemctl is-active "user@$(id -u bob).service") $(as ann "$c Restart")"
    # From here on Ann is alone, with a line of her own.
    rouge-accounts signout bob >/dev/null; echo "bob-out $? $(mountpoint -q /home/bob && echo open || echo closed)"
    # Nothing of his is left that would count him.
    t0=$(date +%s%3N); for _ in $(seq 50); do [ "$(($(bobs 0) + $(bobs 1)))" = 0 ] && break; sleep 0.1; done
    echo "bob-left $(($(bobs 0) + $(bobs 1))) after $(($(date +%s%3N) - t0)) ms"
    # What comes between "ready" and the call: a line of the system's; Bob,
    # signed in from afar.
    prepared ready-held restart Restart 'systemd-run -q --collect --unit=lv2-line systemd-inhibit --what=shutdown --mode=block --who=firmware "--why=Being written" sleep infinity; listed firmware root'
    systemctl stop lv2-line
    prepared ready-second restart Restart 'PASSWORD=$pw rouge-accounts signin bob >/dev/null
        systemd-run -q --collect --unit=lv2-afar -p User=bob -p PAMName=rouge-signin -E XDG_SESSION_CLASS=user -E XDG_SESSION_TYPE=tty sleep infinity
        for _ in $(seq 100); do [ "$(bobs 0)" = 1 ] && break; sleep 0.1; done'
    rouge-accounts signout bob >/dev/null; for _ in $(seq 100); do [ "$(($(bobs 0) + $(bobs 1)))" = 0 ] && break; sleep 0.1; done
    # Nothing: it ends by itself. Eight seconds in place of the ten minutes.
    drop rouge-leave.service 'Environment=ROUGE_LEAVE_PREPARED_SECONDS=8'; systemctl restart rouge-leave.service
    echo "ready-alone $(as ann "$c Prepare what=restart"), $(mountpoint -q /home/ann && echo open || echo closed) $(busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager PreparingForShutdown)"
    undrop rouge-leave.service; systemctl restart rouge-leave.service
    systemctl mask --runtime -q reboot.target; echo "refused $(as ann "$c Restart")"; systemctl unmask --runtime -q reboot.target
    systemd-run -q --collect --unit=lv2-slow systemd-inhibit --what=shutdown --mode=delay --who=slow --why=slow sleep infinity; listed slow root
    (sleep 2; systemctl mask --runtime -q reboot.target) & echo "taken-back $(as ann "$c Restart")"; wait
    systemctl unmask --runtime -q reboot.target
    prepared ready-restart restart Restart '(sleep 3; systemctl mask --runtime -q reboot.target) &'
    systemctl unmask --runtime -q reboot.target; systemctl stop lv2-slow
    # The base's unit, refused to a person and to the service's own user for anything but a start.
    echo "unit-by-ann $(as ann 'systemctl --no-ask-password start rouge-leave-signout@bob.service >/dev/null 2>&1; echo $?')"
    echo "unit-stop $(systemd-run -q --wait --pipe --uid=rouge-leave systemctl --no-ask-password stop rouge-leave-signout@bob.service >/dev/null 2>&1; echo $?)"
    echo "unit-other $(systemd-run -q --wait --pipe --uid=rouge-leave systemctl --no-ask-password start rouge-example.service >/dev/null 2>&1; echo $?)"
    # The right to start that unit is one by its name, so it would cover a unit
    # made up under it: what refuses that is that the unit is there as a file.
    echo "unit-made-up $(systemd-run -q --wait --pipe --uid=rouge-leave systemd-run --no-ask-password --unit=rouge-leave-signout@x.service true 2>&1 | tail -1)"
    drop rouge-leave-signout@.service $'ExecStart=\nExecStart=/usr/bin/false'
    echo "signout-fails $(as ann "$c SignOut")"
    # More of them than systemd starts of one unit in ten seconds by default:
    # the next ones start all the same.
    echo "signout-fails-on $(for _ in 1 2 3 4 5 6; do as ann "$c SignOut"; done | grep -c signOutFailed)"
    # All seven began, the later six of them on a unit that had failed.
    starts() { journalctl -b -o cat --no-pager -u rouge-leave-signout@ann.service | grep -c '^Starting '; }
    for _ in $(seq 50); do [ "$(starts)" -ge 7 ] && break; sleep 0.1; done; echo "signout-starts $(starts)"
    undrop rouge-leave-signout@.service
    # An account service that stands still altogether: polkit asks it about
    # groups, so the unit is not even started. Said, and it stays so. Nor is a
    # restart taken (its target is masked, should one be).
    systemctl kill -s STOP --kill-whom=main rouge-accounts.service
    echo "signout-frozen $(as ann "$c SignOut")"
    systemctl mask --runtime -q reboot.target; echo "restart-frozen $(as ann "$c Restart")"
    systemctl kill -s CONT --kill-whom=main rouge-accounts.service; sleep 5
    echo "frozen-later $(mountpoint -q /home/ann && echo open || echo closed) $(busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager PreparingForShutdown)"
    systemctl unmask --runtime -q reboot.target
    # The failed one is still listed, and the next, which ends well, takes its
    # place. That one takes long: said after 45 s, and it still happens.
    echo "failed-stays $(systemctl is-failed rouge-leave-signout@ann.service)"
    drop rouge-leave-signout@.service 'ExecStartPre=/usr/bin/sleep 50'
    echo "signout-hangs $(as ann "$c SignOut")"
    for _ in $(seq 150); do mountpoint -q /home/ann || break; sleep 0.2; done
    echo "signout-later $(mountpoint -q /home/ann && echo open || echo closed)"; undrop rouge-leave-signout@.service
    PASSWORD=$pw rouge-accounts signin ann >/dev/null; echo "signin-again $?"; session ann 9
    # A sign-out that works, and a sign-in that comes while it is under way.
    as ann "head -c 100M /dev/urandom > /home/ann/files/big; sha256sum /home/ann/files/big > /home/ann/files/big.sum" >/dev/null
    : > /run/lv2/out-ann; t0=$(date +%s%3N); echo "$c SignOut" > /run/lv2/ask-ann
    # Under way once her programs are told to end: a sign-in before that finds
    # the folder open, and the sign-out then closes it.
    for _ in $(seq 200); do systemctl -q is-active lv2-ann || break; sleep 0.05; done
    PASSWORD=$pw rouge-accounts signin ann >/dev/null; echo "signin-during $? $(($(date +%s%3N) - t0)) ms"
    # The one that took long, in the end, and this one.
    finished() { journalctl -b -o cat --no-pager -u rouge-leave-signout@ann.service | grep -c '^Finished '; }
    for _ in $(seq 50); do [ "$(finished)" = 2 ] && break; sleep 0.1; done; echo "signout-finished $(finished)"
    echo "failed-gone $(systemctl is-failed rouge-leave-signout@ann.service)"
    old() { loginctl list-sessions --no-legend | awk '$3 == "ann" && $4 == "seat0"' | wc -l; }
    for _ in $(seq 50); do [ "$(old)" = 0 ] && break; sleep 0.1; done; echo "gone $(old)"
    echo "last-word $(journalctl -b -o cat --no-pager -t rouge-leave | tail -1)"
    # Nobody is signed in: the sign-in screen's restart is ordered, and its target is masked.
    session rouge-greeter 7 rouge-greeter greeter lv2-leader
    systemctl mask --runtime -q reboot.target; echo "greeter-beside-alone $(as rouge-greeter "$c Restart")"; echo "greeter-alone $(as rouge-greeter "itself Restart")"; systemctl unmask --runtime -q reboot.target
    systemctl stop lv2-rouge-greeter
    echo "big $(sha256sum -c --status /home/ann/files/big.sum 2>/dev/null && echo whole || echo NOT)"
    session ann 9; line ann; listed Files ann
    echo "service-is $(systemctl show rouge-leave.service -P ActiveState -P NRestarts -P TasksCurrent -P MemoryPeak | tr '\n' ' ')"
    echo "score $(systemd-analyze security rouge-leave.service --no-pager | tail -1)"
    journalctl -b -o cat --no-pager -u rouge-leave.service -u 'rouge-leave-signout@*' | tail -60
    ;;
restart)
    logger -t lv2 "asked $(date +%s%3N)"
    # For the check that times every restart (os/tests/person_times.py).
    echo "person-times: order restart"
    : > /run/lv2/out-ann; echo "$c Restart | tee /home/ann/files/last" > /run/lv2/ask-ann
    ;;
after)
    j() { journalctl -b -1 -o cat --no-pager "$@"; }
    echo "taken $(j -u rouge-leave.service | grep -c 'Restart is taken, past the lines')"
    echo "closed $(j -u rouge-accounts.service | grep -o '{.*"signed_out".*}' | tail -1)"
    # With their times: whether it was told to stop before it heard "taken".
    journalctl -b -1 -o short-unix --no-pager -u rouge-leave.service | tail -6 | sed 's/^/end /'
    asked=$(j -t lv2 | awk '/^asked/{t=$2} END{print t}')
    echo "leave-stopped-ms $(journalctl -b -1 -o short-unix --no-pager -u rouge-leave.service | awk -v a="$asked" '/Stopping |Stopped /{t=$1} END{printf "%d", t * 1000 - a}')"
    echo "folder-closed-ms $(journalctl -b -1 -o short-unix --no-pager -u rouge-accounts.service | awk -v a="$asked" '/Stopped /{t=$1} END{printf "%d", t * 1000 - a}')"
    ;;
esac
