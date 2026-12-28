#!/usr/bin/env python3
"""G44 in the guest (task T2398; spec 34, section 2.1): the look of the sign-in
screen, which a program draws over the compositor's plain cover. The test
types on the machine's keyboard and reads the screen.

Run as root: `sign-in-look-guest.py PHASE [USER]`. It prints
`check NAME: True|False ...`, `fact NAME: ...` and at its end `end PHASE`.
"""
import importlib.util
import json
import os
import pwd
import signal
import socket
import subprocess
import sys
import time

RUN, PASSWORD = "/run/g44", "g44trial12345"
FIRST, SECOND = "g44a", "g44b"
UNIT = "rouge-greeter.service"
# The image's own piece, and the machine's in its place.
PIECE, OWN = "/usr/share/rouge/shell.d/lock.shell", "/etc/rouge/shell.d/lock.shell"
# How long the program is held back, where something is typed before it comes.
LATE = 12

spec = importlib.util.spec_from_file_location("greeter_guest", f"{RUN}/greeter-guest.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
sh, out, check, wait = g.sh, g.out, g.check, g.wait


def fact(name, value):
    print(f"fact {name}: {value}", flush=True)


def uid():
    return pwd.getpwnam("rouge-greeter").pw_uid


def state():
    """The lock's, from the compositor; {} while it does not answer."""
    try:
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(5)
            s.connect(f"/run/user/{uid()}/wayland-1.control")
            s.sendall(b"{\"cmd\": \"lock_state\"}\n")
            return json.loads(s.makefile().readline())
    except (OSError, ValueError):
        return {}


def shown():
    """On how many screens the program is seen; None: not known."""
    return state().get("program", {}).get("shown")


def told_people():
    """The compositor has the list as it is (a development machine has one account more)."""
    # The service keeps one file here for each account.
    n = len([x for x in os.listdir("/run/rouge/accounts-list") if x.endswith(".json")])
    return n > 0 and f"the accounts: {n}\n" in g.said() + "\n"


def is_drawn():
    p = state().get("program", {})
    return bool(p.get("shown")) and p["told"] == p["drawn"]


def compositor():
    return int(out(f"systemctl show -P MainPID {UNIT}") or 0)


def pieces():
    """What the compositor has started: {process: its command line}."""
    rows = out(f"pgrep -P {compositor()} -a").splitlines()
    # (sd-pam) is the unit's own: it closes the login session.
    return {int(x.split(None, 1)[0]): x.split(None, 1)[1] for x in rows if " " in x and "(sd-pam)" not in x}


def program():
    return next((pid for pid, line in pieces().items() if "/apps/lock" in line), None)


def piece(command):
    """The machine's own piece in the place of the image's; None takes it away."""
    if command is None:
        if os.path.exists(OWN):
            os.unlink(OWN)
        return
    sh("mkdir -p /etc/rouge/shell.d && chmod 755 /etc/rouge /etc/rouge/shell.d")
    with open(OWN, "w") as f:
        f.write(f"command = {command}\nlock = yes\n")
    os.chmod(OWN, 0o644)


def own_command():
    with open(PIECE) as f:
        return next(x.split("=", 1)[1].strip() for x in f if x.startswith("command"))


def boot():
    """What the start of the machine left, with nothing changed."""
    for line in out("journalctl -b -o short-monotonic --no-pager -t rouge-greeter -u rouge-screen.service -u rouge-screen-late.service "
                    "| grep -E 'the cover is on the screen|READY=1|is in: |is in front|accounts: '").splitlines():
        fact("the start", line)
    check("the sign-in screen is in front", wait(g.greeter_front, 30), g.state())


def setup():
    """One person, a session as the product has it, and the socket that tells the lock's state."""
    ok = sh(f"rouge-accounts create {FIRST} --size 1G", env={"NEWPASSWORD": PASSWORD})[0] == 0
    for unit, more in (("rouge-session@.service", ""), (UNIT, " --control")):
        with open(f"/usr/lib/systemd/system/{unit}") as f:
            real = [x.strip() for x in f if x.startswith("ExecStart=")]
        ok = ok and len(real) == 1
        g.drop_in(unit, "90-g44", f"[Service]\nExecStart=\n{real[0]}{more}\n")
    check("one person, and the units as shipped but for the control socket", ok)
    start("one person")


def start(name):
    """The sign-in screen started again, followed until the program is seen."""
    sh(f"systemctl stop {UNIT}")
    begin = time.monotonic()
    p = subprocess.Popen(["systemctl", "start", UNIT])
    cover = look = None
    early = False
    while time.monotonic() - begin < 20 and look is None:
        now = state()
        if now.get("lock", {}).get("shown") and cover is None:
            cover = time.monotonic() - begin
            early = now["program"]["shown"] == 0
        if now.get("program", {}).get("shown"):
            look = time.monotonic() - begin
        time.sleep(0.01)
    p.wait()
    ready = int(out(f"systemctl show -P ActiveEnterTimestampMonotonic {UNIT}")) / 1e6 - begin
    fact(f"{name}: seconds from the start of the unit", f"to the cover {cover and round(cover, 2)}, to the look "
         f"{look and round(look, 2)}, to READY=1 {ready:.2f}")
    fact(f"{name}: ready", [x for x in g.said().splitlines() if "READY=1" in x or "is in: " in x])
    check(f"{name}: the plain cover comes first, and the program after it", early and look is not None, state())
    check(f"{name}: the program has drawn what it was told", wait(is_drawn, 10) and wait(told_people, 5), state())


def alone():
    """What runs there, as whom, with which limits, and what it takes."""
    runs, main = pieces(), compositor()
    check("the program is the one piece that is started", len(runs) == 1 and program() is not None, runs)
    of_user = out(f"ps -u {uid()} -o pid=,ppid=,args=")
    fact("all of its user's processes", "\n" + of_user)
    limits = {}
    for pid in (main, *runs):
        with open(f"/proc/{pid}/status") as f:
            s = dict(x.rstrip("\n").split(":", 1) for x in f if ":" in x)
        limits[pid] = [set(s["Uid"].split()), int(s["CapEff"], 16), int(s["CapBnd"], 16), s["Seccomp"].strip()]
    check("it has the limits of the screen's unit: its user, no capability, the filter of system calls",
          len(limits) > 1 and all(x == [{str(uid())}, 0, 0, "2"] for x in limits.values()), limits)
    takes(main, *runs)
    fact("what it has written in its home", out("du -sk /run/rouge-greeter | cut -f1") + " KiB, "
         + out("find /run/rouge-greeter -type f | wc -l") + " files")
    fact("what the screen's user was refused", out(f"journalctl -b --no-pager -o cat _UID={uid()} "
         "| grep -i -E 'denied|not permitted|refused|EPERM|EACCES|error|fail' | sort | uniq -c | tail -12") or "nothing")


def takes(*pids):
    def ticks(pid):
        with open(f"/proc/{pid}/stat") as f:
            x = f.read().rsplit(")", 1)[1].split()
        return int(x[11]) + int(x[12])

    was = {pid: ticks(pid) for pid in pids}
    time.sleep(10)
    for pid in pids:
        pss = out(f"awk '/^Pss:/ {{print $2}}' /proc/{pid}/smaps_rollup")
        fact(f"memory and processor of {out(f'cat /proc/{pid}/comm')}",
             f"{int(pss) / 1024:.0f} MiB (Pss), {(ticks(pid) - was[pid]) / os.sysconf('SC_CLK_TCK') * 10:.1f} % of one processor over 10 s")


def two():
    ok = sh(f"rouge-accounts create {SECOND} --size 1G", env={"NEWPASSWORD": PASSWORD})[0] == 0
    # FIRST is the last who signed in, and so the one who is chosen.
    ok = ok and sh(f"rouge-accounts signin {FIRST} && rouge-accounts signout {FIRST}", env={"PASSWORD": PASSWORD})[0] == 0
    check("a second person", ok)
    start("two people")


def drawn():
    check("the program has drawn it", wait(is_drawn, 10), state())


def late():
    """The program held back, as on a slow start: there is time to type on the cover."""
    with open(f"{RUN}/late.py", "w") as f:
        f.write(f"import os, sys, time\ntime.sleep({LATE})\nos.execv(sys.argv[1], sys.argv[1:])\n")
    os.chmod(f"{RUN}/late.py", 0o644)
    piece(f"/usr/bin/python3 -I {RUN}/late.py {own_command()}")
    sh(f"systemctl restart {UNIT}")
    check("the cover is there before the program", wait(lambda: told_people(), 10) and shown() == 0, state())


def begun():
    check("the first half is typed, and the program is still not there", shown() == 0, state())
    check("then it comes", wait(is_drawn, LATE + 20), state())
    piece(None)


def came(user):
    g.came(user)
    left = f"pgrep -u {uid()} -a | grep -E 'node|kit-react|rouge-compositor'"
    gone = wait(lambda: not out(left) and not os.path.exists("/run/rouge-greeter"), 10)
    check("after the sign-in nothing of the sign-in screen runs or is kept", gone, f"{out(left)} {out('ls -A /run/rouge-greeter')}")


def back(user):
    begin = time.monotonic()
    rc = sh(f"rouge-accounts signout {user}")[0]
    took = time.monotonic() - begin
    here = wait(lambda: g.greeter_front() and told_people(), 30)
    fact("a sign-out", f"answered after {took:.2f} s, the sign-in screen in front {time.monotonic() - begin:.2f} s after it was asked")
    check("the sign-out brings the sign-in screen back", rc == 0 and here, g.state())


def looks():
    check("the program is there again", wait(is_drawn, 30), state())


def killed():
    """It dies: the cover until the next one has drawn."""
    pid = program()
    if not pid:
        return check("killed: a program runs", False, pieces())
    os.kill(pid, signal.SIGKILL)
    begin = time.monotonic()
    cover = wait(lambda: shown() == 0, 3)
    check("killed: the cover is seen", cover, state())
    check("killed: another one is started and seen", wait(is_drawn, 30) and program() not in (None, pid), f"{pieces()} {state()}")
    fact("killed: seconds until the next one is seen", round(time.monotonic() - begin, 1))


def stopped():
    """It hangs, stood in for by SIGSTOP. A stopped one is told nothing new until something changes: a key does."""
    pid = program()
    if not pid:
        return check("stopped: a program runs", False, pieces())
    os.kill(pid, signal.SIGSTOP)
    check("stopped: a program that hangs", out(f"ps -o state= -p {pid}").startswith("T"), pid)


def covered():
    check("stopped: the cover is seen", wait(lambda: shown() == 0, 3), state())


def dead():
    """One that ends as soon as it is started, each time."""
    piece("/usr/bin/false")
    sh(f"systemctl restart {UNIT}")
    here = wait(lambda: told_people(), 10)
    time.sleep(3)
    ends = sum("lock" in x and "ended" in x for x in g.said().splitlines())
    check("dead: the cover is seen", here and shown() == 0, state())
    fact("dead: lines that say it ended", ends)


if __name__ == "__main__":
    globals()[sys.argv[1]](*sys.argv[2:])
    print(f"end {sys.argv[1]}", flush=True)
