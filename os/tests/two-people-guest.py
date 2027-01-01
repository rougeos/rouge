#!/usr/bin/env python3
"""G27's part in the guest (task T1980): two people signed in at once, each with
a desktop on a terminal of its own, and only the account service (root) to say
who is in front. Both sign in as at the sign-in screen, through the account
service; the screen itself is G20's stand-in (os/tests/greeter-guest.py), and
where this piece has no way to bring it over an open session (Kit's words come
later), the test brings it forward by hand, as root.

Run as root: `two-people-guest.py COMMAND [ARGS]`. It prints `check NAME:
True|False ...` and `fact NAME: ...`. `switch` runs as one of the two people, under
their service manager.
"""

import ctypes
import errno
import fcntl
import importlib.util
import os
import pwd
import re
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402

RUN = "/run/g27"
ME = f"{RUN}/two-people-guest.py"
A, B = "g27a", "g27b"
PASSWORD = "g27-test-12345"
VT_ACTIVATE = 0x5606

spec = importlib.util.spec_from_file_location("greeter_guest", f"{RUN}/greeter-guest.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
g.PASSWORD = PASSWORD
sh, out, check, wait, front = g.sh, g.out, g.check, g.wait, g.front


def fact(name, value):
    for line in str(value).splitlines() or [""]:
        print(f"fact {name}: {line[:400]}", flush=True)


def uid(user):
    return pwd.getpwnam(user).pw_uid


def unit(user):
    return f"rouge-session@{user}.service"


def running(user):
    return out(f"systemctl is-active {unit(user)}") == "active"


def managed(user, cmd):
    """CMD as a unit of the person's service manager: what a program of theirs is."""
    u = pwd.getpwnam(user)
    return sh(f"setpriv --reuid={u.pw_uid} --regid={u.pw_gid} --init-groups -- env -i PATH=/usr/bin "
              f"XDG_RUNTIME_DIR=/run/user/{u.pw_uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{u.pw_uid}/bus "
              f"systemd-run --user --quiet --wait --pipe --collect -- {cmd} 2>&1")


def session(user):
    """The person's graphical session as logind has it."""
    sid = out(f"loginctl show-user {uid(user)} -p Display --value")
    if not sid:
        return {}
    said = out(f"loginctl show-session {sid} -p Id -p VTNr -p Active -p Class -p Type")
    return dict(x.split("=", 1) for x in said.split() if "=" in x)


def terminal(vt):
    st = os.stat(f"/dev/tty{vt}")
    return f"{pwd.getpwuid(st.st_uid).pw_name} {st.st_mode & 0o777:o}"


def where():
    return (f"front={front()} greeter={out('systemctl is-active rouge-greeter')} "
            + " ".join(f"{u}={out('systemctl is-active ' + unit(u))}/tty{session(u).get('VTNr', '-')}" for u in (A, B)))


def sign_in_screen():
    """The sign-in screen in front, brought there by hand: nothing in this piece
    brings it over an open session."""
    sh("systemctl stop rouge-greeter; systemctl reset-failed rouge-greeter; systemctl start rouge-greeter")
    sid = out("loginctl list-sessions --no-legend | awk '/ rouge-greeter / && / greeter/ {print $1; exit}'")
    sh(f"loginctl activate {sid}")
    check_front = wait(lambda: front() == "tty1", 10)
    if not check_front:
        fact("the sign-in screen did not come forward", where())


def sign_in(user):
    """USER picks themselves at the sign-in screen that is in front."""
    g.USER = user
    wait(g.greeter_front, 30)
    answer = g.try_password(PASSWORD)
    if answer != {"answer": "done"}:
        fact(f"sign-in of {user}", f"{answer} {where()}")
        fact("account service", out("journalctl -b -u rouge-accounts -o cat --no-pager | grep greet | tail -5"))
        fact("the session's unit", out(f"journalctl -b -o cat --no-pager -u {unit(user)} | tail -8; "
                                       f"journalctl -b -o cat --no-pager -t rouge-compositor | tail -6; cat /run/rouge-session/{user}.tty"))
    return answer == {"answer": "done"}


def its_terminal(user, vt, label):
    s = session(user)
    given = out(f"setpriv --reuid={uid(user)} --regid={uid(user)} --clear-groups -- env "
                f"XDG_RUNTIME_DIR=/run/user/{uid(user)} systemctl --user show-environment | grep ^XDG_VTNR=")
    check(f"{label}: {user}'s session is on terminal {vt}, its programs are told so",
          s.get("VTNr") == str(vt) and given == f"XDG_VTNR={vt}", f"{s} {given}")
    check(f"{label}: terminal {vt} is root's", wait(lambda: terminal(vt).startswith("root "), 5), terminal(vt))


def setup():
    os.makedirs(g.RUN, exist_ok=True)
    os.chmod(RUN, 0o755)
    os.chmod(g.RUN, 0o777)
    for user in (A, B):
        rc, o = sh(f"rouge-accounts create {user} --size 1G", env={"NEWPASSWORD": PASSWORD})
        check(f"{user} created", rc == 0, "" if rc == 0 else o[-200:])
    keymap = "systemd-vconsole-setup.service"
    fact("the console's keymap unit", out(f"systemctl status --no-pager --lines=0 {keymap}; "
                                          f"systemctl show -p Result -p ExecStart {keymap}"))
    said = out("journalctl -b -o short-monotonic --no-pager | grep -a -i vconsole")
    fact("its journal, the initrd's and the system's", said[-3000:])
    check("the console's keymap unit ended well, and nothing of it failed or was not found",
          out(f"systemctl show -P Result {keymap}") == "success" and g.active(keymap)
          and not re.search(r"(?i)fail|not found", said), said[-300:])
    rc, o = sh("loadkeys -q -d")
    check("the default keymap is there for the development account", rc == 0, o[-200:])
    sh(f"systemctl restart {keymap}")
    g.drop_in("rouge-greeter.service", "g27", f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/greeter-guest.py greeter\n")
    sh("systemctl restart rouge-greeter")
    # A holder left over on terminal 8 (its file was not root's in time): the
    # first session there takes it as it is.
    sh("systemctl start rouge-terminal@8.service")
    # PLAYED BY THE TEST: the account service waits for the desktop to say it
    # has shown a frame, and none says it yet (task T1934). Said here each time
    # the person's session comes to the front.
    front_is_mine = ('"$$(loginctl show-session "$$(loginctl show-seat seat0 -p ActiveSession --value)" '
                     '-p Name --value 2>/dev/null)" = %i')
    loop = ("( n=0; was=; while sleep 0.1; do here=; [ " + front_is_mine + " ] && here=1; "
            '[ -z "$$here" ] || [ -n "$$was" ] || { n=$$((n+1)); sleep 0.5; systemd-notify --status="shown $$n"; }; '
            "was=$$here; done ) &")
    g.drop_in("rouge-session@.service", "g27", f"[Service]\nNotifyAccess=all\nExecStartPost=+-/bin/sh -c '{loop}'\n")
    rules = out("ls /etc/polkit-1/rules.d /run/polkit-1/rules.d /usr/share/polkit-1/rules.d 2>/dev/null")
    check("the refusal is there and the development rule is not (no developer's key)",
          "10-rouge-front.rules" in rules and "rouge-dev" not in rules, rules.replace("\n", " "))


def switch(vt, *sids):
    """Runs as a person: every way to change what is in front. Prints one line
    for each; `ok` would be a change that was let through."""
    def run(label, *cmd):
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
        print(f"{label}: {'ok' if p.returncode == 0 else (p.stderr.strip() or p.returncode)}")

    login = ["busctl", "call", "org.freedesktop.login1"]
    manager = [*login, "/org/freedesktop/login1", "org.freedesktop.login1.Manager"]
    seat = [*login, "/org/freedesktop/login1/seat/seat0", "org.freedesktop.login1.Seat"]
    run("chvt", "chvt", vt)
    run("SwitchTo", *seat, "SwitchTo", "u", vt)
    run("SwitchToNext", *seat, "SwitchToNext")
    run("SwitchToPrevious", *seat, "SwitchToPrevious")
    for sid in sids:
        path = subprocess.run([*manager, "GetSession", "s", sid], capture_output=True, text=True).stdout.split('"')[1:2]
        run(f"ActivateSession {sid}", *manager, "ActivateSession", "s", sid)
        run(f"ActivateSessionOnSeat {sid}", *manager, "ActivateSessionOnSeat", "ss", sid, "seat0")
        run(f"Seat.ActivateSession {sid}", *seat, "ActivateSession", "s", sid)
        for p in path:
            run(f"Session.Activate {sid}", *login, p, "org.freedesktop.login1.Session", "Activate")
    for node in (f"/dev/tty{vt}", "/dev/tty0", "/dev/tty", "/dev/console"):
        try:
            fd = os.open(node, os.O_RDWR)
            fcntl.ioctl(fd, VT_ACTIVATE, int(vt))
            print(f"VT_ACTIVATE {node}: ok")
        except OSError as e:
            print(f"VT_ACTIVATE {node}: {e.strerror}")


def refused(user, vt):
    """USER, asking for terminal VT in every way, changes nothing."""
    before = front()
    sids = [s for s in (session(A).get("Id"), session(B).get("Id")) if s]
    rc, o = managed(user, f"/usr/bin/python3 {ME} switch {vt} {' '.join(sids)}")
    time.sleep(1)
    lines = [x for x in o.splitlines() if ":" in x]
    let = [x for x in lines if x.endswith(": ok")]
    fact(f"{user} asks for terminal {vt}", o[-1500:])
    check(f"{user} is refused every way to terminal {vt} (front stays {before})",
          rc == 0 and len(sids) == 2 and len(lines) >= 16 and not let and front() == before, f"let through: {let}, front {front()}")


def held(user, vt, label):
    """rouge-terminal@VT has the terminal as its controlling one, and had it
    before the compositor of USER's session started."""
    holder, comp = f"rouge-terminal@{vt}.service", unit(user)
    pid = out(f"systemctl show -P MainPID {holder}")
    try:
        with open(f"/proc/{pid}/stat") as f:
            tty = int(f.read().rsplit(")", 1)[1].split()[4])
    except (OSError, IndexError, ValueError):
        tty = None
    since = [out(f"systemctl show -P ExecMainStartTimestampMonotonic {u}") for u in (holder, comp)]
    check(f"{label}: terminal {vt} is held by {holder} from before the compositor's start",
          g.active(holder) and tty == 4 * 256 + vt and all(x.isdigit() and int(x) for x in since)
          and int(since[0]) < int(since[1]), f"pid={pid} tty={tty} started at {since}")


def holder_pid(vt):
    return out(f"systemctl show -P MainPID rouge-terminal@{vt}.service")


def stays(vt, label):
    holder = f"rouge-terminal@{vt}.service"
    check(f"{label}: terminal {vt} stays held, and root's",
          g.active(holder) and terminal(vt).startswith("root "), f"{out('systemctl is-active ' + holder)} {terminal(vt)}")


def both():
    """A signs in at the sign-in screen, then B while A's session runs."""
    check("A signs in and its desktop comes forward", sign_in(A) and wait(lambda: front() == "tty8", 10), where())
    its_terminal(A, 8, "A alone")
    held(A, 8, "A alone")
    sign_in_screen()
    check("B signs in with A's session running, on a terminal of its own",
          sign_in(B) and wait(lambda: front() == "tty9", 10) and running(A) and running(B), where())
    its_terminal(B, 9, "both")
    held(B, 9, "both")
    its_terminal(A, 8, "both, A behind")


def refusals():
    refused(A, 8)
    refused(B, 8)
    # Its own, which is in front, and the sign-in screen's.
    refused(B, 9)
    refused(B, 1)


def restart_behind():
    """A's compositor dies behind: nothing comes forward, and it starts again."""
    pid = out(f"systemctl show -P MainPID {unit(A)}")
    sh(f"systemctl kill -s KILL {unit(A)}")
    back = wait(lambda: running(A) and out(f"systemctl show -P MainPID {unit(A)}") not in (pid, "0"), 30)
    time.sleep(3)
    check("A's session starts again behind, and B stays in front", back and front() == "tty9" and not g.active("rouge-greeter"),
          where())
    its_terminal(A, 8, "after its restart")
    held(A, 8, "after its restart")


def greeter_starts():
    return out("systemctl show -P InactiveExitTimestampMonotonic rouge-greeter")


def crash(user):
    """Kills USER's compositor; waits until it runs anew, or has failed."""
    pid = out(f"systemctl show -P MainPID {unit(user)}")
    sh(f"systemctl kill -s KILL {unit(user)}")
    wait(lambda: out(f"systemctl is-failed {unit(user)}") == "failed"
         or (running(user) and out(f"systemctl show -P MainPID {unit(user)}") not in (pid, "0")), 30)


def locked_mark():
    """The login service's mark of a locked session (T2313, T2296): B's, in
    front, is locked, then its compositor killed. The tests' machines'
    sessions start open (--start open, os/tools/vmtest.py), after a crash too. The compositor says locked
    once the locked screen was seen, so the mark is waited for."""
    def mark(sid):
        return out(f"loginctl show-session {sid} -p LockedHint --value")
    old = session(B)["Id"]
    check("open: no mark", mark(old) == "no", mark(old))
    sh(f"loginctl lock-session {old}")
    check("locked: the mark", wait(lambda: mark(old) == "yes", 10), mark(old))
    crash(B)
    wait(lambda: session(B).get("Id") not in (None, old), 15)
    new = session(B).get("Id")
    left = out("loginctl list-sessions --no-legend")
    check("a killed compositor's mark goes with its session",
          new not in (None, old) and old not in [x.split()[0] for x in left.splitlines() if x.split()],
          f"{old} {new} {left}")
    time.sleep(3)
    check("the new one starts open, as the tests' machines' sessions do, and has no mark",
          bool(new) and running(B) and mark(new) == "no", mark(new))
    # The crash counts towards the limit that the next phase uses up.
    sh(f"systemctl reset-failed {unit(B)}")


def crash_front():
    """B's compositor dies in front: once, it is back in front; again and again,
    the sign-in screen comes and A stays behind."""
    before = greeter_starts()
    crash(B)
    # The new compositor runs before its session is in front again.
    back = guest_lib.wait_for(lambda: (running(B), front(), session(B).get("Active"), greeter_starts()),
                              lambda s: s[:3] == (True, "tty9", "yes"))
    check("B's session starts again in front, and no sign-in screen came between",
          back and back.state[3] == before, f"{back} {where()}")
    for _ in range(4):
        if out(f"systemctl is-failed {unit(B)}") == "failed":
            break
        crash(B)
    failed = out(f"systemctl is-failed {unit(B)}") == "failed"
    check("B's session in front past its limit: the sign-in screen comes, A stays behind",
          failed and wait(g.greeter_front, 30) and running(A) and session(A).get("Active") == "no", where())
    check("B signs in again, on its own terminal", sign_in(B) and wait(lambda: front() == "tty9", 10), where())


def end_behind():
    """A signs out behind: nothing changes. It signs in again, on the terminal
    that came free, and B stays."""
    holder = holder_pid(8)
    rc, o = sh(f"rouge-accounts signout {A}")
    time.sleep(5)
    check("the end of a session behind changes nothing", rc == 0 and front() == "tty9" and running(B)
          and not g.active("rouge-greeter"), f"rc={rc} {o[-100:]} {where()}")
    stays(8, "after A signed out")
    sign_in_screen()
    check("A signs in again: the terminal it left is free again", sign_in(A) and wait(lambda: front() == "tty8", 10), where())
    its_terminal(A, 8, "again")
    check("again: the same person's terminal keeps its holder", holder_pid(8) == holder, f"{holder} {holder_pid(8)}")


def end_front():
    """The session in front ends with another behind: the sign-in screen comes,
    over nobody, and the other picks themselves there."""
    rc, o = sh(f"rouge-accounts signout {A}")
    came = wait(g.greeter_front, 30)
    check("the session in front signs out: the sign-in screen comes, the other stays behind",
          rc == 0 and came and running(B) and session(B).get("Active") == "no", f"rc={rc} {o[-100:]} {where()}")
    check("B picks themselves there: their running session comes back", sign_in(B) and wait(lambda: front() == "tty9", 15),
          where())
    its_terminal(B, 9, "back")


def text_login():
    """A terminal with a text login on it is taken, and the login is left."""
    sh("systemctl start getty@tty8.service")
    before = out("systemctl show -P InvocationID getty@tty8")
    sign_in_screen()
    check("a terminal with a text login is skipped: A gets the next", sign_in(A) and wait(lambda: front() == "tty10", 10),
          where())
    held(A, 10, "beside the text login")
    check("and the text login is left as it was",
          before and out("systemctl show -P InvocationID getty@tty8") == before and g.active("getty@tty8"), where())
    sh("systemctl stop getty@tty8.service")


def another():
    """Terminal 8 was A's; B's next session there gets it from a new holder."""
    # The text login that was here hung it up, and it was refused while that
    # held the terminal: taken again by hand, so that a new one can be told.
    sh("systemctl start rouge-terminal@8.service")
    wait(lambda: g.active("rouge-terminal@8.service"), 10)
    holder = holder_pid(8)
    for user in (A, B):
        sh(f"rouge-accounts signout {user}")
    check("both have signed out: the sign-in screen is in front", wait(g.greeter_front, 30), where())
    check("B signs in, on the terminal that was A's", sign_in(B) and wait(lambda: front() == "tty8", 10), where())
    its_terminal(B, 8, "after A")
    now = holder_pid(8)
    check("after A: the holder of terminal 8 was started anew", holder not in ("", "0") and now not in ("", "0", holder),
          f"{holder} {now}")
    fact("at the end", out("loginctl list-sessions --no-legend"))


def compositor(user):
    return out(f"pgrep -u {uid(user)} -f '^/usr/libexec/rouge-compositor' | head -1")


def keys_of(pid):
    """For each input device that PID has open: whether reading it still works
    ("live") or the login service has taken it back ("taken"). Asked on a copy
    of the process's own descriptor, so it may be stopped."""
    libc = ctypes.CDLL(None, use_errno=True)
    pidfd = libc.syscall(434, int(pid), 0)  # pidfd_open
    said = {}
    for entry in os.listdir(f"/proc/{pid}/fd"):
        try:
            node = os.readlink(f"/proc/{pid}/fd/{entry}")
        except OSError:
            continue
        if not node.startswith("/dev/input/event"):
            continue
        fd = libc.syscall(438, pidfd, int(entry), 0)  # pidfd_getfd
        if fd < 0:
            said[node] = os.strerror(ctypes.get_errno())
            continue
        try:
            # EVIOCGVERSION: any request on a revoked device is refused.
            fcntl.ioctl(fd, 0x80044501, bytes(4))
            said[node] = "live"
        except OSError as e:
            said[node] = "taken" if e.errno == errno.ENODEV else e.strerror
        finally:
            os.close(fd)
    os.close(pidfd)
    return said


def all_are(keys, what):
    return bool(keys) and set(keys.values()) == {what}


def now():
    with open("/proc/uptime") as f:
        return float(f.read().split()[0])


def shown_after(pid, t):
    """The seconds from T (since the start-up) to the compositor PID's first
    frame on the screen after its session's return; None if it says none."""
    said = out(f"journalctl -b _PID={pid} -o short-monotonic --no-pager | grep -a 'first frame after the session'")
    after = [float(x) - t for x in re.findall(r"^\[ *([0-9.]+)\]", said, re.M)]
    return min((x for x in after if x >= 0), default=None)


def hang_front():
    """A compositor that is stopped, and so answers nothing, while it is in
    front: does the login service still bring the other one forward, with the
    screen and the keyboard? Asked for by hand, as root."""
    sign_in_screen()
    check("A signs in beside B", sign_in(A) and wait(lambda: front() != "tty1", 10) and running(A) and running(B), where())
    mine, theirs = session(A), session(B)
    comp_a, comp_b = compositor(A), compositor(B)
    time.sleep(3)
    before = keys_of(comp_a)
    check("before: A is in front, and its keyboard and pointer are live",
          front() == f"tty{mine.get('VTNr')}" and all_are(before, "live"), f"{where()} {before}")
    since = out("date +%s")
    sh(f"kill -STOP {comp_a}")
    try:
        t = now()
        rc, o = sh(f"timeout 30 loginctl activate {theirs.get('Id')}")
        came = wait(lambda: front() == f"tty{theirs.get('VTNr')}" and session(B).get("Active") == "yes", 15)
        check("with the one in front stopped, the other one is brought forward", came, f"rc={rc} {o[-200:]} {where()}")
        time.sleep(5)
        seconds = shown_after(comp_b, t)
        check("with the one in front stopped, the other one's desktop is on the screen within 4 s",
              seconds is not None and seconds < 4, f"{seconds}")
        stopped, other = keys_of(comp_a), keys_of(comp_b)
        check("the stopped one's keyboard and pointer are taken from it", all_are(stopped, "taken"), f"{stopped}")
        check("the other one's keyboard and pointer are live", all_are(other, "live"), f"{other}")
    finally:
        sh(f"kill -CONT {comp_a}")
    time.sleep(5)
    check("the stopped one, going on, leaves the other in front, and takes nothing back",
          front() == f"tty{theirs.get('VTNr')}" and compositor(A) == comp_a
          and all_are(keys_of(comp_b), "live") and "live" not in keys_of(comp_a).values(),
          f"{where()} {keys_of(comp_a)} {keys_of(comp_b)}")
    fact("what the two compositors said", out(f"journalctl -b --since @{since} -o short-monotonic --no-pager "
                                              "-t rouge-compositor | cut -c1-250 | tail -12"))


if __name__ == "__main__":
    {"setup": setup, "switch": switch, "both": both, "refusals": refusals,
     "restart-behind": restart_behind, "locked-mark": locked_mark,
     "crash-front": crash_front, "end-behind": end_behind,
     "end-front": end_front, "text-login": text_login, "another": another, "hang-front": hang_front}[sys.argv[1]](*sys.argv[2:])
    # The test takes a phase for run only with this line.
    if sys.argv[1] != "switch":
        print(f"end {sys.argv[1]}", flush=True)
