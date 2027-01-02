#!/usr/bin/env python3
"""G42's part in the guest (task T2442; spec 34): a desktop that hangs in front
of a person, stood in for by SIGSTOP to its compositor. The unit's watch
(T2425) ends it, it starts again, locked, and the third in a row ends at the
sign-in screen. The test types the password, on the machine's keyboard.

Run as root: `desktop-watch-guest.py setup | opened | first | again | row`. It
prints `check NAME: True|False ...` and `fact NAME: ...`. After a hang that is
not ended nothing more is tried.
"""
import glob
import importlib.util
import json
import os
import pwd
import signal
import socket
import sys
import time

RUN, USER, PASSWORD = "/run/g42", "g42", "g42trial12345"
UNIT = f"rouge-session@{USER}.service"
# What the course of it is told from: the service manager's lines and the compositor's.
COURSE = ("READY=1 sent", "the password can be checked", "the lock: ", "locked: ", "Watchdog timeout", "Main process exited",
          "Scheduled restart", "repeated too quickly", "Failed with result")

spec = importlib.util.spec_from_file_location("greeter_guest", f"{RUN}/greeter-guest.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
sh, out, check, wait = g.sh, g.out, g.check, g.wait


def fact(name, value):
    print(f"fact {name}: {value}", flush=True)


def unit():
    said = out(f"systemctl show {UNIT} -p Result -p ActiveState -p SubState -p MainPID -p NRestarts -p WatchdogUSec "
               "-p ActiveEnterTimestampMonotonic")
    return dict(x.split("=", 1) for x in said.splitlines())


def runs():
    return unit()["ActiveState"] == "active"


def uid():
    return pwd.getpwnam(USER).pw_uid


def login_session():
    return out(f"loginctl show-user {uid()} -p Display --value")


def lines():
    """What was said of the session: (seconds, words), by the clock of time.monotonic()."""
    raw = out(f"journalctl -b -o json --no-pager UNIT={UNIT} + SYSLOG_IDENTIFIER=rouge-compositor")
    rows = [json.loads(x) for x in raw.splitlines()]
    return [(int(r["__MONOTONIC_TIMESTAMP"]) / 1e6, str(r.get("MESSAGE"))) for r in rows]


def told(words, since):
    """The first line since then that has these words."""
    return next(((t, m) for t, m in lines() if t >= since and words in m), None)


def lock_state():
    """What the compositor says of the lock."""
    try:
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(5)
            s.connect(glob.glob(f"/run/user/{uid()}/wayland-*.control")[0])
            s.sendall(b'{"cmd": "lock_state"}\n')
            return json.loads(s.makefile().readline())["lock"]
    except (OSError, IndexError, ValueError, KeyError) as e:
        return {"stage": f"no answer ({type(e).__name__})"}


def stage():
    return lock_state()["stage"]


def is_locked(since):
    """Locked and in front, and the account service has said that it checks the password."""
    def is_there():
        lock = lock_state()
        return lock["stage"] == "locked" and lock["in_front"] and told("the password can be checked", since)

    return wait(is_there, 30)


def setup():
    ok = sh(f"rouge-accounts create {USER} --size 1G", env={"NEWPASSWORD": PASSWORD})[0] == 0
    # As the product starts it, so locked, with the socket that tells the lock's stage.
    with open("/usr/lib/systemd/system/rouge-session@.service") as f:
        real = [x.strip() for x in f if x.startswith("ExecStart=")]
    g.drop_in("rouge-session@.service", "90-g42", f"[Service]\nExecStart=\n{real[0]} --control\n")
    ok = ok and sh(f"rouge-accounts signin {USER}", env={"PASSWORD": PASSWORD})[0] == 0
    ok = ok and sh(f"rouge-session start {USER}")[0] == 0
    check("signed in: the desktop is there, locked", ok and len(real) == 1 and is_locked(0), f"{stage()} {unit()}")


def opened(when):
    check(f"{when}: the password opens it", wait(lambda: stage() == "open", 15), lock_state())


def hang(n):
    """Stops the compositor and does nothing else. When that was; None: the watch did not end it."""
    was = unit()
    pid = int(was["MainPID"])
    if not pid:  # never `kill 0`: that is our own process group
        check(f"hang {n}: ended by the watch", False, "no compositor runs")
        return None
    start = time.monotonic()
    os.kill(pid, signal.SIGSTOP)
    gone = wait(lambda: not os.path.exists(f"/proc/{pid}"), 40)
    took, now = time.monotonic() - start, unit()
    if not gone:
        os.kill(pid, signal.SIGKILL)
    # 30 s after the last sign of life, which may be 10 s old at the stop.
    by_watch = gone and now["Result"] == "watchdog" and 19.5 < took < 32
    check(f"hang {n}: ended by the watch", by_watch, f"{'gone after' if gone else 'NOT ended in'} {took:.1f} s, "
          f"Result {now['Result']}; WatchdogUSec {was['WatchdogUSec']} at the stop")
    if not by_watch:
        return None
    # The process is gone a moment before its manager writes that down.
    wait(lambda: told("Main process exited", start), 10)
    asked, end = told("Watchdog timeout", start), told("Main process exited", start)
    fact(f"hang {n}: from the signal to the end of the process", f"{end[0] - asked[0]:.3f} s" if asked and end else "not said")
    dump = out(f"coredumpctl --no-pager list {pid} 2>&1")
    kept = glob.glob("/var/lib/systemd/coredump/*rouge-compositor*")
    check(f"hang {n}: no core", end and "code=killed, status=6/ABRT" in end[1] and "No coredumps found" in dump and not kept,
          f"{end and end[1]} | {dump[-120:]} | {kept}")
    return start


def first():
    # Beside the compositor's end, which leaves no core: the same end of another program is seen.
    sh("systemd-run --quiet --wait --collect --unit=g42-core /usr/bin/python3 -I -c 'import os; os.abort()'")
    seen = wait(lambda: "python3" in out("coredumpctl --no-pager list COREDUMP_UNIT=g42-core.service 2>&1"), 15)
    check("a program that aborts is in the list of cores", seen)
    old, was = login_session(), unit()
    start = hang(1)
    if start is None:
        return
    back = wait(lambda: runs() and login_session() not in ("", old), 30)
    now = unit()
    check("started again: a new process in a new login session", back and now["SubState"] == "running"
          and now["MainPID"] != was["MainPID"] and int(now["NRestarts"]) == int(was["NRestarts"]) + 1,
          f"session {old} then {login_session()}, {now}")
    check("it is locked, and the password can be checked", is_locked(start), stage())
    for what in ("Main process exited", "READY=1 sent", "the password can be checked"):
        at = told(what, start)
        fact(f"from the stop to `{what}`", f"{at[0] - start:.1f} s" if at else "not said")


def row():
    """Two hangs more, each 10 s after a start: with the first, three in a row."""
    for n in (2, 3):
        wait(runs, 30)
        since = int(unit()["ActiveEnterTimestampMonotonic"]) / 1e6
        time.sleep(max(0.0, since + 10 - time.monotonic()))
        if hang(n) is None:
            return
    over = (wait(lambda: unit()["ActiveState"] == "failed", 30) and told("repeated too quickly", 0)
            and wait(g.greeter_front, 30))
    ended = time.monotonic()
    check("the third in a row: not started again, and the sign-in screen is in front", over, f"{unit()} {g.front()}")
    begin = None
    for t, m in lines():
        if any(x in m for x in COURSE):
            begin = begin or t
            fact("the course", f"{t - begin:6.1f} s  {m[:150]}")
    fact("the course", f"{ended - begin:6.1f} s  the sign-in screen {'was seen' if over else 'is NOT'} in front")


if __name__ == "__main__":
    {"setup": setup, "opened": lambda: opened("at the start"), "first": first,
     "again": lambda: opened("after the hang"), "row": row}[sys.argv[1]]()
    # The test takes a phase for run only with this line.
    print(f"end {sys.argv[1]}", flush=True)
