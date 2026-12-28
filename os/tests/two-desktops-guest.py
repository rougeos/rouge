#!/usr/bin/env python3
"""G45 in the guest (task T1940; spec 26 section 18.4): two people signed in,
each with the image's own desktop, and a change from one to the other.

What is real: the account service with its switch on (ROUGE_BETWEEN_PEOPLE=on,
for this test alone), both compositors, both programs that draw the locked
screen, the press on the button there, and what is typed.

PLAYED BY THE TEST:
- the sign-in screen, by G20's stand-in;
- the name. The button asks for the sign-in screen, which cannot be one of the
  two yet. A go-between on the line of the program that draws (`asks`) puts the
  other's name into that one word, and passes on everything else as it is.

Run as root beside two-people-guest.py and greeter-guest.py: `two-desktops-guest.py
PHASE [USER ...]`. It prints `check NAME: True|False ...`, `fact NAME: ...` and at
its end `end PHASE`.
"""
import glob
import importlib.util
import json
import os
import pwd
import select
import socket
import sys
import time

RUN = "/run/g27"  # where two-people-guest.py looks for its own helper
SAID = "/run/g20"  # that helper's folder: a person's program may write in it
LINE = "ROUGE_SHELL_LOCK"
# The image's piece that draws the locked screen, and the machine's in its place.
PIECE, OWN = "/usr/share/rouge/shell.d/lock.shell", "/etc/rouge/shell.d/lock.shell"
OTHER = {"g27a": "g27b", "g27b": "g27a"}
LIMIT = 4


# --- the go-between, as the person --------------------------------------------

def passed(who, note, text):
    """A line of the program's: the word for somebody else gets the name."""
    if json.loads(text) != {"choose": None}:
        return text
    note(choose=OTHER[who])
    return json.dumps({"choose": OTHER[who]}).encode()


def asks(*command):
    """The program itself, as the process that the compositor started, with a
    process of ours between the two."""
    who = pwd.getpwuid(os.getuid()).pw_name
    theirs = socket.socket(fileno=int(os.environ[LINE]))
    ours, its = socket.socketpair()
    if who in OTHER and os.fork() == 0:
        its.close()
        os.close(int(os.environ["WAYLAND_SOCKET"]))
        between(who, theirs, ours)
        os._exit(0)
    if who in OTHER:
        theirs.set_inheritable(False)
        its.set_inheritable(True)
        os.environ[LINE] = str(its.fileno())
    os.execv(command[0], command)


def between(who, theirs, ours):
    log = open(f"{SAID}/line-{who}", "a")

    def note(**what):
        log.write(json.dumps({"t": round(time.monotonic(), 3), **what}) + "\n")
        log.flush()

    was, rest = None, {theirs: b"", ours: b""}
    while True:
        for s in select.select([theirs, ours], [], [])[0]:
            got = s.recv(65536)
            if not got:
                return
            *whole, rest[s] = (rest[s] + got).split(b"\n")
            for x in whole:
                if s is ours:
                    theirs.sendall(passed(who, note, x) + b"\n")
                    continue
                ours.sendall(x + b"\n")
                state = json.loads(x)
                now = {k: state.get(k) for k in ("stage", "typed", "check", "why", "field", "others", "change")}
                if "stage" in state and now != was:
                    note(**now)
                    was = now


# --- the test, as root ----------------------------------------------------------

def helpers():
    spec = importlib.util.spec_from_file_location("two_people_guest", f"{RUN}/two-people-guest.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def told(user):
    """What the go-between of USER's session has noted."""
    try:
        with open(f"{SAID}/line-{user}") as f:
            return [json.loads(x) for x in f if x.endswith("\n")]
    except OSError:
        return []


def last(user):
    """The last state that USER's program was told."""
    return next((x for x in reversed(told(user)) if "stage" in x), {})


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
    return f"tty{p.session(user).get('VTNr')}"


def memory():
    with open("/proc/meminfo") as f:
        said = dict(x.split(":", 1) for x in f)
    p.fact("memory", f"{int(said['MemAvailable'].split()[0]) // 1024} of {int(said['MemTotal'].split()[0]) // 1024} MiB available")


def signs_in(user, password, color):
    """USER at the sign-in screen's stand-in; then a window of one color, by
    which their desktop is known on the screen."""
    p.PASSWORD = password
    ok = p.sign_in(user) and p.wait(lambda: p.front() == tty(user), 10)
    # The service closes the sign-in screen behind them, and asks the rules once more.
    p.wait(lambda: not p.g.active("rouge-greeter.service"), 20)
    time.sleep(0.5)
    p.wait(lambda: p.out(f"systemctl is-active rouge-screen@{user}") in ("inactive", "failed"), 20)
    is_open = p.wait(lambda: stage(user) == "open", 20)
    p.check(f"{user} is signed in, and their own desktop opens", ok and is_open, f"{p.where()} {control(user, 'lock_state')}")
    u = pwd.getpwnam(user)
    p.sh(f"setpriv --reuid={u.pw_uid} --regid={u.pw_gid} --init-groups -- env -i PATH=/usr/bin XDG_RUNTIME_DIR=/run/user/{u.pw_uid} "
         f"systemd-run --user --quiet --collect --unit=g45-window -- /usr/libexec/rouge-test/graphics/rouge-gfx-client shm "
         f"--color {color} --size 700x300 --seconds 3000")
    memory()


def setup(*people):
    """PEOPLE: name, password and color of each, joined by a colon."""
    g = p.g
    os.makedirs(SAID, exist_ok=True)
    os.chmod(SAID, 0o777)
    people = [x.split(":") for x in people]
    for user, password, _ in people:
        rc, o = p.sh(f"rouge-accounts create {user} --size 1G", env={"NEWPASSWORD": password})
        p.check(f"{user} created", rc == 0, o[-200:] if rc else "")
    # The product's own command line, so not open from the start, with the socket that tells the lock's state.
    with open("/usr/lib/systemd/system/rouge-session@.service") as f:
        real = [x.strip() for x in f if x.startswith("ExecStart=")]
    g.drop_in("rouge-session@.service", "90-g45", f"[Service]\nExecStart=\n{real[0]} --control\n")
    g.drop_in("rouge-accounts.service", "g45", "[Service]\nEnvironment=ROUGE_BETWEEN_PEOPLE=on\n")
    g.drop_in("rouge-greeter.service", "g45", f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/greeter-guest.py greeter\n")
    with open(PIECE) as f:
        command = next(x.split("=", 1)[1].strip() for x in f if x.startswith("command"))
    p.sh("mkdir -p /etc/rouge/shell.d && chmod 755 /etc/rouge /etc/rouge/shell.d")
    with open(OWN, "w") as f:
        f.write(f"command = /usr/bin/python3 -I {RUN}/two-desktops-guest.py asks {command}\nlock = yes\n")
    os.chmod(OWN, 0o644)
    # Nobody is signed in: a planned stop of the service signs everybody out.
    p.sh("systemctl restart rouge-accounts")
    p.wait(lambda: p.sh("rouge-accounts list")[0] == 0, 30)
    p.sh("systemctl restart rouge-greeter")
    p.wait(g.greeter_front, 30)
    signs_in(*people[0])
    p.sign_in_screen()
    signs_in(*people[1])
    p.check("both are signed in, each with a desktop that knows the words", all(
        p.running(u) and p.wait(lambda: control(u, "lock_state").get("between", {}).get("others"), 10) for u in OTHER),
        f"{p.where()} {[control(u, 'lock_state') for u in OTHER]}")


def lock(user):
    control(user, "lock")
    p.check(f"{user} locks their screen", p.wait(lambda: is_seen(user), 10), control(user, "lock_state"))


def came(user, other):
    """USER has pressed the button: OTHER's locked screen comes."""
    asked = p.wait(lambda: any("choose" in x for x in told(user)[-20:]), 5)
    t = next((x["t"] for x in reversed(told(user)) if "choose" in x), None)
    p.check(f"the press on {user}'s locked screen asks for somebody else", asked, told(user)[-3:])
    if not asked:
        return
    here = p.wait(lambda: p.front() == tty(other), 15)
    pid = p.compositor(other)
    p.wait(lambda: p.shown_after(pid, t) is not None, 15)
    took = p.shown_after(pid, t)
    p.check(f"{other}'s first picture is on the screen within {LIMIT} s of the press on {user}'s",
            here and took is not None and took < LIMIT, f"{took} {p.where()}")
    p.fact(f"from the press on {user}'s screen to {other}'s first picture", f"{took if took is None else round(took, 2)} s")
    p.check(f"it is {other}'s own locked screen, drawn by its program", p.wait(lambda: is_seen(other), 10), control(other, "lock_state"))
    p.check("both are locked by the login service's word", is_marked(user) and is_marked(other), p.where())
    keys = {u: p.keys_of(p.compositor(u)) for u in OTHER}
    p.check(f"the keyboard and the pointer are {other}'s, and {user}'s desktop has none",
            p.all_are(keys[other], "live") and "live" not in keys[user].values(), keys)
    p.fact("the account service said", p.out("journalctl -b -u rouge-accounts -o cat --no-pager | grep 'between people' | tail -3") or "nothing")
    memory()


def refused(user, other):
    """USER's password was typed on OTHER's locked screen."""
    wrong = p.wait(lambda: last(other).get("check") == "wrong", 20)
    p.check(f"{user}'s password does not open {other}'s desktop", wrong and stage(other) == "locked", f"{last(other)} {stage(other)}")


def opened(user, other):
    """OTHER's own was typed there."""
    p.check(f"{other}'s own password opens it", p.wait(lambda: stage(other) == "open", 20), f"{last(other)} {stage(other)}")
    p.check(f"{user}'s desktop is behind and locked meanwhile, and heard no key", stage(user) == "locked" and is_marked(user)
            and p.running(user) and p.front() == tty(other) and not last(user).get("typed"), f"{last(user)} {p.where()}")


if __name__ == "__main__":
    if sys.argv[1] != "asks":
        p = helpers()
    globals()[sys.argv[1]](*sys.argv[2:])
    print(f"end {sys.argv[1]}", flush=True)
