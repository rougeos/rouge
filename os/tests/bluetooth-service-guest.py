#!/usr/bin/env python3
"""The guest's part of the integrity tests of rouge-bluetooth (task T2252), run
as root after btvirt:

    python3 -I bluetooth-service-guest.py run
    python3 -I bluetooth-service-guest.py sleep   (after run; the test wakes it)
    python3 -I bluetooth-service-guest.py part bs2|bs6|bs12   (one row alone)
    python3 -I bluetooth-service-guest.py session NAME    (in a person's session)
    python3 -I bluetooth-service-guest.py boxed           (inside a sandbox)

The computer is the first virtual controller, the device to pair with the
second, over Low Energy, with a bluetoothctl of the test's as its agent. The
last line printed by `run` is {"BS1": {check: bool}, ...}, for BS1 to BS4 and BS6
to BS13."""
import importlib.util
import json
import os
import socket
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ME = os.path.abspath(__file__)
RUN = "/run/bs"
SOCKET = "/run/rouge-bluetooth/socket"
FILE = "/run/rouge/bluetooth/state.json"
UNIT = "rouge-bluetooth.service"
PEOPLE = {"ann": 7, "bob": 8}
WORD = "bs-password"
NAME = "device-1"

spec = importlib.util.spec_from_file_location("pair", os.path.join(HERE, "bluetooth-pair-guest.py"))
pair = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pair)


def sh(*argv, timeout=60, env=None):
    r = subprocess.run(list(argv), capture_output=True, text=True, timeout=timeout, env=env)
    return r.returncode, (r.stdout + r.stderr).strip()


class Connection:
    def __init__(self):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(45)
        self.s.connect(SOCKET)
        self.rest = b""

    def send(self, method, parameters=None, more=False):
        call = {"method": f"com.rougeos.Bluetooth.{method}", "parameters": parameters or {}}
        if more:
            call["more"] = True
        self.s.sendall(json.dumps(call).encode() + b"\0")

    def next(self, seconds=45):
        self.s.settimeout(seconds)
        while b"\0" not in self.rest:
            got = self.s.recv(65536)
            if not got:
                return {"closed": True}
            self.rest += got
        one, self.rest = self.rest.split(b"\0", 1)
        return json.loads(one)


def call(method, parameters=None):
    c = Connection()
    c.send(method, parameters)
    return c.next()


def first(method="Watch"):
    c = Connection()
    c.send(method, more=True)
    return c.next()


def error(reply):
    return (reply.get("error", "").rsplit(".", 1)[-1], reply.get("parameters", {}).get("reason"))


def session(name):
    """In a person's session: one line of JSON asks, one answers. It holds one
    Add between asks."""
    server = socket.socket(socket.AF_UNIX)
    server.bind(f"{RUN}/{name}")
    os.chmod(f"{RUN}/{name}", 0o600)
    server.listen(8)
    held = None
    while True:
        s, _ = server.accept()
        what = json.loads(s.makefile().readline())
        try:
            if "call" in what:
                got = call(*what["call"])
            elif "watch" in what:
                got = first()
            elif "add" in what:
                held = Connection()
                held.send("Add", more=True)
                got = held.next()
            elif "next" in what:
                got = held.next(what["next"])
            elif "run" in what:
                got = {"said": sh(*what["run"])[1]}
            elif "close" in what:
                held.s.close()
                got = {}
        except (OSError, ValueError, AttributeError) as e:
            got = {"failed": f"{type(e).__name__}: {e}"}
        s.sendall(json.dumps(got).encode() + b"\n")
        s.close()


def ask(who, **what):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(60)
    s.connect(f"{RUN}/{who}")
    s.sendall(json.dumps(what).encode() + b"\n")
    return json.loads(s.makefile().readline())


def until(test, seconds=20):
    end = time.monotonic() + seconds
    while True:
        value = test()
        if value or time.monotonic() > end:
            return value
        time.sleep(0.2)


def sign_in(name):
    word = {"NEWPASSWORD": WORD}
    sh("rouge-accounts", "create", name, "--size", "1G", env={**os.environ, **word}, timeout=200)
    sh("rouge-accounts", "signin", name, env={**os.environ, "PASSWORD": WORD}, timeout=200)
    sh("systemd-run", "-q", "--collect", f"--unit=bs-{name}", "-p", f"User={name}", "-p", "PAMName=rouge-signin",
       "-E", "XDG_SESSION_CLASS=user", "-E", "XDG_SESSION_TYPE=tty", "-E", "XDG_SEAT=seat0", "-E", f"XDG_VTNR={PEOPLE[name]}",
       "/usr/bin/python3", "-I", ME, "session", name)
    until(lambda: os.path.exists(f"{RUN}/{name}"), 40)


def front(name):
    sh("chvt", str(PEOPLE[name]))

    def is_front():
        rc, out = sh("loginctl", "show-seat", "seat0", "-P", "ActiveSession")
        return out and sh("loginctl", "show-session", out, "-P", "Name")[1] == name

    return until(is_front, 10)


def state():
    try:
        with open(FILE) as f:
            return f.read()
    except OSError:
        return ""


def reply_of(who, test, seconds=30):
    """Reads the Add's replies until one passes TEST."""
    end = time.monotonic() + seconds
    got = {}
    while time.monotonic() < end:
        got = ask(who, next=max(1, end - time.monotonic()))
        # An error has parameters too, and is the last reply.
        if "error" in got or "parameters" not in got or test(got["parameters"]):
            break
    return got


def question(who):
    return reply_of(who, lambda p: p.get("pairing", {}).get("question")).get("parameters", {}).get("pairing", {}).get("question")


class Device:
    """The other side: its controller and its agent."""

    def __init__(self, capability="DisplayYesNo"):
        pair.settings(pair.Management(), 1, "le")
        pair.adapter(1, "Discoverable", "b", "true")
        pair.adapter(1, "Pairable", "b", "true")
        self.agent = pair.Agent(capability)
        self.agent.send("default-agent")

    def said(self, pattern, seconds=20):
        def look():
            pair.read([self.agent], 0.3)
            return pattern.search(self.agent.text)

        return until(look, seconds)

    def stop(self):
        self.agent.stop()
        # A virtual controller that is powered off and on while it advertises
        # refuses to be connectable again, and is never heard again.
        mgmt = pair.Management()
        mgmt(1, 0x0029, 0)
        mgmt(1, 0x0007, 0)


def pairing(who, device, answer):
    """One pairing of WHO's with the device, to its end. What happened."""
    out = {}
    out["first"] = ask(who, add=True)
    session_of = out["first"].get("parameters", {}).get("session")
    found = reply_of(who, lambda p: any(f.get("name", {}).get("text") == NAME for f in p["found"]))
    rows = [f for f in found.get("parameters", {}).get("found", []) if f.get("name", {}).get("text") == NAME]
    if not rows:
        out["listed"] = found.get("parameters", found)
        out["heard"] = [(p, {k: v.get("data") for k, v in i["org.bluez.Device1"].items() if k in ("Name", "Alias", "Icon", "RSSI", "Paired")})
                        for p, i in pair.objects().items() if "org.bluez.Device1" in i]
        return out
    out["found"] = rows[0]
    out["pair"] = ask(who, call=["Pair", {"session": session_of, "found": rows[0]["found"]}])
    asked = question(who)
    out["question"] = asked
    shown = device.said(pair.ASKS["compare"])
    out["device"] = shown.group(1) if shown else None
    if shown:
        os.write(device.agent.fd, b"yes\n")
    time.sleep(1)
    # The device has said yes; the computer's side waits for the person.
    address = pair.adapter(1, "Address")
    path = f"/org/bluez/hci0/dev_{address.replace(':', '_')}"
    out["waits"] = pair.busctl("get-property", "org.bluez", path, "org.bluez.Device1", "Paired").stdout.strip() == "b false"
    if asked:
        out["answer"] = ask(who, call=["Answer", {"session": session_of, "question": asked["question"], "is_yes": answer}])
    ended = reply_of(who, lambda p: p.get("ended"))
    out["last"] = ended.get("parameters", {})
    out["path"], out["address"] = path, address
    return out


def left():
    """What a pairing that was given up must not leave behind."""
    def is_on(prop):
        return pair.busctl("get-property", "org.bluez", "/org/bluez/hci0", "org.bluez.Adapter1", prop).stdout.strip() == "b true"

    address = pair.adapter(1, "Address")
    path = f"/org/bluez/hci0/dev_{address.replace(':', '_')}"
    paired = pair.busctl("get-property", "org.bluez", path, "org.bluez.Device1", "Paired").stdout.strip() == "b true"
    return {"pairable": is_on("Pairable"), "searching": is_on("Discovering"), "paired": paired}


NOTHING = {"pairable": False, "searching": False, "paired": False}


def locked_hint(word):
    """What a screen locker says of the session at the screen."""
    active = sh("loginctl", "show-seat", "seat0", "-P", "ActiveSession")[1]
    path = sh("busctl", "call", "org.freedesktop.login1", "/org/freedesktop/login1",
              "org.freedesktop.login1.Manager", "GetSession", "s", active)[1].split('"')[1]
    sh("busctl", "call", "org.freedesktop.login1", path, "org.freedesktop.login1.Session", "SetLockedHint", "b", word)


def to_a_question(who):
    """An Add and a pairing of WHO's, up to the question."""
    first_reply = ask(who, add=True)
    session_of = first_reply.get("parameters", {}).get("session")
    got = reply_of(who, lambda p: any(f.get("name", {}).get("text") == NAME for f in p["found"]))
    rows = [f for f in got.get("parameters", {}).get("found", []) if f.get("name", {}).get("text") == NAME]
    if rows:
        ask(who, call=["Pair", {"session": session_of, "found": rows[0]["found"]}])
    return session_of, question(who) if rows else None


def interruptions(check):
    for what in ("no answer", "Cancel", "the caller goes away", "the screen locks", "another person comes"):
        pair.forget()
        time.sleep(2)
        front("ann")
        device = Device()
        session_of, asked = to_a_question("ann")
        check("BS7", f"{what}: there was a question", asked)
        test = "BS4" if what in ("no answer", "Cancel") else "BS7"
        if what == "Cancel":
            ask("ann", call=["Cancel", {"session": session_of}])
        elif what == "the caller goes away":
            ask("ann", close=True)
        elif what == "the screen locks":
            locked_hint("true")
        elif what == "another person comes":
            front("bob")
        if test == "BS4":
            end = reply_of("ann", lambda p: p.get("ended"), 45).get("parameters", {}).get("ended", {}).get("end")
            want = "refused_here" if what == "Cancel" else "timed_out"
            check("BS4", f"{what}: the pairing ends as {want}", end == want, end)
            ask("ann", close=True)
        elif what != "the caller goes away":
            got = reply_of("ann", lambda p: False, 15)
            want = "locked" if what == "the screen locks" else "behind"
            check("BS7", f"{what}: the Add ends as {want}", error(got) == ("Stopped", want), got)
        now = until(lambda: left() == NOTHING, 10) or left() == NOTHING
        check(test, f"{what}: nothing is paired, pairable or searching", now, left())
        if what == "the screen locks":
            locked_hint("false")
        device.stop()
    front("ann")
    pair.forget()
    time.sleep(2)


def switches(seconds=10):
    """How often the service's threads gave up the processor, in SECONDS."""
    pid = sh("systemctl", "show", "-P", "MainPID", UNIT)[1]

    def total():
        n = 0
        for task in os.listdir(f"/proc/{pid}/task"):
            with open(f"/proc/{pid}/task/{task}/status") as f:
                n += sum(int(line.split()[1]) for line in f if line.startswith("voluntary_ctxt_switches"))
        return n

    before = total()
    time.sleep(seconds)
    return total() - before


def power_of_adapter():
    return pair.adapter(0, "Powered")


def off_holds():
    """The adapter is off and stays off, and the file says so."""
    time.sleep(8)
    return power_of_adapter() == "false" and '"on":false' in state()


def bs2(check):
    off = call("SetPower", {"on": False})
    check("BS2", "switched off", "error" not in off and power_of_adapter() == "false" and '"on":false' in state(), [off, state()])
    for unit, what in ((UNIT, "the service"), ("bluetooth.service", "bluetoothd")):
        sh("systemctl", "restart", unit)
        check("BS2", f"off stays off over a restart of {what}", off_holds(), [power_of_adapter(), state()])
    said = pair.adapter(0, "Powered", "b", "true")
    check("BS2", "switched on by another, it is switched off again", said == 0 and off_holds(), [said, power_of_adapter(), state()])
    on = call("SetPower", {"on": True})
    check("BS2", "and the person switches it on", "error" not in on and power_of_adapter() == "true", [on, state()])


def asks_us():
    """The second controller pairs with the computer, which has no Add open and
    did not ask for it. What the device saw, and whether anything is kept."""
    ours, its = pair.adapter(0, "Address"), pair.adapter(1, "Address")
    agent = pair.Agent("DisplayYesNo")
    said = set()
    try:
        # No default-agent: the computer's question goes to the service's.
        agent.send(f"select {its}")
        agent.send("scan bredr")
        path = f"/org/bluez/hci1/dev_{ours.replace(':', '_')}"
        found = until(lambda: path in pair.objects(), 30)
        agent.text = ""
        os.write(agent.fd, f"pair {ours}\n".encode())
        end = time.monotonic() + 45
        while found and time.monotonic() < end and not pair.END.search(agent.text):
            pair.read([agent], 0.3)
            for m in pair.ASKS["compare"].finditer(agent.text):
                if m.start() not in said:
                    said.add(m.start())
                    os.write(agent.fd, b"yes\n")
        ended = pair.END.search(agent.text)
        time.sleep(2)

        theirs = f"/org/bluez/hci0/dev_{its.replace(':', '_')}"
        kept = [f"{side} {prop}" for side, at in (("computer", theirs), ("device", path)) for prop in ("Paired", "Bonded", "Trusted")
                if pair.busctl("get-property", "org.bluez", at, "org.bluez.Device1", prop).stdout.strip() == "b true"]
        return {"found": bool(found), "asked": bool(said), "end": ended.group(0) if ended else None, "kept": kept,
                "said": "" if ended else agent.text[-700:]}
    finally:
        agent.stop()


def bs6(check):
    pair.forget()
    pair.adapter(0, "Discoverable", "b", "true")
    for what, word in (("as the computer is", "false"), ("made pairable by root", "true")):
        pair.adapter(0, "Pairable", "b", word)
        time.sleep(1)
        got = asks_us()
        refused = got["found"] and got["end"] is not None and got["end"] != "Pairing successful"
        check("BS6", f"{what}: a pairing nobody asked for fails", refused, got)
        check("BS6", f"{what}: nothing is kept", not got["kept"], got)
        pair.forget()
        time.sleep(2)
    check("BS6", "the question reached the computer", got["asked"], got)
    pair.adapter(0, "Pairable", "b", "false")
    pair.adapter(0, "Discoverable", "b", "false")


def bs12(check):
    pair.forget()
    time.sleep(10)
    pid = sh("systemctl", "show", "-P", "MainPID", UNIT)[1]
    def per():
        out = {}
        for task in os.listdir(f"/proc/{pid}/task"):
            with open(f"/proc/{pid}/task/{task}/status") as f:
                text = dict(l.split(":", 1) for l in f.read().splitlines() if ":" in l)
            out[f"{task}/{text['Name'].strip()}"] = int(text["voluntary_ctxt_switches"])
        return out
    a0 = per()
    since = sh("date", "+%H:%M:%S")[1]
    mon = subprocess.Popen(["busctl", "monitor", "--system"], stdout=open(f"{RUN}/mon.txt", "w"), stderr=subprocess.STDOUT)
    idle = switches()
    mon.kill()
    a1 = per()
    print("DIAG bs12 idle", idle, {k: a1[k] - a0.get(k, 0) for k in a1})
    with open(f"{RUN}/mon.txt", errors="replace") as f:
        for l in [l.strip()[:220] for l in f if "Type=" in l or "Sender=" in l][:80]:
            print("DIAG mon", l)
    print("DIAG", sh("journalctl", "-b", "-u", UNIT, "-u", "bluetooth", "--since", since, "--no-pager", "-o", "short-monotonic")[1][-2500:].replace("\n", "\nDIAG "))
    watching = Connection()
    watching.send("Watch", more=True)
    watching.next()
    open_ = switches()
    watching.s.close()
    check("BS12", "with nobody watching the service hardly wakes", idle <= 5, idle)
    check("BS12", "with a Watch open it looks by the clock", open_ > idle + 5, [idle, open_])


def results(*tests):
    out = {t: {} for t in tests}
    log = []

    def check(test, what, ok, said=""):
        out[test][what] = bool(ok)
        log.append(f"{test} {what}: {'ok' if ok else 'NOT OK'} {said}")

    return out, log, check


def names():
    for n in range(3):
        pair.adapter(n, "Alias", "s", f"device-{n}")


def part(name):
    out, log, check = results(name.upper())
    names()
    {"bs2": bs2, "bs6": bs6, "bs12": bs12}[name](check)
    print("\n".join(log))
    print(json.dumps(out))


def asleep():
    """The computer goes to sleep in the middle of a question; whoever runs the
    test wakes it."""
    def sleeps():
        with open("/sys/power/suspend_stats/success") as f:
            return int(f.read())

    out, log, check = results("BS7")
    front("ann")
    pair.forget()
    time.sleep(2)
    device = Device()
    _, asked = to_a_question("ann")
    check("BS7", "sleep: there was a question", asked)
    before = sleeps()
    sh("systemctl", "suspend")
    check("BS7", "sleep: the computer slept and woke", until(lambda: sleeps() > before, 90), [before, sleeps()])
    got = reply_of("ann", lambda p: False, 15)
    check("BS7", "sleep: the Add ends as sleep", error(got) == ("Stopped", "sleep"), got)
    check("BS7", "sleep: nothing is paired, pairable or searching", until(lambda: left() == NOTHING, 10), left())
    device.stop()
    print("\n".join(log))
    print(json.dumps(out))


def listed(who):
    """The devices as this person's Watch has them: who paired each, and
    whether the caller may forget it."""
    return ask(who, watch=True).get("parameters", {}).get("devices", [])


def whose(who, word):
    """The one device, once it reads `word` there."""
    def look():
        rows = listed(who)
        return rows[0] if len(rows) == 1 and rows[0].get("paired_by") == word else None

    return until(look, 15) or {"rows": listed(who)}


def pairs_anew(who, check):
    pair.forget()
    time.sleep(2)
    since = sh("date", "+%H:%M:%S")[1]
    mon = subprocess.Popen(["btmon", "-T"], stdout=open(f"{RUN}/btmon.txt", "w"), stderr=subprocess.STDOUT)
    device = Device()
    done = pairing(who, device, True)
    time.sleep(1)
    mon.kill()
    if done.get("last", {}).get("ended", {}).get("end") != "paired":
        print("DIAG journal", sh("journalctl", "-b", "-u", UNIT, "-u", "bluetooth", "--since", since, "--no-pager", "-o", "short-monotonic")[1][-4000:].replace("\n", "\nDIAG "))
        with open(f"{RUN}/btmon.txt", errors="replace") as f:
            keep = [l.rstrip()[:150] for l in f if l[:1] in "<>@=" or any(w in l for w in ("Status", "Reason", "Address", "Advertising", "Scan "))]
        print("DIAG btmon", len(keep))
        for l in keep[-350:]:
            print("DIAG", l)
        print("DIAG agent", repr(device.agent.text[-1500:]))
    check("BS13", f"{who} pairs", done.get("last", {}).get("ended", {}).get("end") == "paired", done)
    ask(who, close=True)
    return device


def is_paired(path):
    return pair.busctl("get-property", "org.bluez", path, "org.bluez.Device1", "Paired").stdout.strip() == "b true"


def bs13(check):
    path = f"/org/bluez/hci0/dev_{pair.adapter(1, 'Address').replace(':', '_')}"
    front("ann")
    device = pairs_anew("ann", check)
    mine = whose("ann", "me")
    check("BS13", "whoever paired it reads me, and may forget it", "forget" in mine.get("may", []), mine)
    # What is kept of who paired it outlasts bluetoothd. No link is left up over
    # its restart (see run), and the device no longer advertises: bluetoothd
    # powers its controllers off as it stops (see Device.stop).
    ask("ann", call=["Disconnect", {"device": mine.get("device", "")}])
    device.stop()
    sh("systemctl", "restart", "bluetooth.service")
    time.sleep(3)
    mine = whose("ann", "me")
    check("BS13", "and still does after bluetoothd has started anew", "forget" in mine.get("may", []), mine)
    front("bob")
    theirs = whose("bob", "another")
    check("BS13", "another person reads another, and may not", "may" in theirs and "forget" not in theirs["may"], theirs)
    got = ask("bob", call=["Forget", {"device": theirs.get("device", "")}])
    check("BS13", "and is refused, with nothing forgotten", error(got) == ("Refused", "not_administrator") and is_paired(path), got)
    sh("rouge-accounts", "admin", "bob", "on", timeout=60)
    admin = whose("bob", "another")
    check("BS13", "an administrator may, from the next look on", "forget" in admin.get("may", []), admin)
    got = ask("bob", call=["Forget", {"device": admin.get("device", "")}])
    check("BS13", "and does", "error" not in got and not is_paired(path), got)
    sh("rouge-accounts", "admin", "bob", "off", timeout=60)

    # Carol pairs it anew: the name that the others have seen does nothing.
    PEOPLE["carol"] = 9
    sign_in("carol")
    front("carol")
    device = pairs_anew("carol", check)
    front("ann")
    now = whose("ann", "another")
    check("BS13", "paired anew it has another name", now.get("device") not in (None, mine.get("device")), [mine, now])
    got = ask("ann", call=["Forget", {"device": mine.get("device", "")}])
    check("BS13", "and the old one does nothing", error(got) == ("Refused", "changed") and is_paired(path), got)

    # Carol's account is removed.
    sh("systemctl", "stop", "bs-carol")
    sh("rouge-accounts", "signout", "carol", timeout=100)
    sh("rouge-accounts", "wipe", "carol", timeout=100)
    front("bob")
    front("ann")
    gone = whose("ann", "unknown")
    check("BS13", "once the account is gone, nobody knows who paired it", "may" in gone and "forget" not in gone["may"], gone)
    pair.forget()
    time.sleep(2)
    device.stop()


def run():
    """Stop a device that advertises (Device.stop) before bluetoothd is restarted: it is not heard again."""
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o1777)
    names()
    out, log, check = results("BS1", "BS2", "BS3", "BS4", "BS6", "BS7", "BS8", "BS9", "BS10", "BS11", "BS12", "BS13")

    # First, while the second controller is still as it starts, and with no Add.
    bs6(check)
    bs2(check)

    for name in PEOPLE:
        sign_in(name)
    front("ann")

    check("BS1", "the file says an adapter that is on", until(lambda: '"on":true' in state() and '"has_adapter":true' in state()), state())
    seen = ask("ann", watch=True).get("parameters", {})
    check("BS1", "the person at the screen is told the list", seen.get("power") == "on" and seen.get("devices") == [], seen)

    device = Device()
    done = pairing("ann", device, False)
    end = done.get("last", {}).get("ended", {}).get("end")
    check("BS3", "no pairs nothing and the row stays",
          end == "refused_here" and any(f["found"] == done["found"]["found"] for f in done["last"].get("found", [])), done)
    ask("ann", close=True)
    device.stop()
    time.sleep(2)

    # Without forgetting: the person who said no tries again, with a device
    # that BlueZ knows from the search before.
    device = Device()
    done = pairing("ann", device, True)
    end = done.get("last", {}).get("ended", {}).get("end")
    number = (done.get("question") or {}).get("number")
    check("BS3", "a number to compare, the same on both sides", number and number == done.get("device"), done.get("question"))
    check("BS3", "nothing is paired before the person answers", done.get("waits"), done)
    check("BS3", "yes pairs, and the device is trusted", end == "paired"
          and pair.busctl("get-property", "org.bluez", done.get("path", "/"), "org.bluez.Device1", "Trusted").stdout.strip() == "b true", done)
    listed = until(lambda: ask("ann", watch=True).get("parameters", {}).get("devices"), 10) or []
    check("BS3", "the device is in the list, by its name", [d.get("name", {}).get("text") for d in listed] == [NAME], listed)
    ask("ann", close=True)

    def has(prop):
        path = done.get("path", "/")
        return pair.busctl("get-property", "org.bluez", path, "org.bluez.Device1", prop).stdout.strip() == "b true"

    def link():
        return [d.get("link") for d in ask("ann", watch=True).get("parameters", {}).get("devices", [])]

    ident = listed[0]["device"] if listed else ""
    until(lambda: has("Connected"), 20)
    for method, want, word in (("Disconnect", False, "not_connected"), ("Connect", True, "connected")):
        got = ask("ann", call=[method, {"device": ident}])
        check("BS11", f"{method} is so when it is answered", "error" not in got and has("Connected") == want
              and until(lambda: link() == [word], 1), [got, link()])
    got = ask("ann", call=["Forget", {"device": ident}])
    check("BS11", "a forgotten device is in no list and BlueZ does not know it", "error" not in got
          and until(lambda: link() == [], 1) and done.get("path", "/") not in pair.busctl("tree", "org.bluez", "--list").stdout.split(), [got, link()])
    device.stop()

    address = done.get("address", "")
    log_text = sh("journalctl", "-b", "-u", UNIT, "--no-pager", "-o", "cat")[1]
    check("BS10", "no name and no address in the file or the log", address and
          not any(w in state() + log_text for w in (NAME, address, address.replace(":", "_"))), log_text[-600:])

    interruptions(check)

    bs13(check)
    front("ann")

    check("BS8", "somebody signed in behind is refused", error(ask("bob", watch=True)) == ("Refused", "not_allowed")
          and error(ask("bob", call=["SetPower", {"on": False}])) == ("Refused", "not_allowed") and '"on":true' in state())
    box = ["setpriv", "--ambient-caps=-all", "--inh-caps=-all", "bwrap", "--tmpfs", "/", "--ro-bind", "/usr", "/usr",
           "--ro-bind", "/etc", "/etc", "--ro-bind", "/run", "/run", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib",
           "--symlink", "usr/lib64", "/lib64", "--proc", "/proc", "--dev", "/dev", "--ro-bind", f"{RUN}/flatpak-info", "/.flatpak-info",
           "python3", "-I", ME, "boxed"]
    with open(f"{RUN}/flatpak-info", "w") as f:
        f.write("[Application]\nname=org.example.Fake\n")
    os.chmod(f"{RUN}/flatpak-info", 0o644)
    boxed = ask("ann", run=["systemd-run", "-q", "--user", "--scope", "--unit=app-flatpak-org.example.Fake-1", *box]).get("said", "")
    check("BS8", "a sandboxed app of the person at the screen is refused", "Refused not_allowed" in boxed, boxed[-300:])
    check("BS8", "a system service is refused", "Refused not_allowed" in
          sh("systemd-run", "-q", "--wait", "--pipe", "--uid=rouge-example", "python3", "-I", ME, "boxed")[1])
    check("BS8", "root may", "power" in first().get("parameters", {}))

    off = ask("ann", call=["SetPower", {"on": False}])
    check("BS1", "switched off: said when the call is answered", "error" not in off and until(lambda: '"on":false' in state(), 1), [off, state()])
    sh("systemctl", "restart", UNIT)
    check("BS9", "it stays off when the service starts again", until(lambda: '"on":false' in state()), state())
    on = ask("ann", call=["SetPower", {"on": True}])
    check("BS9", "and is switched on again", "error" not in on and until(lambda: '"on":true' in state()), [on, state()])

    for unit, what in ((UNIT, "the service"), ("bluetooth.service", "BlueZ")):
        sh("systemctl", "kill", "--signal=SIGKILL", unit)
        time.sleep(1)
        sh("systemctl", "start", "bluetooth.service")
        until(lambda: '"on":true' in state(), 30)
        pair.forget()
        time.sleep(2)
        device = Device()
        done = pairing("ann", device, True)
        check("BS9", f"after {what} was killed the agent is there again", done.get("last", {}).get("ended", {}).get("end") == "paired", done)
        ask("ann", close=True)
        # No link may be up when the device stops advertising, or when BlueZ is
        # killed next: the link stays, and a connected device is not heard.
        pair.forget()
        time.sleep(2)
        device.stop()

    bs12(check)

    print("\n".join(log))
    print(json.dumps(out))


def boxed():
    print(" ".join(x for x in error(first()) if x))


if __name__ == "__main__":
    {"run": run, "sleep": asleep, "part": lambda: part(sys.argv[2]), "session": lambda: session(sys.argv[2]), "boxed": boxed}[sys.argv[1]]()
