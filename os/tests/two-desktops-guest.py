#!/usr/bin/env python3
"""G45 in the guest (task T1940; spec 26 section 18.4): two people, each with the
image's own desktop, and the ways from one to the other by the sign-in screen.

Nothing is played by the test but the hands. What is real: the account service
with its switch on (ROUGE_BETWEEN_PEOPLE=on, as the TEST image has it), the sign-in
screen, both desktops, the three programs that draw them, the press on the
button, and what is typed. What each did is read from its own lines in the
journal and from the socket that tells the lock's state (--control).

Run as root beside two-people-guest.py and greeter-guest.py: `two-desktops-guest.py
PHASE [USER ...]`. It prints `check NAME: True|False ...`, `fact NAME: ...` and at
its end `end PHASE`.
"""
import glob
import importlib.util
import json
import os
import pwd
import re
import signal
import socket
import sys
import time

RUN = "/run/g27"  # where two-people-guest.py looks for its own helper
SCREEN = "rouge-greeter"  # the sign-in screen's user, and its unit
PEOPLE = "g27a", "g27b"
FULL = "g45-full.service"
# What a sign-in beside somebody's desktop needs, in MiB (os/accounts/src/room.rs).
ROOM = 1536


def helpers():
    spec = importlib.util.spec_from_file_location("two_people_guest", f"{RUN}/two-people-guest.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def control(user, cmd):
    try:
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(5)
            s.connect(glob.glob(f"/run/user/{p.uid(user)}/wayland-*.control")[0])
            s.sendall(json.dumps({"cmd": cmd}).encode() + b"\n")
            return json.loads(s.makefile().readline())
    except (OSError, IndexError, ValueError) as e:
        return {"error": f"{type(e).__name__}: {e}"}


def stage(user):
    return control(user, "lock_state").get("lock", {}).get("stage")


def is_seen(user):
    """Locked, and what is on the screen is the program's newest picture."""
    now = control(user, "lock_state")
    drawn = now.get("program", {})
    return (now.get("lock", {}).get("stage") == "locked" and now["lock"]["shown"] and now["lock"]["in_front"]
            and bool(drawn.get("shown")) and drawn["told"] == drawn["drawn"])


def is_marked(user):
    return p.out(f"loginctl show-session {p.session(user).get('Id')} -p LockedHint --value") == "yes"


def tty(user):
    return "tty1" if user == SCREEN else f"tty{p.session(user).get('VTNr')}"


def lines(user, since=0.0):
    """What USER's compositor has said from SINCE on: (seconds since the start, text).
    For the sign-in screen also what systemd says of its unit. Its compositor is in the
    login session's scope: read by the name the unit gives its log, never by the unit."""
    by = (f"SYSLOG_IDENTIFIER={SCREEN} + _PID=1 UNIT={SCREEN}.service" if user == SCREEN
          else f"-t rouge-compositor _UID={p.uid(user)}")
    said = p.out(f"journalctl -b {by} -o short-monotonic --no-pager")
    found = (re.match(r"\[ *([0-9.]+)\] \S+ \S+?: (.*)", x) for x in said.splitlines())
    return [(float(m[1]), m[2]) for m in found if m and float(m[1]) >= since]


def says(user, text, since=0.0):
    """The last such line and its time; (None, None) if there is none."""
    return next(((t, x) for t, x in reversed(lines(user, since)) if text in x), (None, None))


def came_at(user):
    """When USER's screen came to the front last: what it said before that is of an earlier way."""
    if user == SCREEN:
        return int(p.out(f"systemctl show -P ExecMainStartTimestampMonotonic {SCREEN}.service") or 0) / 1e6
    return says(user, "the first frame after the session")[0] or 0.0


def available():
    with open("/proc/meminfo") as f:
        said = dict(x.split(":", 1) for x in f)
    return int(said["MemAvailable"].split()[0]) // 1024, int(said["MemTotal"].split()[0]) // 1024


def memory(name):
    p.fact(f"memory, {name}", "%d of %d MiB available" % available())


def screen_ends(user, how):
    """The sign-in screen is stopped behind USER, with all that it ran."""
    gone = p.wait(lambda: not p.g.active(f"{SCREEN}.service") and not p.out(f"pgrep -u {p.uid(SCREEN)} -f rouge-compositor"), 20)
    p.check(f"the sign-in screen is stopped behind {user}'s desktop, with nothing left of the change", gone
            and p.wait(lambda: not glob.glob("/run/rouge/accounts/try-*") and not os.path.exists("/run/rouge/accounts/changing"), 5)
            and p.front() == tty(user), p.where())
    t = came_at(user)
    stops = [says(SCREEN, word, t)[0] for word in ("Stopping ", "Stopped ")]
    p.fact(f"after {how}: from {user}'s first picture until the sign-in screen begins to stop, and until it is gone",
           " and ".join("not found" if x is None else f"{x - t:.2f} s" for x in stops))


def screen_is_ready(name):
    ready = p.wait(lambda: p.g.greeter_front() and is_seen(SCREEN), 30)
    p.check(f"{name}: the sign-in screen is in front, drawn by its program", ready, f"{p.where()} {control(SCREEN, 'lock_state')}")


def setup(*people):
    """PEOPLE: name and password of each, joined by a colon."""
    g = p.g
    for user, password in (x.split(":") for x in people):
        rc, o = p.sh(f"rouge-accounts create {user} --size 1G", env={"NEWPASSWORD": password})
        p.check(f"{user} created", rc == 0, o[-200:] if rc else "")
    # The product's own command lines, so not open from the start, with the socket that tells the lock's state.
    for unit in ("rouge-session@.service", f"{SCREEN}.service"):
        with open(f"/usr/lib/systemd/system/{unit}") as f:
            real = [x.strip() for x in f if x.startswith("ExecStart=")]
        g.drop_in(unit, "90-g45", f"[Service]\nExecStart=\n{real[0]} --control\n")
    # The TEST image opens its dev apps in every new session, late on a slow machine and over
    # the window by which a desktop is known here. A product image has no such unit.
    p.sh("mkdir -p /run/systemd/user && ln -sfn /dev/null /run/systemd/user/rouge-dev-apps.service")
    p.check("the image itself has changes between people switched on",
            "ROUGE_BETWEEN_PEOPLE=on" in p.out("systemctl show -p Environment rouge-accounts"))
    # Nobody is signed in: a planned stop of the service signs everybody out.
    p.sh("systemctl restart rouge-accounts")
    p.wait(lambda: p.sh("rouge-accounts list")[0] == 0, 30)
    p.sh(f"systemctl restart {SCREEN}")
    screen_is_ready("with nobody signed in")
    p.check("the account service has told it whether it was picked",
            p.wait(lambda: says(SCREEN, "the account service: get ready", came_at(SCREEN))[0], 10), [x for _, x in lines(SCREEN)[-8:]])
    memory("with nobody signed in")


def afar(user, password):
    """USER is signed in with no desktop, as one who comes from another computer."""
    rc, o = p.sh(f"rouge-accounts signin {user}", env={"PASSWORD": password})
    p.check(f"{user} is signed in with no desktop, as from afar", rc == 0 and p.sh(f"mountpoint -q /home/{user}")[0] == 0
            and not p.running(user) and p.g.greeter_front(), f"{o[-200:] if rc else ''} {p.where()}")


def leaves(user, other):
    """The same USER signs out, behind OTHER's desktop."""
    rc, o = p.sh(f"rouge-accounts signout {user}")
    p.check(f"{user} is signed out again, and {other}'s desktop stays in front", rc == 0 and p.sh(f"mountpoint -q /home/{user}")[0] != 0
            and p.running(other) and p.front() == tty(other), f"{o[-200:] if rc else ''} {p.where()}")


def signed_in(user, color):
    """USER's password was typed at the sign-in screen; then a window of one
    color, by which their desktop is known on the screen."""
    is_open = p.wait(lambda: p.front() == tty(user) and stage(user) == "open", 40)
    p.check(f"{user} signs in, and their own desktop is in front and open", is_open,
            f"{p.where()} {control(user, 'lock_state')} {[x for _, x in lines(SCREEN)[-6:]]} "
            + p.out("journalctl -b -u rouge-accounts -o cat --no-pager | tail -6"))
    word = says(user, "the account service: open")[1]
    p.check(f"{user}'s desktop has opened by the account service's word, and there is no file for it",
            word is not None and not os.path.exists(f"/run/rouge-session/{user}.permit"), word)
    screen_ends(user, "a sign-in")
    u = pwd.getpwnam(user)
    p.sh(f"setpriv --reuid={u.pw_uid} --regid={u.pw_gid} --init-groups -- env -i PATH=/usr/bin XDG_RUNTIME_DIR=/run/user/{u.pw_uid} "
         f"systemd-run --user --quiet --collect --unit=g45-window -- /usr/libexec/rouge-test/graphics/rouge-gfx-client shm "
         f"--color {color} --size 700x300 --seconds 3000")
    memory(f"with {user}'s desktop in front")


def lock(user):
    control(user, "lock")
    p.check(f"{user} locks their screen", p.wait(lambda: is_seen(user), 10), control(user, "lock_state"))


def done(user, since):
    """How long after SINCE USER's compositor heard that the change is done; None: another end, or none."""
    p.wait(lambda: says(user, "the change to another person:", since)[0], 20)
    t, line = says(user, "the change to another person:", since)
    return round(t - since, 2) if line and "Done" in line else None


def asked(user):
    """USER has pressed the button: the sign-in screen comes."""
    since = came_at(user)
    p.wait(lambda: says(user, "another person is asked for", since)[0], 5)
    t = says(user, "another person is asked for", since)[0]
    p.check(f"the press on {user}'s locked screen asks for somebody else", t is not None)
    if t is None:
        return
    took = done(user, t)
    p.check(f"from {user}'s locked screen: the sign-in screen is said to be there", took is not None, [x for _, x in lines(user, t)])
    p.fact(f"from the press on {user}'s screen to the sign-in screen's first picture", f"{took} s")
    screen_is_ready(f"from {user}'s locked screen")
    p.check(f"{user}'s desktop is behind it, locked by the login service's word", stage(user) == "locked" and is_marked(user), p.where())
    # Both, and the development account of the TEST image.
    everybody = len(json.loads(p.out("rouge-accounts list")).get("users", []))
    p.check("it was started for this, with the list of all", everybody >= len(PEOPLE)
            and p.wait(lambda: (says(SCREEN, "the accounts: ", t)[1] or "").endswith(f"the accounts: {everybody}"), 5),
            [x for _, x in lines(SCREEN, t)])
    memory(f"with the sign-in screen over {user}'s desktop")


def came(user):
    """Return on USER at the sign-in screen, who is signed in: their locked screen comes."""
    since = came_at(SCREEN)
    p.wait(lambda: says(SCREEN, "another person is asked for", since)[0], 5)
    t = says(SCREEN, "another person is asked for", since)[0]
    p.check(f"Return on {user}, who is signed in, asks for their desktop with no password", t is not None, [x for _, x in lines(SCREEN)[-6:]])
    if t is None:
        return
    here = p.wait(lambda: p.front() == tty(user), 15)
    pid = p.compositor(user)
    p.wait(lambda: p.shown_after(pid, t) is not None, 15)
    took = p.shown_after(pid, t)
    p.check(f"{user}'s first picture is on the screen within 4 s", here and took is not None and took < 4, f"{took} {p.where()}")
    p.fact(f"from Return at the sign-in screen to {user}'s first picture", f"{took if took is None else round(took, 2)} s")
    p.check(f"it is {user}'s own locked screen, drawn by its program", p.wait(lambda: is_seen(user), 10), control(user, "lock_state"))
    p.check("both are locked by the login service's word", all(is_marked(u) for u in PEOPLE), p.where())
    screen_ends(user, "a change")
    keys = {u: p.keys_of(p.compositor(u)) for u in PEOPLE}
    p.check(f"the keyboard and the pointer are {user}'s, and the other desktop has none",
            p.all_are(keys[user], "live") and all("live" not in keys[u].values() for u in PEOPLE if u != user), keys)
    p.fact("the account service said", p.out("journalctl -b -u rouge-accounts -o cat --no-pager | grep 'between people' | tail -3") or "nothing")


def refused(user, other):
    """USER's password was typed on OTHER's locked screen."""
    since = came_at(other)
    wrong = p.wait(lambda: says(other, "the password check: Wrong", since)[0], 20)
    p.check(f"{user}'s password does not open {other}'s desktop", wrong and stage(other) == "locked",
            f"{[x for _, x in lines(other, since)]} {stage(other)}")


def opened(user, other):
    """OTHER's own was typed there."""
    p.check(f"{other}'s own password opens it", p.wait(lambda: stage(other) == "open", 20), f"{lines(other)[-3:]} {stage(other)}")
    p.check(f"{user}'s desktop is behind and locked meanwhile", stage(user) == "locked" and is_marked(user)
            and p.running(user) and p.front() == tty(other), p.where())


def full():
    """Memory is taken, and locked in place, until less is there than a second desktop needs."""
    free = available()[0]
    take = free - (ROOM - 150)
    code = f"import ctypes, mmap, time; m = mmap.mmap(-1, {max(take, 1)} << 20); ctypes.CDLL(None).mlockall(1); print(m[0]); time.sleep(3000)"
    if take > 0:
        p.sh(f"systemd-run --quiet --collect --unit={FULL} -p LimitMEMLOCK=infinity -p OOMScoreAdjust=-900 -- /usr/bin/python3 -I -c '{code}'")
    p.check("less memory is there than a second desktop needs", p.wait(lambda: available()[0] < ROOM - 50, 20), "%d of %d MiB, %d before" % (*available(), free))


def free():
    p.sh(f"systemctl stop {FULL}")
    p.check("there is enough again", p.wait(lambda: available()[0] >= ROOM, 20), "%d of %d MiB" % available())


def no_room(user):
    """USER's password was typed at the sign-in screen, with too little memory."""
    p.wait(lambda: says(SCREEN, "the sign-in: Unavailable")[0], 20)
    line = says(SCREEN, "the sign-in: Unavailable")[1]
    p.check(f"{user} is refused for the memory, and nothing of theirs is opened", line is not None and "memory" in line
            and p.sh(f"mountpoint -q /home/{user}")[0] != 0 and not p.running(user) and p.g.greeter_front(), f"{line} {p.where()}")


def sleeps_done():
    with open("/sys/power/suspend_stats/success") as f:
        return int(f.read())


def given_up(since):
    """The changes that the service has given up from SINCE on, by its own lines."""
    said = p.out("journalctl -b -u rouge-accounts -o short-monotonic --no-pager")
    found = (re.match(r"\[ *([0-9.]+)\].*a change was given up: (\w+)", x) for x in said.splitlines())
    return [(float(m[1]), m[2]) for m in found if m and float(m[1]) >= since]


def now():
    return time.clock_gettime(time.CLOCK_MONOTONIC)


def change_begins(user):
    """USER's desktop is stopped, so that the change that is asked for next waits
    for it; the host presses Return at the word printed here."""
    pid = int(p.compositor(user))
    os.kill(pid, signal.SIGSTOP)
    print("g45 " + "waits", flush=True)
    return pid


def asleep(user, other):
    """The computer is put to sleep in the middle of the change to USER, who was
    picked at the sign-in screen over OTHER's desktop. The host wakes it."""
    since, before = now(), sleeps_done()
    pid = change_begins(user)
    try:
        came = p.wait(lambda: os.path.exists("/run/rouge/accounts/changing"), 20)
        p.fact("the sleep was asked", p.sh("systemctl suspend 2>&1; echo rc=$?; sleep 3; journalctl -b -u systemd-logind -u systemd-suspend -o cat --no-pager | tail -8")[1])
        woke = p.wait(lambda: sleeps_done() > before, 90)
    finally:
        os.kill(pid, signal.SIGCONT)
    p.check("the computer slept in the middle of the change, and woke", came and woke, f"{came} {woke}")
    ended = p.wait(lambda: given_up(since), 10) and given_up(since)
    entry = [float(m[1]) for m in re.finditer(r"^\[ *([0-9.]+)\].*PM: suspend entry", p.out("journalctl -b -k -o short-monotonic --no-pager"), re.M)
             if float(m[1]) >= since]
    p.check("the change was given up for the sleep, before the computer slept", ended and ended[0][1] == "sleep"
            and entry and ended[0][0] <= entry[0], f"{ended} suspend entry {entry}")
    here = p.wait(lambda: p.g.greeter_front() and is_seen(SCREEN), 30)
    p.check("after the wake the sign-in screen is in front, and nobody was brought forward", here
            and not os.path.exists("/run/rouge/accounts/changing"), f"{p.where()} {control(SCREEN, 'lock_state')}")
    p.check(f"both desktops are behind and locked", stage(user) == "locked" and stage(other) == "locked",
            f"{stage(user)} {stage(other)}")


def signed_out_midway(user, other):
    """USER is signed out after their desktop was brought forward and before its
    first frame: the sign-in screen, which asked, comes back."""
    since = now()
    print("g45 " + "waits", flush=True)
    pid, there, end = int(p.compositor(user)), tty(user), time.time() + 30
    at = ""
    while at != there and time.time() < end:
        with open("/sys/class/tty/tty0/active") as f:
            at = f.read().strip()
    os.kill(pid, signal.SIGSTOP)
    rc, o = p.sh(f"rouge-accounts signout {user}")
    p.check(f"{user} is signed out right after being brought forward", at == there and rc == 0
            and p.sh(f"mountpoint -q /home/{user}")[0] != 0, f"{at} {o[-200:] if rc else ''}")
    ended = p.wait(lambda: given_up(since), 20) and given_up(since)
    p.check("the change was given up, so that the sign-out came in the middle of it", bool(ended), ended)
    # The rules, which waited for the change, have had their look.
    p.wait(lambda: p.out("systemctl list-units --state=activating --no-legend --plain 'rouge-screen*'") == "", 30)
    here = p.wait(lambda: p.g.greeter_front() and is_seen(SCREEN), 30)
    p.check("the sign-in screen is in front, and takes a press", here and stage(other) == "locked",
            f"{p.where()} {control(SCREEN, 'lock_state')}")


def came_alone(user):
    """Return on USER at the sign-in screen, the only one who is signed in."""
    p.check(f"Return on {user} brings their own locked screen", p.wait(lambda: p.front() == tty(user) and is_seen(user), 20),
            f"{p.where()} {control(user, 'lock_state')}")


def open_again(user):
    p.check(f"{user}'s own password opens it", p.wait(lambda: stage(user) == "open", 20), f"{lines(user)[-3:]} {stage(user)}")


if __name__ == "__main__":
    p = helpers()
    globals()[sys.argv[1]](*sys.argv[2:])
    print(f"end {sys.argv[1]}", flush=True)
