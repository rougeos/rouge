#!/usr/bin/env python3
"""G20's part in the guest (task T1306): the TEST image's sign-in screen, its
rules (rouge-screen) and the account service's answers to it (greet.rs). Run
as root, the sign-in screen on the screen. Each check is a line
`check NAME: True|False ...`.

The service answers the sign-in screen's compositor alone there, so for the
checks of `helper` this file plays that compositor (`greeter`) and a person's
(`session`), by drop-ins: they make faults that the real ones do not. The
stand-in session says `shown N` as the compositor itself does on a screen
(T1934). `ask` is one request by whoever runs it.

`reader` and `reader-back` are the screen reader's word (T2712): said on each
socket by who may, refused to who may not, and found again after the power was
cut. `ask-reader` is one such try by whoever runs it.

`people`, `wrong`, `first`, `left` and `second` are what the guest sees of
sign-ins with the machine's keyboard (integrity_play.py presses it), all of it
the image's own: the sign-in screen, the service and a session's compositor as
the product starts it (T2326).
"""

import base64
import glob
import json
import os
import signal
import socket
import subprocess
import sys
import time

RUN = "/run/g20"
USER = "g20"
OTHER = "g20b"
PASSWORD = "g20-trial-12345"
# Who signs in with the keyboard, in the order of the list.
FIRST, SECOND = "g20m", "g20t"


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
    s = dict(x.split("=", 1) for x in out(f"loginctl show-session {sid} -p Class -p Name -p Service -p Type -p VTNr").split())
    check("its session", s == {"Class": "greeter", "Name": "rouge-greeter", "Service": "rouge-greeter",
                               "Type": "wayland", "VTNr": "1"}, s)
    pid = out("systemctl show -P MainPID rouge-greeter")
    st = dict(x.split(":", 1) for x in out(f"grep -E '^(Uid|CapEff|CapBnd):' /proc/{pid}/status").splitlines())
    check("its process has no root and no capability",
          "0" not in st.get("Uid", "0").split() and {st.get("CapEff", "").strip(), st.get("CapBnd", "").strip()} == {"0" * 16}, st)
    uid = out("id -u rouge-greeter")
    sound = out(f"pgrep -u {uid} -a 'pipewire|wireplumber|mpris-proxy'")
    check("its user's manager runs, with no sound", active(f"user@{uid}.service") and not sound, sound)
    unit = f"systemd-pcrlogin@{uid}.service"
    measured = out(f"systemctl show -p ActiveState -p ExecMainStartTimestampMonotonic {unit}").split()
    check("its user's record is not measured",
          sorted(measured) == ["ActiveState=inactive", "ExecMainStartTimestampMonotonic=0"],
          (measured, out(f"journalctl -b -u {unit} -o cat --no-pager")))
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
        def another():
            new = out("systemctl show -P MainPID rouge-greeter")
            return active("rouge-greeter") and new.isdigit() and new not in (pid, "0")

        back = wait(another, 20)
        times.append(round(time.monotonic() - t, 1) if back else None)
    check("greeter back after each of six kills, within 12 s", all(t is not None and t <= 12 for t in times), times)
    check("greeter in front after them", wait(greeter_front, 5), state())


def signin():
    return sh(f"rouge-accounts signin {USER}", env={"PASSWORD": PASSWORD})[0] == 0


def leaving():
    """A session ends, crashes past its limit, and is signed out."""
    made = sh(f"rouge-accounts create {USER} --size 2G", env={"NEWPASSWORD": PASSWORD})[1]
    os.makedirs(RUN, exist_ok=True)
    with open(f"{RUN}/key", "w") as f:
        f.write(json.loads(made.splitlines()[-1])["recovery_key"])
    ok = signin() and sh(f"rouge-session start {USER}")[0] == 0
    check("a session starts over the greeter", ok and wait(lambda: front() == "tty8", 10), state())
    sh(f"systemctl start rouge-screen@{USER}.service")
    check("a late call for that person's last session does not come over this one", front() == "tty8", state())
    sh(f"systemctl stop {session()}")
    check("its end brings the greeter back", wait(greeter_front, 20), state())

    sh(f"rouge-session start {USER}")
    for _ in range(12):
        if out(f"systemctl is-failed {session()}") == "failed":
            break
        pid = out(f"systemctl show -P MainPID {session()}")
        sh(f"systemctl kill -s KILL {session()}")
        wait(lambda: out(f"systemctl is-failed {session()}") == "failed"
             or (active(session()) and out(f"systemctl show -P MainPID {session()}") not in (pid, "0")), 30)
    failed = out(f"systemctl is-failed {session()}") == "failed"
    check("a session killed past its limit leaves the greeter in front", failed and wait(greeter_front, 30), state())
    sh(f"systemctl reset-failed {session()}")

    sh(f"rouge-accounts create {OTHER} --size 1G", env={"NEWPASSWORD": PASSWORD})
    ok = sh(f"rouge-accounts signin {OTHER}", env={"PASSWORD": PASSWORD})[0] == 0 and sh(f"rouge-session start {OTHER}")[0] == 0
    wait(lambda: front() == "tty8", 10)
    sh(f"systemctl restart rouge-screen.service; systemctl start rouge-screen@{USER}.service")
    check("the screen does not come over another person's session", ok and front() == "tty8", state())
    sh(f"rouge-accounts signout {OTHER}")
    check("and comes when that session has left", wait(greeter_front, 20), state())

    def signout():
        signin()
        sh(f"rouge-session start {USER}")
        wait(lambda: front() == "tty8", 10)
        t = time.monotonic()
        rc = sh(f"rouge-accounts signout {USER}")[0]
        return rc, round(time.monotonic() - t, 2)

    rc, took = signout()
    check("a sign-out leaves the greeter in front", rc == 0 and wait(greeter_front, 10), f"rc={rc} {took} s {state()}")
    # What the wait adds is told against a screen's unit that returns at once,
    # in both runs with nothing done at the session's end (the marks wait).
    sh("systemctl stop rouge-screen-ended.path")
    drop_in("rouge-screen@.service", "g20", "[Service]\nExecStart=\nExecStart=/usr/bin/true\n")
    _, usual = signout()
    drop_in("rouge-screen@.service", "g20", "[Service]\nExecStart=\nExecStart=/usr/bin/sleep 60\n")
    rc, broken = signout()
    check("a sign-out with the screen's unit hanging takes 2 s more at most, and succeeds",
          rc == 0 and not open_folder() and 1.5 <= broken - usual <= 3.5, f"rc={rc} {broken} s, usual {usual} s")
    sh(f"systemctl stop rouge-screen@{USER}.service")
    undo("rouge-screen@.service", "g20")
    sh("systemctl start rouge-screen-ended.path")
    sh("systemctl start rouge-screen.service")
    sh("chvt 1")


def failing():
    """The rules when something they stand on fails."""
    # The login service names a session in front and cannot say all of it: on
    # an empty terminal, so that only its answers hold the screen back.
    screen = "/usr/libexec/rouge/session/rouge-screen"
    os.makedirs(f"{RUN}/bin", exist_ok=True)
    # The part before ends with marks of ended sessions, which its start of
    # rouge-screen-ended.path takes up by itself: that run brings the sign-in
    # screen forward, also over a terminal chosen here. Waited out first.
    def marks():
        return glob.glob("/run/rouge-screen.ended/*")

    def ends():
        return out("systemctl is-active rouge-screen-ended.service")

    check("what the ends of sessions started is over before the next part",
          wait(lambda: not marks() and ends() == "inactive", 60), f"marks={marks()} service={ends()} {state()}")
    # A question that fails, and one answered with nothing and no error.
    for what, cls, who in (("class", "exit 1", "exit 1"), ("name", "echo user-early", "exit 0")):
        with open(f"{RUN}/bin/loginctl", "w") as f:
            f.write('#!/bin/sh\ncase "$*" in\n'
                    'show-seat*) echo c999 ;;\n'
                    f'*"-p Class"*) {cls} ;;\n'
                    f'*"-p Name"*) {who} ;;\n'
                    '*) exec /usr/bin/loginctl "$@" ;;\nesac\n')
        os.chmod(f"{RUN}/bin/loginctl", 0o755)
        sh("chvt 5")
        rc = sh(f"PATH={RUN}/bin:$PATH sh {screen}")[0]
        # With a failure, so that its unit asks again.
        check(f"a session in front whose {what} cannot be asked is not come over",
              rc == 1 and front() == "tty5", f"rc={rc} {state()}")
    sh("systemctl start rouge-screen.service; chvt 1")

    # Killed once: run again.
    if os.path.exists(f"{RUN}/killed"):
        os.unlink(f"{RUN}/killed")
    with open(f"{RUN}/once", "w") as f:
        f.write(f"#!/bin/sh\n[ -e {RUN}/killed ] || {{ : >{RUN}/killed; kill -KILL $$; }}\nexec {screen}\n")
    drop_in("rouge-screen.service", "g20", f"[Service]\nExecStart=\nExecStart=/bin/sh {RUN}/once\n")
    sh("chvt 5; systemctl restart rouge-screen.service")
    ran = wait(lambda: front() == "tty1" and active("rouge-screen.service"), 15)
    check("the rules' script, killed, is run again", ran and os.path.exists(f"{RUN}/killed"), state())
    undo("rouge-screen.service", "g20")

    # A sign-in screen that cannot start.
    def text_login():
        return active("getty@tty1.service") and front() == "tty1"

    def broken(on):
        if on:
            drop_in("rouge-greeter.service", "g20", "[Service]\nExecStart=\nExecStart=/usr/bin/false\n")
        else:
            undo("rouge-greeter.service", "g20")
            sh("systemctl reset-failed rouge-greeter")

    broken(True)
    sh("systemctl stop rouge-greeter; systemctl restart rouge-screen.service")
    check("a sign-in screen that cannot start ends in the text login", wait(text_login, 40), state())

    # The late call, killed while it waits for that screen: run again, it must
    # still come to the text login.
    sh("systemctl stop getty@tty1; rm -f /run/rouge-text-login; systemctl start --no-block rouge-screen-late.service")
    waiting = wait(lambda: out("systemctl is-active rouge-greeter") == "activating"
                   and out("systemctl is-active rouge-screen-late") == "activating", 10)
    sh("systemctl kill -s KILL rouge-screen-late.service")
    check("the late call, killed while the sign-in screen starts, ends in the text login all the same",
          waiting and wait(text_login, 40), f"waiting={waiting} {state()}")

    # On an empty terminal and with a screen that could start, only the text
    # login that was fallen back to holds the late call back.
    broken(False)

    # A screen that gets ready and then ends, each time.
    drop_in("rouge-greeter.service", "g20", "[Service]\nNotifyAccess=all\nRestartSteps=0\n"
            "ExecStart=\nExecStart=/bin/sh -c \"systemd-notify --ready; sleep 2; exit 1\"\n")
    sh("systemctl stop getty@tty1; rm -f /run/rouge-text-login; systemctl restart rouge-screen.service")
    check("a sign-in screen that gets ready and ends again and again ends in the text login", wait(text_login, 40),
          f"{out('systemctl show -P Result rouge-greeter')} {state()}")
    undo("rouge-greeter.service", "g20")
    sh("systemctl reset-failed rouge-greeter")

    def getty():
        return out("systemctl show -P InvocationID getty@tty1.service")

    sh("chvt 5")
    before = getty()
    sh("systemctl start rouge-screen-late.service")
    check("the late call leaves that text login alone",
          before and getty() == before and os.path.exists("/run/rouge-text-login")
          and not active("rouge-greeter.service"), f"{before} {getty()} {state()}")
    # The text login of this image logs root in, over which nothing comes.
    sh("systemctl stop getty@tty1; systemctl restart rouge-screen.service")
    check("and the sign-in screen comes again once it can", wait(greeter_front, 30), state())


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
    # The stand-in writes "end" when the helper has closed the connection,
    # which it outlives the stop of its unit to do.
    wait(lambda: "end" in lines(), 60)
    got = [json.loads(x) for x in lines() if x.startswith("{")]
    return got[-1] if got else None


def noted():
    """What the session's stand-in was given as its permission, at each start."""
    try:
        with open(f"{RUN}/permit") as f:
            return f.read().split()
    except OSError:
        return []


def clean():
    return (greeter_front() and not open_folder() and out(f"systemctl is-active {session()}") in ("inactive", "failed")
            and not os.path.exists(f"/run/rouge-session/{USER}.permit")
            and not glob.glob("/run/rouge/accounts/try-*"))


def helper():
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o777)
    me = os.path.abspath(__file__)
    for unit, role in (("rouge-greeter.service", "greeter"), ("rouge-session@.service", "session")):
        drop_in(unit, "g20", f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {me} {role}\n")
    sh("systemctl restart rouge-greeter")
    wait(greeter_front, 20)

    uid, other = out("id -u rouge-greeter"), out(f"id -u {OTHER}")
    ask = f"python3 {me} ask"
    for who, cmd in (("root", ask),
                     ("another program of the greeter's user",
                      f"setpriv --reuid={uid} --regid={uid} --clear-groups {ask}")):
        got = sh(f"{cmd} 2>&1")[1]
        check(f"{who} is not answered", got == "closed", got)
    got = sh(f"setpriv --reuid={other} --regid={other} --clear-groups {ask} 2>&1")[1]
    check("a person cannot connect", got == "PermissionError", got)
    command({"op": "child"})
    wait(lambda: "end" in lines(), 20)
    check("a program in the greeter's own session that does not lead it is not answered", "closed" in lines(), lines())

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
    wait(lambda: (listed() or {}).get("unsaved") and listed()["state"] == "inactive", 10)
    check("a list opened before a sign-out that could not save ends with the account marked",
          (listed() or {}).get("state") == "inactive" and listed()["unsaved"], listed())
    sh("systemctl restart rouge-greeter")
    wait(greeter_front, 20)

    a = try_password("not-the-password")
    check("a wrong password", a and a.get("answer") == "wrong" and clean(), f"{a} {state()}")
    def logged():
        """The sign-ins and sign-outs of USER that the operations log says ended well."""
        with open("/run/rouge/accounts/ops.log") as f:
            ends = [json.loads(x) for x in f if '"end"' in x]
        return [e["op"] for e in ends if e.get("event") == "end" and e.get("user") == USER and e.get("ok")]

    before = len(logged())
    command({"op": "signin", "user": USER, "password": PASSWORD, "leave": True})
    did = wait(lambda: logged()[before:] == ["signin", "signout"], 30)
    check("a try taken back while the folder opens opens it and closes it again, and leaves nothing",
          did and wait(clean, 20), f"{logged()[before:]} {state()}")
    for mark, at, text in (("no-frame", "frame", "a session that shows no frame"),
                           ("no-ready", "ready", "a session that never gets ready")):
        open(f"{RUN}/{mark}", "w").close()
        t = time.monotonic()
        a = try_password(PASSWORD)
        took = round(time.monotonic() - t, 1)
        os.unlink(f"{RUN}/{mark}")
        check(f"{text}: failed at {at}, nothing left", a == {"answer": "failed", "at": at} and wait(clean, 15),
              f"{a} in {took} s {state()}")
        wait(greeter_front, 20)

    # The service ends with a session started and not yet shown.
    open(f"{RUN}/no-ready", "w").close()
    command({"op": "signin", "user": USER, "password": PASSWORD})
    started = wait(lambda: out(f"systemctl is-active {session()}") == "activating", 30)
    sh("systemctl kill -s KILL rouge-accounts")
    undone = wait(lambda: active("rouge-accounts") and clean(), 40)
    check("the service ended between a session's start and its frame: the try is undone at its next start",
          started and undone, state())
    os.unlink(f"{RUN}/no-ready")
    sh("systemctl restart rouge-greeter")
    wait(greeter_front, 20)

    # The space file (T803): with the service's loop held back, only the
    # request itself writes it.
    drop_in("rouge-accounts.service", "g20", "[Service]\nEnvironment=ROUGE_ACCOUNTS_TICK_MS=600000\n")
    sh("systemctl restart rouge-accounts")
    # It answers a request once both its sockets are made.
    wait(lambda: sh("rouge-accounts list")[0] == 0, 30)
    sh("systemctl restart rouge-greeter")
    wait(greeter_front, 20)
    space = f"/run/rouge/space/{out(f'id -u {USER}')}.json"
    absent = not os.path.exists(space)

    before = len(noted())
    cursor = out("journalctl -b -n 0 --show-cursor | sed -n 's/^-- cursor: //p'")
    t = time.monotonic()
    a = try_password(PASSWORD)
    took = time.monotonic() - t
    told = out(f"cat {space}")
    check("a sign-in from the sign-in screen writes that person's space file before it is answered",
          absent and '"view":"own"' in told, f"absent before: {absent}, after: {told}")
    check("the right password: the session in front, the greeter gone",
          a == {"answer": "done"} and wait(lambda: front() == "tty8" and not active("rouge-greeter"), 10),
          f"{a} in {took:.2f} s {state()}")

    def rules_after():
        # The unit's own lines: the greeter stopped, then the rules started.
        said = out(f"journalctl -b --after-cursor='{cursor}' -o cat --no-pager -u rouge-greeter -u rouge-screen@{USER}").splitlines()
        stops = [i for i, x in enumerate(said) if x.startswith("Stopped ")]
        return bool(stops) and any(x.startswith("Starting ") for x in said[stops[0]:])

    check("and the rules are run again once the greeter has stopped", wait(rules_after, 10))
    # A time of the clock since the start, in microseconds, still to come when
    # it was read.
    got = noted()[before:]
    check("the session was given the permission to open", len(got) == 1 and got[0].split(":")[0].isdigit()
          and int(got[0].split(":")[0]) > int(got[0].split(":")[1]), got)
    sh(f"rouge-session stop {USER}; rouge-session start {USER}")
    check("and a start that is no sign-in is given none", noted()[-1].startswith("none:"), noted()[-1:])
    logs = f"{{ journalctl -b -o cat --no-pager; cat /run/rouge/accounts/ops.log; }} | grep -c -F -e {PASSWORD} -e not-the-password"
    check("neither password, right or wrong, is in a journal or a log of the service",
          os.path.getsize("/run/rouge/accounts/ops.log") > 0 and out(logs) == "0"
          and sh("journalctl -b -q -u rouge-accounts -n 1 | grep -q .")[0] == 0, out(logs))
    # The greeter was stopped by the sign-in.
    if os.path.exists(f"{RUN}/ended"):
        os.unlink(f"{RUN}/ended")
    sh(f"rouge-accounts signout {USER}")
    check("its sign-out brings the greeter back", wait(greeter_front, 20), state())
    check("and takes the space file away", not os.path.exists(space), out("ls /run/rouge/space"))
    undo("rouge-accounts.service", "g20")
    sh("systemctl restart rouge-accounts")
    try:
        with open(f"{RUN}/ended") as f:
            ended = f.read().split()
    except OSError:
        ended = []
    check("and the greeter was in front before the session was told to end", ended[:1] == ["tty1"], ended)
    # The waits after wrong passwords (T1307), the same count as the lock
    # screen's (WT1 to WT3 in accounts.py). The service was restarted just
    # above: it answers a request once its sockets are made.
    wait(lambda: sh("rouge-accounts list")[0] == 0, 30)
    wait(greeter_front, 20)
    def signins_made():
        with open("/run/rouge/accounts/ops.log") as f:
            return sum('"signin"' in x and '"start"' in x and f'"{USER}"' in x for x in f)

    got = [try_password("not-the-password") for _ in range(3)]
    made = signins_made()
    got.append(try_password(PASSWORD))
    check("too early: no sign-in was begun", made > 0 and signins_made() == made, [made, signins_made()])
    check("three wrong passwords are free, and the fourth try is too early",
          [(a or {}).get("answer") for a in got] == ["wrong"] * 3 + ["early"] and 58 <= got[2].get("seconds", -1) <= 60
          and 1 <= got[3].get("seconds", -1) <= 60 and clean(), got)
    wait(greeter_front, 20)
    with open(f"{RUN}/key") as f:
        key = f.read()
    a = try_password(key.replace("-", "").upper())
    check("the recovery key signs in during the wait", a == {"answer": "done"}, a)
    sh(f"rouge-accounts signout {USER}")
    check("and its sign-out brings the greeter back", wait(greeter_front, 20), state())

    # A person removes their own account from their session (T1813). What USER's
    # session noted is USER's, and OTHER's could not write there.
    sh(f"rm -f {RUN}/permit {RUN}/ended")
    signed = sh(f"rouge-accounts signin {OTHER}", env={"PASSWORD": PASSWORD})[0] == 0 and sh(f"rouge-session start {OTHER}")[0] == 0
    sh(f"systemctl start user@{other}.service")
    here = wait(lambda: front() == "tty8", 10)
    said = out(f"systemd-run -M {OTHER}@ --user --wait -q -P /usr/bin/python3 -I {me} remove 2>&1")
    check("a person who removes their account is told as it begins", signed and here and '{"parameters":{}}' in said, f"{signed} {here} {said}")
    gone = wait(lambda: greeter_front() and sh(f"getent passwd {OTHER}")[0] != 0, 20)
    left = out("ls /home /run/rouge-session /var/lib/rouge/homes; rouge-accounts list")
    ended = out(f"cat {RUN}/ended").split()
    check("the greeter is in front before their session is told to end, and nothing of the account is left",
          gone and ended[:1] == ["tty1"] and OTHER not in left, f"{ended} {left} {state()}")
    for unit in ("rouge-greeter.service", "rouge-session@.service"):
        undo(unit, "g20")
    # The stand-in still runs, and draws nothing: the image's own again, for the
    # picture that is taken next.
    sh("systemctl restart rouge-greeter")
    check("the image's own greeter is in front again", wait(greeter_front, 20), state())
    print("journal:")
    print(out("journalctl -b -u rouge-accounts -o cat --no-pager | grep -i 'greet' | tail -20"))


# --- the screen reader's word ------------------------------------------------

KEPT = "/run/rouge-computer/screen-reader"


def kept():
    try:
        with open(KEPT) as f:
            return f.read()
    except FileNotFoundError:
        return None


def greeter_says(on):
    command({"op": "reader", "on": on})
    wait(lambda: "end" in lines(), 20)
    return lines()[:-1]


def session_says(on):
    for name in ("reader-said", "reader-say"):
        try:
            os.unlink(f"{RUN}/{name}")
        except FileNotFoundError:
            pass
    with open(f"{RUN}/reader-say.new", "w") as f:
        f.write("true" if on else "false")
    os.replace(f"{RUN}/reader-say.new", f"{RUN}/reader-say")
    wait(lambda: os.path.exists(f"{RUN}/reader-said"), 20)
    try:
        with open(f"{RUN}/reader-said") as f:
            return f.read()
    except FileNotFoundError:
        return None


def reader():
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o777)
    me = os.path.abspath(__file__)
    for unit, role in (("rouge-greeter.service", "greeter"), ("rouge-session@.service", "session")):
        drop_in(unit, "g20-reader", f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {me} {role}\n")
    sh("systemctl restart rouge-greeter")
    wait(greeter_front, 20)
    done = '{"answer":"done"}'
    # A person's compositor says it on a socket of its own, with a number.
    taken = '{"answer":"done","number":7}'

    check("on a computer on which it was never on, there is no word", kept() is None, kept())
    got = greeter_says(True)
    check("the sign-in screen says that the reader is on", got == [done] and wait(lambda: kept() == "on\n", 10), f"{got} {kept()!r}")
    got = greeter_says(False)
    check("and that it is off", got == [done] and wait(lambda: kept() is None, 10), f"{got} {kept()!r}")

    a = try_password(PASSWORD)
    here = a == {"answer": "done"} and wait(lambda: front() == "tty8" and not active("rouge-greeter"), 10)
    said_ = session_says(True)
    check("the person in front says that it is on", here and said_ == f"{taken} first" and wait(lambda: kept() == "on\n", 10),
          f"{a} {said_} {kept()!r} {state()}")
    sh("chvt 9")
    wait(lambda: front() == "tty9", 10)
    said_ = session_says(False)
    check("a word from a session that has just left the front counts, and its new connection takes the old one's place",
          said_ == f"{taken} old closed" and wait(lambda: kept() is None, 10), f"{said_} {kept()!r}")
    sh("chvt 8")
    wait(lambda: front() == "tty8", 10)
    said_ = session_says(True)
    check("and the next one too", said_ == f"{taken} old closed" and wait(lambda: kept() == "on\n", 10), f"{said_} {kept()!r}")

    uid, gid = out(f"id -u {USER}"), out(f"id -g {USER}")
    lock = out("getent group rouge-lock | cut -d: -f3")
    ask = f"python3 {me} ask-reader"
    person = f"setpriv --reuid={uid} --regid={gid}"
    for who, cmd, socket_, want in (
            ("root", ask, "accounts-reader", "closed"),
            ("a program of the person's that is not their compositor", f"{person} --clear-groups {ask}", "accounts-reader", "PermissionError"),
            ("one that holds the compositor's group", f"{person} --groups={lock} {ask}", "accounts-reader", "closed"),
            ("a person's program as the sign-in screen", f"{person} --clear-groups {ask}", "greet", "PermissionError"),
            ("a person's program as the setup", f"{person} --clear-groups {ask}", "first-account", "PermissionError")):
        got = sh(f"{cmd} {socket_} 2>&1")[1]
        check(f"{who} is not heard", got == want and kept() == "on\n", f"{got} {kept()!r}")

    sh(f"rouge-accounts signout {USER}")
    wait(greeter_front, 20)
    for unit in ("rouge-greeter.service", "rouge-session@.service"):
        undo(unit, "g20-reader")
    sh("systemctl restart rouge-greeter")
    check("the word outlives the session that said it", wait(greeter_front, 20) and kept() == "on\n", f"{kept()!r} {state()}")


def reader_back():
    """After the power was cut and the computer started again."""
    got = wait(greeter_front, 60)
    # When the program that writes the word first ended well, and when the screen was first started.
    def first_of(unit, *match):
        said_ = out(f"journalctl -b -o json --no-pager UNIT={unit} {' '.join(match)}").splitlines()
        return int(json.loads(said_[0])["__MONOTONIC_TIMESTAMP"]) if said_ else None

    written = first_of("rouge-computer.service", "JOB_TYPE=start", "JOB_RESULT=done")
    started = first_of("rouge-greeter.service", "MESSAGE_ID=7d4958e842da4a758f6c1cdc7b36dcc5")
    check("after a power cut the sign-in screen finds the word, written before it started",
          got and kept() == "on\n" and written is not None and started is not None and written < started,
          f"{kept()!r} written={written} screen={started}")


def ask_reader():
    """"off" said on the socket named: closed, its first line, or cannot connect."""
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(5)
    try:
        s.connect(f"/run/rouge/{sys.argv[2]}")
    except PermissionError:
        print("PermissionError")
        return
    try:
        s.sendall(b'{"op":"reader","on":false,"number":1}\n')
        print(s.recv(100).decode().strip() or "closed")
    except (ConnectionResetError, BrokenPipeError):
        print("closed")


# --- sign-ins with the keyboard ---------------------------------------------

def said():
    """What the sign-in screen's compositor of now, or the last one, has written."""
    # Its processes are in the login session's scope: read by the name the unit
    # gives its log, never by the unit. A stopped unit is forgotten at once, and
    # ExecMainPID with it: then it is the compositor that wrote last (the program
    # that draws the look can write there too).
    pid = out("systemctl show -P MainPID rouge-greeter")
    if pid == "0":
        last = out("journalctl -b -o json --output-fields=_PID --no-pager -n 1 -t rouge-greeter _COMM=rouge-composito")
        pid = json.loads(last)["_PID"] if last else pid
    return out(f"journalctl -b -o cat --no-pager -t rouge-greeter _PID={pid}")


def told_people():
    return wait(lambda: greeter_front() and "the accounts: 3" in said(), 30)


def people():
    """Two more accounts, the first of them the last who signed in, and a session as the product has it."""
    ok = all(sh(f"rouge-accounts create {u} --size 1G", env={"NEWPASSWORD": PASSWORD})[0] == 0 for u in (FIRST, SECOND))
    ok = ok and sh(f"rouge-accounts signin {FIRST} && rouge-accounts signout {FIRST}", env={"PASSWORD": PASSWORD})[0] == 0
    with open("/usr/lib/systemd/system/rouge-session@.service") as f:
        real = [x.strip() for x in f if x.startswith("ExecStart=")]
    drop_in("rouge-session@.service", "g20-keys", f"[Service]\nExecStart=\n{real[0]}\n")
    sh("systemctl restart rouge-greeter")
    check("the sign-in screen's own compositor has the three people", ok and len(real) == 1 and told_people(), said()[-300:])


def wrong():
    got = wait(lambda: "the sign-in: Wrong" in said(), 30)
    check("keyboard: a wrong password is told as wrong, and the sign-in screen stays",
          got and greeter_front() and sh(f"mountpoint -q /home/{FIRST}")[0] != 0, said()[-300:])


def came(user):
    """`user` signed in with the keyboard."""
    unit = f"rouge-session@{user}.service"
    here = wait(lambda: front() == "tty8" and active(unit) and not active("rouge-greeter"), 40)
    lines = said()
    steps = [x for x in ("Checking", "Starting", "Showing", "Done") if f"the sign-in: {x}" in lines]
    check(f"keyboard: {user} signs in, their session is in front and the sign-in screen gone",
          here and steps[-1:] == ["Done"], f"front={front()} {out(f'systemctl is-active {unit}')} {steps} {lines[-300:]}")
    command_line = out(f"tr '\\0' ' ' </proc/$(systemctl show -P MainPID {unit})/cmdline")
    hint = f"loginctl show-session $(loginctl show-user {user} -P Display) -P LockedHint"
    locks = f"journalctl -b -t rouge-compositor _UID=$(id -u {user}) -o cat --no-pager | grep -F 'the lock: '"
    opened = wait(lambda: "the lock: locked to " in out(locks), 10)
    check(f"keyboard: {user}'s session starts locked, as the product's, and opens by the permission of the sign-in",
          "--start" not in command_line and opened and wait(lambda: out(hint) == "no", 10),
          f"{command_line} hint={out(hint)} {out(locks + ' | tail -3')}")


def first():
    came(FIRST)


def left():
    rc = sh(f"rouge-accounts signout {FIRST}")[0]
    check("keyboard: their sign-out brings the sign-in screen back, with the three people", rc == 0 and told_people(), state())


def second():
    came(SECOND)
    count = out(f"{{ journalctl -b -o cat --no-pager; cat /run/rouge/accounts/ops.log; }} | grep -c -F -e {PASSWORD} -e wrong-one-12")
    check("keyboard: neither password, right or wrong, is in a journal or a log of the service", count == "0", count)
    rc = sh(f"rouge-accounts signout {SECOND}")[0]
    undo("rouge-session@.service", "g20-keys")
    check("keyboard: and the sign-in screen is there at the end", rc == 0 and told_people(), state())


def ask():
    """One `list` asked of the helper: closed, answered, or cannot connect."""
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(5)
    try:
        s.connect("/run/rouge/greet")
    except PermissionError:
        print("PermissionError")
        return
    try:
        s.sendall(b'{"op":"list"}\n')
        print("answered" if s.recv(100) else "closed")
    except (ConnectionResetError, BrokenPipeError):
        print("closed")


def remove():
    """A person's own program: their account removed, and the reply."""
    with open(f"/run/rouge/accounts-list/{os.getuid()}.json") as f:
        revision = json.load(f)["accounts"][0]["revision"]
    call = {"revision": revision, "password": base64.b64encode(PASSWORD.encode()).decode()}
    s = socket.socket(socket.AF_UNIX)
    s.connect("/run/rouge/accounts-ask")
    s.sendall(json.dumps({"method": "com.rougeos.Accounts.RemoveOwn", "parameters": call}).encode() + b"\0")
    print(s.recv(1000).rstrip(b"\0").decode(), flush=True)


# --- the stand-ins ----------------------------------------------------------

def notify(text):
    a = os.environ["NOTIFY_SOCKET"]
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as s:
        s.sendto(text.encode(), "\0" + a[1:] if a[0] == "@" else a)


def told_ready(s):
    """The first line of an admitted connection, read before anything is asked:
    nothing else can come before that. It says more where changes between two
    people are switched on, as in the last part of G27."""
    got = b""
    while not got.endswith(b"\n"):
        b = s.recv(100)
        if not b:
            break
        got += b
    return got in (b'{"answer":"ready"}\n', b'{"answer":"ready","people":2,"others":true}\n')


def stand_greeter():
    """The sign-in screen's compositor: ready, then each command of RUN/cmd,
    its answers as lines of RUN/out."""
    def say(x):
        with open(f"{RUN}/out", "a") as f:
            f.write(x + "\n")

    notify("READY=1")
    lists, rest = None, b""
    while True:
        time.sleep(0.05)
        if lists:
            try:
                rest += lists.recv(65536)
                *whole, rest = rest.split(b"\n")
                for line in whole:
                    say("list " + line.decode())
            except BlockingIOError:
                pass
        try:
            with open(f"{RUN}/cmd") as f:
                c = json.load(f)
            os.unlink(f"{RUN}/cmd")
        except (OSError, ValueError):
            continue
        if c["op"] == "child":
            # In this session's scope, and not its leader.
            say(subprocess.run([sys.executable, __file__, "ask"], capture_output=True, text=True).stdout.strip())
            say("end")
            continue
        s = socket.socket(socket.AF_UNIX)
        s.connect("/run/rouge/greet")
        if not told_ready(s):
            say("not told ready")
            say("end")
            continue
        if c["op"] == "reader":
            s.sendall(json.dumps(c, separators=(",", ":")).encode() + b"\n")
            say(s.makefile().readline().strip())
            say("end")
            continue
        if c["op"] == "list":
            s.sendall(b'{"op":"list"}\n')
            s.setblocking(False)
            lists = s
            continue
        pw = c["password"].encode()
        s.sendall(json.dumps({"op": "signin", "user": c["user"], "length": len(pw)}).encode() + b"\n" + pw)
        if c.get("leave"):
            # Gone once the folder is being opened: the derivation takes
            # longer than this by far, and a check not yet begun is given up.
            say(s.makefile().readline().strip())
            time.sleep(0.3)
            s.close()
            continue
        # The helper stops this unit after `done`: read to the end first.
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        for line in s.makefile():
            say(line.strip())
            if '"done"' in line:
                break
        say("end")
        signal.signal(signal.SIGTERM, signal.SIG_DFL)
        if '"done"' in "".join(lines()):
            return


# The connection of the word before, kept open.
held = []


def stand_reader():
    """What RUN/reader-say names, said on a connection of its own, and what became of the one before."""
    with open(f"{RUN}/reader-say") as f:
        on = f.read()
    os.unlink(f"{RUN}/reader-say")
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect("/run/rouge/accounts-reader")
    lines_ = s.makefile()
    said_ = lines_.readline().strip()
    before = "first"
    if held:
        held[0].settimeout(5)
        try:
            before = "old closed" if held[0].recv(100) == b"" else "old open"
        except OSError as e:
            before = f"old: {e}"
        held.pop().close()
    if said_ == '{"say":"ready"}':
        s.sendall(f'{{"op":"reader","on":{on},"number":7}}\n'.encode())
        said_ = lines_.readline().strip()
    held.append(s)
    with open(f"{RUN}/reader-said.new", "w") as f:
        f.write(f"{said_} {before}")
    os.replace(f"{RUN}/reader-said.new", f"{RUN}/reader-said")


def stand_session():
    """A person's compositor: its permission noted, ready, and `shown N` each
    time its session comes to the front."""
    try:
        with open(f"{os.environ['CREDENTIALS_DIRECTORY']}/permit") as f:
            permit = f.read()
    except (KeyError, OSError):
        permit = "unread"
    with open(f"{RUN}/permit", "a") as f:
        f.write(f"{permit}:{time.clock_gettime_ns(time.CLOCK_BOOTTIME) // 1000}\n")
    def end(*_):
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        # Read here: a program started now would be ended with us.
        with open("/sys/class/tty/tty0/active") as f, open(f"{RUN}/ended", "a") as to:
            to.write(f.read())
        os._exit(0)

    signal.signal(signal.SIGTERM, end)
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
        if os.path.exists(f"{RUN}/reader-say"):
            stand_reader()
        time.sleep(0.05)


if __name__ == "__main__":
    {"start": start, "kills": kills, "leaving": leaving, "failing": failing, "helper": helper,
     "people": people, "wrong": wrong, "first": first, "left": left, "second": second,
     "greeter": stand_greeter, "session": stand_session, "ask": ask, "remove": remove,
     "reader": reader, "reader-back": reader_back, "ask-reader": ask_reader}[sys.argv[1]]()
