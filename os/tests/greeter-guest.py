#!/usr/bin/env python3
"""G20's part in the guest (task T1306): the TEST image's sign-in screen, its
rules (rouge-screen) and its helper (rouge-accounts greet). Run as root, the
sign-in screen on the screen. Each check is a line `check NAME: True|False ...`.

The helper answers the sign-in screen's compositor alone, so for its checks
this file plays that compositor (`greeter`) and a person's (`session`), by
drop-ins: the image's compositor has no sign-in words and says no `shown N`
yet. `attacks` none; it only asks.
"""

import json
import os
import socket
import subprocess
import sys
import time

RUN = "/run/g20"
USER = "g20"
PASSWORD = "g20-trial-12345"


def sh(cmd, timeout=120, env=None):
    p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, timeout=timeout,
                       env=dict(os.environ, **(env or {})))
    return p.returncode, p.stdout.strip()


def out(cmd):
    return sh(cmd)[1]


def check(name, ok, detail=""):
    print(f"check {name}: {bool(ok)} {' | '.join(str(detail).splitlines())[-400:]}", flush=True)


def wait(cond, limit):
    t = time.monotonic()
    while time.monotonic() - t < limit:
        if cond():
            return True
        time.sleep(0.1)
    return cond()


def active(unit):
    return out(f"systemctl is-active {unit}") == "active"


def front():
    return out("cat /sys/class/tty/tty0/active")


def greeter_front():
    return active("rouge-greeter.service") and front() == "tty1"


def open_folder():
    return sh(f"mountpoint -q /home/{USER}")[0] == 0


def session():
    return f"rouge-session@{USER}.service"


def state():
    return (f"front={front()} greeter={out('systemctl is-active rouge-greeter')} "
            f"session={out('systemctl is-active ' + session())} folder={'open' if open_folder() else 'closed'} "
            f"permit={os.path.exists(f'/run/rouge-session/{USER}.permit')}")


def drop_in(unit, name, text):
    d = f"/run/systemd/system/{unit}.d"
    os.makedirs(d, exist_ok=True)
    with open(f"{d}/{name}.conf", "w") as f:
        f.write(text)
    sh("systemctl daemon-reload")


def undo(unit, name):
    os.unlink(f"/run/systemd/system/{unit}.d/{name}.conf")
    sh("systemctl daemon-reload")


# --- the rules ------------------------------------------------------------

def start():
    """What the start left."""
    check("greeter in front at the start", wait(greeter_front, 30), state())
    sid = out("loginctl show-seat seat0 -p ActiveSession --value")
    s = out(f"loginctl show-session {sid} -p Class -p Name -p Service -p Type -p VTNr | tr '\\n' ' '")
    check("its session", all(x in s for x in ("Class=greeter", "Name=rouge-greeter", "Service=rouge-greeter",
                                              "Type=wayland", "VTNr=1")), s)
    pid = out("systemctl show -P MainPID rouge-greeter")
    st = out(f"grep -E '^(Uid|CapEff|CapBnd)' /proc/{pid}/status | tr '\\n\\t' '  '")
    check("its process has no root and no capability",
          "Uid: 0 " not in st and "CapEff: 0000000000000000" in st and "CapBnd: 0000000000000000" in st, st)
    check("no text login", not active("getty@tty1.service") and not os.path.exists("/run/rouge-text-login"),
          out("systemctl is-active getty@tty1"))


def kills():
    """Six kills in a row, the last with the restart's longest pause: back each
    time, the unit never failed."""
    times = []
    for _ in range(6):
        pid = out("systemctl show -P MainPID rouge-greeter")
        if pid in ("", "0"):
            times.append(None)
            break
        t = time.monotonic()
        os.kill(int(pid), 9)
        back = wait(lambda: active("rouge-greeter") and out("systemctl show -P MainPID rouge-greeter") not in (pid, "0"), 20)
        times.append(round(time.monotonic() - t, 1) if back else None)
    check("greeter back after each of six kills, within 12 s", all(t is not None and t <= 12 for t in times), times)
    check("greeter in front after them", wait(greeter_front, 5), state())


def signin():
    return sh(f"rouge-accounts signin {USER}", env={"PASSWORD": PASSWORD})[0] == 0


def leaving():
    """A session ends, crashes past its limit, and is signed out."""
    sh(f"rouge-accounts create {USER} --size 2G", env={"NEWPASSWORD": PASSWORD})
    ok = signin() and sh(f"rouge-session start {USER}")[0] == 0
    check("a session starts over the greeter", ok and wait(lambda: front() == "tty8", 10), state())
    sh(f"systemctl stop {session()}")
    check("its end brings the greeter back", wait(greeter_front, 20), state())

    sh(f"rouge-session start {USER}")
    for _ in range(12):
        if out(f"systemctl is-failed {session()}") == "failed":
            break
        sh(f"systemctl kill -s KILL {session()}")
        wait(lambda: active(session()) or out(f"systemctl is-failed {session()}") == "failed", 30)
    failed = out(f"systemctl is-failed {session()}") == "failed"
    check("a session killed past its limit leaves the greeter in front", failed and wait(greeter_front, 30), state())
    sh(f"systemctl reset-failed {session()}")

    def signout():
        signin()
        sh(f"rouge-session start {USER}")
        wait(lambda: front() == "tty8", 10)
        t = time.monotonic()
        rc = sh(f"rouge-accounts signout {USER}")[0]
        return rc, round(time.monotonic() - t, 2)

    rc, usual = signout()
    check("a sign-out leaves the greeter in front", rc == 0 and wait(greeter_front, 10), f"rc={rc} {usual} s {state()}")
    drop_in("rouge-screen@.service", "g20", "[Service]\nExecStart=\nExecStart=/usr/bin/sleep 60\n")
    rc, broken = signout()
    check("a sign-out with the screen's unit hanging takes 2 s more at most, and succeeds",
          rc == 0 and not open_folder() and broken - usual <= 2.6, f"rc={rc} {broken} s, usual {usual} s")
    sh(f"systemctl stop rouge-screen@{USER}.service")
    undo("rouge-screen@.service", "g20")
    sh("systemctl start rouge-screen.service")
    sh("chvt 1")


# --- the helper, with stand-ins --------------------------------------------

def command(value):
    try:
        os.unlink(f"{RUN}/out")
    except FileNotFoundError:
        pass
    with open(f"{RUN}/cmd.new", "w") as f:
        json.dump(value, f)
    os.chmod(f"{RUN}/cmd.new", 0o666)
    os.replace(f"{RUN}/cmd.new", f"{RUN}/cmd")


def lines():
    try:
        with open(f"{RUN}/out") as f:
            return f.read().splitlines()
    except OSError:
        return []


def try_password(password):
    command({"op": "signin", "user": USER, "password": password})
    # An answer, not the end of the connection: after `done` the helper stops
    # the sign-in screen, and nothing is left to read the end.
    wait(lambda: any('"answer"' in x for x in lines()), 40)
    time.sleep(1)
    got = [json.loads(x) for x in lines() if x.startswith("{")]
    return got[-1] if got else None


def helper():
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o777)
    me = os.path.abspath(__file__)
    for unit, role in (("rouge-greeter.service", "greeter"), ("rouge-session@.service", "session")):
        drop_in(unit, "g20", f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {me} {role}\n")
    sh("systemctl restart rouge-greeter")
    wait(greeter_front, 20)

    uid = out("id -u rouge-greeter")
    ask = ("python3 -c 'import socket; s=socket.socket(socket.AF_UNIX); s.settimeout(5); "
           "s.connect(\"/run/rouge/greet\"); s.sendall(b\"{\\\"op\\\":\\\"list\\\"}\\n\"); print(len(s.recv(100)))'")
    for who, cmd in (("root", ask), ("another program of the greeter's user",
                                      f"setpriv --reuid={uid} --regid={uid} --clear-groups {ask}")):
        rc, got = sh(f"{cmd} 2>&1")
        # Closed unread: an end of file, or a reset.
        check(f"{who} is not answered", got.endswith("\n0") or got == "0" or "ConnectionResetError" in got, got[-200:])

    command({"op": "list"})
    wait(lambda: any(USER in x for x in lines()), 10)

    def listed():
        got = [json.loads(x[5:]) for x in lines() if x.startswith("list {")]
        return next((a for a in got[-1]["accounts"] if a["user"] == USER), None) if got else None

    check("the list has the account", listed() and listed()["state"] == "inactive", listed())
    signin()
    wait(lambda: (listed() or {}).get("state") == "active", 10)
    os.makedirs("/run/rouge/accounts/closing", exist_ok=True)
    with open(f"/run/rouge/accounts/closing/{USER}", "w") as f:
        f.write("data_may_be_lost")
    sh(f"rouge-accounts signout {USER}")
    wait(lambda: (listed() or {}).get("unsaved"), 10)
    check("a list opened before a sign-out that could not save ends with the account marked",
          (listed() or {}).get("state") == "inactive" and listed()["unsaved"], listed())
    sh("systemctl restart rouge-greeter")
    wait(greeter_front, 20)

    def clean(a):
        return (greeter_front() and not open_folder() and not active(session())
                and not os.path.exists(f"/run/rouge-session/{USER}.permit"))

    a = try_password("not-the-password")
    check("a wrong password", a and a.get("answer") == "wrong" and clean(a), f"{a} {state()}")
    for mark, at, text in (("no-frame", "frame", "a session that shows no frame"),
                           ("no-ready", "ready", "a session that never gets ready")):
        open(f"{RUN}/{mark}", "w").close()
        t = time.monotonic()
        a = try_password(PASSWORD)
        took = round(time.monotonic() - t, 1)
        os.unlink(f"{RUN}/{mark}")
        ok = wait(lambda: clean(a), 15)
        check(f"{text}: failed at {at}, nothing left", a == {"answer": "failed", "at": at} and ok,
              f"{a} in {took} s {state()}")
        wait(greeter_front, 20)
    a = try_password(PASSWORD)
    check("the right password: the session in front, the greeter gone",
          a == {"answer": "done"} and wait(lambda: front() == "tty8" and not active("rouge-greeter"), 10),
          f"{a} {state()}")
    check("the password is in no journal", out(f"journalctl -b -o cat --no-pager | grep -c -F {PASSWORD}") == "0")
    sh(f"rouge-accounts signout {USER}")
    check("its sign-out brings the greeter back", wait(greeter_front, 20), state())
    for unit in ("rouge-greeter.service", "rouge-session@.service"):
        undo(unit, "g20")
    print("journal:")
    print(out("journalctl -b -u rouge-greet -o cat --no-pager | tail -20"))


# --- the stand-ins ----------------------------------------------------------

def notify(text):
    a = os.environ["NOTIFY_SOCKET"]
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as s:
        s.sendto(text.encode(), "\0" + a[1:] if a[0] == "@" else a)


def stand_greeter():
    """The sign-in screen's compositor: ready, then each command of RUN/cmd,
    its answers as lines of RUN/out."""
    def say(x):
        with open(f"{RUN}/out", "a") as f:
            f.write(x + "\n")

    notify("READY=1")
    lists = None
    while True:
        time.sleep(0.05)
        if lists:
            try:
                for line in lists.recv(65536).decode().splitlines():
                    say("list " + line)
            except BlockingIOError:
                pass
        try:
            with open(f"{RUN}/cmd") as f:
                c = json.load(f)
            os.unlink(f"{RUN}/cmd")
        except (OSError, ValueError):
            continue
        s = socket.socket(socket.AF_UNIX)
        s.connect("/run/rouge/greet")
        if c["op"] == "list":
            s.sendall(b'{"op":"list"}\n')
            s.setblocking(False)
            lists = s
            continue
        pw = c["password"].encode()
        s.sendall(json.dumps({"op": "signin", "user": c["user"], "length": len(pw)}).encode() + b"\n" + pw)
        for line in s.makefile():
            say(line.strip())
        say("end")


def stand_session():
    """A person's compositor: ready, and `shown N` each time its session comes
    to the front."""
    if os.path.exists(f"{RUN}/no-ready"):
        time.sleep(1000)
    notify("READY=1")
    n, was = 0, False
    while True:
        here = out(f"loginctl show-session {os.environ['XDG_SESSION_ID']} -p Active --value") == "yes"
        if here and not was and not os.path.exists(f"{RUN}/no-frame"):
            n += 1
            notify(f"STATUS=shown {n}")
        was = here
        time.sleep(0.05)


if __name__ == "__main__":
    {"start": start, "kills": kills, "leaving": leaving, "helper": helper,
     "greeter": stand_greeter, "session": stand_session}[sys.argv[1]]()
