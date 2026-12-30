#!/usr/bin/env python3
"""G27's last part in the guest (task T1940): the change from one signed-in
person to another, as the account service makes it (os/accounts/src/between.rs).

What is real: the account service with its switch on (ROUGE_BETWEEN_PEOPLE=on,
for this part of this test alone), the login service, two sessions of
rouge-session@ on terminals of their own, and the check's socket.

What is NOT: the two desktops. In both sessions a stand-in runs as the session's
program (`stand`), which says and hears the compositor's lines and draws nothing.
So nothing here shows
- that the locked screen is what is seen, or that nothing of the other person's is,
- how long it takes to a desktop's real first frame,
- where the keys go.
Those are G45's, with two real desktops (two-desktops-guest.py).

Run as root, after two-people-guest.py has made the two people:
`change-guest.py change`. It prints `check NAME: True|False ...` and `fact NAME: ...`.
"""

import importlib.util
import json
import os
import re
import select
import socket
import sys
import time

RUN = "/run/g27"
SOCKET = "/run/rouge/accounts-check"
NOT_SHOWN = ("a stand-in plays both desktops: not shown here are the locked screen, that nothing of the other "
             "person's is seen, the time to a real first frame, and where the keys go")


def clock():
    return time.clock_gettime(time.CLOCK_BOOTTIME)


# --- the stand-in, as the person ---------------------------------------------

class Stand:
    """What the account service sees of a person's compositor. How it behaves is
    the word in NAME.mode, what it is to do comes as NAME.do, and what it hears
    and says is a line each of NAME.log, with the time and whether its session is
    in front then."""

    def __init__(self, folder, name, is_front):
        self.at, self.is_front = f"{folder}/change-{name}", is_front
        self.line, self.rest = None, b""
        self.change, self.was, self.again = None, False, 0

    def mode(self):
        try:
            with open(f"{self.at}.mode") as f:
                return f.read().strip()
        except OSError:
            return ""

    def note(self, **what):
        with open(f"{self.at}.log", "a") as f:
            f.write(json.dumps({"t": round(clock(), 3), "front": self.is_front(), **what}) + "\n")

    def say(self, **what):
        try:
            self.line.sendall(json.dumps(what).encode() + b"\n")
            self.note(said=what)
        except OSError:
            self.lost()

    def lost(self):
        self.note(lost=True)
        self.line.close()
        self.line, self.rest = None, b""

    def connects(self):
        s = socket.socket(socket.AF_UNIX)
        try:
            s.connect(SOCKET)
        except OSError:
            s.close()
            time.sleep(0.2)
            return
        self.line = s

    def hears(self, what):
        self.note(heard=what)
        if what.get("answer") == "ready":
            self.say(op="people", version=1, shown=self.was)
        elif what.get("say") == "get_ready":
            self.change = what["change"]
            if self.mode() == "draws late":
                time.sleep(1)
            if self.mode() != "draws nothing":
                self.say(op="drawn", change=self.change)
        elif what.get("say") == "open":
            self.change = what["change"]
            self.say(op="will_open", change=self.change)
        elif what.get("say") == "lock":
            self.change = what["change"]
            self.say(op="locked", change=self.change)

    def turn(self):
        """One look at everything."""
        if not self.line:
            self.connects()
        elif select.select([self.line], [], [], 0.03)[0]:
            try:
                got = self.line.recv(4096)
            except OSError:
                got = b""
            if not got:
                return self.lost()
            *whole, self.rest = (self.rest + got).split(b"\n")
            for x in whole:
                if self.line:
                    self.hears(json.loads(x))
        here = self.is_front()
        if here and self.line and self.change and self.mode() == "sets up and on" and clock() >= self.again:
            self.again = clock() + 1
            self.say(op="setting_up", change=self.change)
        if here and not self.was and self.change and self.line and self.mode() not in ("shows nothing", "sets up and on"):
            self.say(op="setting_up", change=self.change)
            self.say(op="shown", change=self.change)
        self.was = here
        try:
            with open(f"{self.at}.do") as f:
                do = json.load(f)
            os.unlink(f"{self.at}.do")
        except (OSError, ValueError):
            return
        if do["do"] == "leave" and self.line:
            self.lost()
        elif do["do"] == "change" and self.line:
            self.say(op="change", **({"user": do["user"]} if do.get("user") else {}))


def helpers():
    spec = importlib.util.spec_from_file_location("two_people_guest", f"{RUN}/two-people-guest.py")
    p = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(p)
    return p


def stand(name):
    p = helpers()
    mine = os.environ["XDG_SESSION_ID"]
    s = Stand(p.g.RUN, name, lambda: p.out(f"loginctl show-session {mine} -p Active --value") == "yes")
    s.note(began=True)
    p.g.notify("READY=1")
    while True:
        s.turn()


# --- the test, as root ---------------------------------------------------------

class Side:
    """One of the two people, as the test has them."""

    def __init__(self, p, name):
        self.p, self.name, self.at = p, name, f"{p.g.RUN}/change-{name}"

    def tty(self):
        return f"tty{self.p.session(self.name).get('VTNr')}"

    def log(self):
        try:
            with open(f"{self.at}.log") as f:
                return [json.loads(x) for x in f if x.endswith("\n")]
        except OSError:
            return []

    def mode(self, word=""):
        with open(f"{self.at}.mode", "w") as f:
            f.write(word)

    def do(self, **what):
        with open(f"{self.at}.new", "w") as f:
            json.dump(what, f)
        os.replace(f"{self.at}.new", f"{self.at}.do")

    def hears(self, since, limit=10, **want):
        """The first line from SINCE on that has all of WANT; {} if none comes."""
        def found():
            return next((x for x in self.log()[since:] if want.items() <= x.get("heard", {}).items()), None)
        self.p.wait(found, limit)
        return found() or {}


def sleeps_done():
    with open("/sys/power/suspend_stats/success") as f:
        return int(f.read())


def journal_at(which, text, since):
    """When the first line with TEXT from SINCE on was said, by the clock since the start."""
    said = os.popen(f"journalctl -b {which} -o short-monotonic --no-pager").read()
    for line in said.splitlines():
        found = re.match(r"\[ *([0-9.]+)\]", line)
        if found and text in line and float(found[1]) >= since:
            return float(found[1])
    return None


class Stopped(Exception):
    """What the rest of this part stands on is not there."""


def seconds(t, line):
    """From T to when LINE was heard; None where it never was."""
    return round(line["t"] - t, 2) if line else None


def words(entries):
    """What was heard and said, short enough for a check's line."""
    out = []
    for x in entries:
        h, s = x.get("heard"), x.get("said")
        out.append(("<" + str(h.get("say") or h.get("answer") or h.get("step")) + (f" {h['reason']}" if "reason" in h else "")) if h
                   else ">" + s["op"] if s else "began" if "began" in x else "lost")
    return " ".join(out)


def change():
    p = helpers()
    g, sh, out, check, wait, front, fact, where = p.g, p.sh, p.out, p.check, p.wait, p.front, p.fact, p.where
    fact("what this part does not show", NOT_SHOWN)
    a, b = Side(p, p.A), Side(p, p.B)

    def need(name, ok, detail):
        """A check that the rest stands on: without it nothing more is tried."""
        check(name, ok, detail)
        if not ok:
            fact("change: stopped at this, nothing after it was tried", name)
            fact("change: the sign-in screen, the rules and the sessions said", out(
                "journalctl -b -o short-monotonic --no-pager -u rouge-accounts -u rouge-greeter -u 'rouge-screen*' "
                "-u 'rouge-session@*' | cut -c1-220 | tail -40"))
            raise Stopped

    def closed(user):
        """After USER's sign-in the service closes the sign-in screen and asks
        the rules once more. A sign-in screen brought before that is over is
        closed with it."""
        wait(lambda: not g.active("rouge-greeter.service"), 20)
        time.sleep(0.5)
        wait(lambda: out(f"systemctl is-active rouge-screen@{user}") in ("inactive", "failed"), 20)

    def connected(x):
        """Whether X's session has said on the connection it has now that it knows the
        words. More may have been said on it since: a sign-in's `open` comes at once."""
        for e in reversed(x.log()):
            if "began" in e or "lost" in e:
                return False
            if e.get("said", {}).get("op") == "people":
                return True
        return False

    for x in (a, b):
        sh(f"rouge-accounts signout {x.name}")
    need("change: both have signed out, and the sign-in screen is in front", wait(g.greeter_front, 30), where())
    g.drop_in("rouge-session@.service", "g27-change",
              f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/change-guest.py stand %i\n")
    g.drop_in("rouge-accounts.service", "g27-change", "[Service]\nEnvironment=ROUGE_BETWEEN_PEOPLE=on\n")
    # Nobody is signed in: a planned stop of the service signs everybody out.
    sh("systemctl restart rouge-accounts")
    wait(lambda: sh("rouge-accounts list")[0] == 0, 30)
    sh("systemctl restart rouge-greeter")
    need("change: the first is signed in, with a stand-in for the desktop",
         p.sign_in(p.A) and wait(lambda: front() == a.tty(), 10) and p.running(p.A), where())
    closed(p.A)
    p.sign_in_screen()
    need("change: the sign-in screen is in front again, with the first behind it", g.greeter_front(), where())
    need("change: both are signed in, with a stand-in for each desktop",
         p.sign_in(p.B) and wait(lambda: front() == b.tty(), 10) and p.running(p.A) and p.running(p.B), where())
    closed(p.B)
    for x in (a, b):
        ready = x.hears(0, answer="ready")
        need(f"change: {x.name}'s session is told that another person can be brought forward",
             ready.get("heard") == {"answer": "ready", "people": 2, "others": True} and wait(lambda: connected(x), 5), words(x.log()))

    for x in (a, b):
        check(f"change: {x.name}'s session was told to open as it came forward, with no file for it",
              x.hears(0, say="open").get("heard", {}).get("change") and not os.path.exists(f"/run/rouge-session/{x.name}.permit"), words(x.log()))

    def asks(who, other):
        """WHO asks for OTHER: where both logs stood, the time, and the number."""
        n, m, t = len(who.log()), len(other.log()), clock()
        who.do(do="change", user=other.name)
        number = who.hears(n, step="changing").get("heard", {}).get("change")
        return n, m, t, number

    def given_up():
        """How many changes the service has given up. It says so when one is over."""
        return out("journalctl -b -u rouge-accounts -o cat --no-pager").count("a change was given up")

    def said(who, n, other, m):
        return f"{who.name}: {words(who.log()[n:])} | {other.name}: {words(other.log()[m:])} | {where()}"

    # There and back.
    last = 0
    for who, other in ((b, a), (a, b)):
        n, m, t, number = asks(who, other)
        done = who.hears(n, answer="done", change=number)
        took = seconds(t, done)
        need(f"change: {who.name} asks for {other.name}, who comes forward, and hears that it is done, within 4 s",
             done and number > last and took < 4 and front() == other.tty()
             and other.hears(m, say="get_ready", change=number, picked=True),
             f"{'not heard' if took is None else f'{took} s'}, {said(who, n, other, m)}")
        fact(f"change: from {who.name}'s asking to the stand-in's `shown` heard", f"{took} s")
        last = number

    # From behind: refused, and not at once.
    n, m = len(a.log()), len(b.log())
    t = clock()
    a.do(do="change", user=b.name)
    no = a.hears(n, answer="unavailable", reason="error")
    check("change: one behind is refused after a second, and nobody is told to get ready",
          no and no["t"] - t >= 1 and front() == b.tty() and not b.log()[m:], said(a, n, b, m))

    # For nobody by name: G20's stand-in for the sign-in screen starts, and never
    # says a word of a change.
    n, t = len(b.log()), clock()
    b.do(do="change")
    number = b.hears(n, step="changing").get("heard", {}).get("change")
    came = wait(lambda: g.active("rouge-greeter.service"), 8)
    noted = os.path.exists("/run/rouge/accounts/changing")
    back = b.hears(n, limit=20, answer="back", change=number, reason="start")
    gone = wait(lambda: not g.active("rouge-greeter.service"), 10)
    check("change: a sign-in screen that is started and does not draw is given up after 10 s and stopped, and the one who asked stays in front",
          came and noted and back and 9 < back["t"] - t < 13 and all(x["front"] for x in b.log()[n:]) and gone and front() == b.tty()
          and not os.path.exists("/run/rouge/accounts/changing"), f"after {seconds(t, back)} s, {words(b.log()[n:])} {where()}")
    # Its place is free once the rules, which have stopped the screen, have ended.
    wait(lambda: out("systemctl is-active rouge-screen") != "activating", 10)
    time.sleep(0.5)

    # The other draws nothing.
    a.mode("draws nothing")
    n, m, t, number = asks(b, a)
    back = b.hears(n, answer="back", change=number, reason="silent")
    check("change: the other draws nothing: nobody comes forward, it is given up within 4 s, and the other is locked",
          back and back["t"] - t < 4 and back["front"] and front() == b.tty() and a.hears(m, say="lock", change=number)
          and not any(x["front"] for x in a.log()[m:]), said(b, n, a, m))

    # The one who asked gives it up (Escape ends the connection).
    a.mode("draws late")
    n, m, _, number = asks(b, a)
    b.do(do="leave")
    check("change: the one who asked goes away before the other has drawn: nobody comes forward, and the other is locked",
          number and a.hears(m, say="lock", change=number) and front() == b.tty()
          and not any(x["front"] for x in a.log()[m:]), said(b, n, a, m))

    # The other comes forward and shows nothing.
    before = p.greeter_starts()
    wait(lambda: connected(b), 10)
    a.mode("shows nothing")
    n, m, t, number = asks(b, a)
    back = b.hears(n, answer="back", change=number, reason="silent")
    check("change: the other shows nothing once in front: the one who asked is in front again as they hear it, within 7 s",
          back and back["front"] and back["t"] - t < 7 and front() == b.tty() and a.hears(m, say="lock", change=number)
          and any(x["front"] for x in a.log()[m:]), said(b, n, a, m))

    # The same, and the one who asked crashes meanwhile: their session is a new one,
    # which hears nothing of the end.
    ended = given_up()
    n, m, _, number = asks(b, a)
    came, was = number and wait(lambda: front() == a.tty(), 10), p.session(p.B).get("Id")
    sh(f"systemctl kill -s KILL {p.unit(p.B)}")
    back = wait(lambda: front() == b.tty() and p.session(p.B).get("Id") not in (None, "", was), 15)
    check("change: the one who asked crashes while the other shows nothing: they are in front again, with a new session",
          came and back and p.greeter_starts() == before, f"{was} then {p.session(p.B).get('Id')}, {said(b, n, a, m)}")
    need("change: that session knows the words again", wait(lambda: p.running(p.B) and connected(b), 30), words(b.log()))
    # Their new session can be in front before that change is over: the service watches for 2 s more whether the switch
    # still comes, and answers `busy` meanwhile.
    t = clock()
    need("change: and that change is over within 10 s", wait(lambda: given_up() > ended, 10), f"{ended} then {given_up()}")
    fact("change: it was over so long after that session knew the words", f"{clock() - t:.1f} s")

    # The other's session ends once it is in front: killed, then stopped.
    for how, cmd in (("is killed", "systemctl kill -s KILL"), ("ends for good", "systemctl stop")):
        n, m, _, number = asks(b, a)
        came = number and wait(lambda: front() == a.tty(), 10)
        t = clock()
        sh(f"{cmd} {p.unit(p.A)}")
        # Seen by itself, before the 3 s in which it has to say something.
        back = b.hears(n, answer="back", change=number, reason="error")
        time.sleep(3)
        check(f"change: the other's session {how} once in front: the one who asked is in front again within 2 s, and no sign-in screen came",
              came and back and seconds(t, back) < 2 and front() == b.tty() and p.greeter_starts() == before,
              f"back after {seconds(t, back)} s, {said(b, n, a, m)}")
        if how == "is killed":
            again = wait(lambda: p.running(p.A) and connected(a), 30)
            check("change: that session starts again behind", again and front() == b.tty(), where())

    # The other is signed out once in front: the screen rules wait for the change.
    p.sign_in_screen()
    # (A sign-in is shown by the desktop's own word.)
    a.mode()
    if p.sign_in(p.A) and wait(lambda: front() == a.tty(), 10):
        closed(p.A)
        n, m, _, number = asks(a, b)
        a.hears(n, answer="done", change=number)
        a.mode("shows nothing")
        before = p.greeter_starts()
        n, m, _, number = asks(b, a)
        came = number and wait(lambda: front() == a.tty(), 10)
        sh(f"rouge-accounts signout {p.A}")
        back = b.hears(n, answer="back", change=number)
        time.sleep(3)
        check("change: the other is signed out once in front: the one who asked is in front again, and no sign-in screen came",
              came and back and front() == b.tty() and p.greeter_starts() == before, said(b, n, a, m))
    else:
        check("change: the other is signed out once in front: the one who asked is in front again, and no sign-in screen came",
              False, f"not signed in: {where()}")
    # The one who asked ends for good while the other shows nothing.
    a.mode()
    b.mode("shows nothing")
    p.sign_in_screen()
    if p.sign_in(p.A) and wait(lambda: front() == a.tty(), 10):
        closed(p.A)
        n, m, _, number = asks(a, b)
        came = number and wait(lambda: front() == b.tty(), 10)
        t = clock()
        sh(f"systemctl stop {p.unit(p.A)}")
        comes = wait(g.greeter_front, 25)
        took, seat = round(clock() - t, 1), out("loginctl show-seat seat0 -p ActiveSession --value")
        whose = " ".join(out(f"loginctl show-session {seat} -p Id -p Name -p Class -p VTNr").split()) if seat else "no session"
        check("change: the one who asked ends for good while the other shows nothing: the sign-in screen comes",
              came and comes and p.running(p.B),
              f"{'in front' if comes else 'not in front'} after {took} s; in front now: {whose}; "
              f"the other came forward before: {bool(came)}; {said(a, n, b, m)}")
    else:
        check("change: the one who asked ends for good while the other shows nothing: the sign-in screen comes", False,
              f"not signed in: {where()}")
    # A sleep in the middle of a change. The host wakes the computer.
    a.mode()
    b.mode()
    p.sign_in_screen()
    if p.sign_in(p.A) and wait(lambda: front() == a.tty(), 10):
        closed(p.A)
        b.mode("draws nothing")
        slept, since = sleeps_done(), time.monotonic()
        n, m, _, number = asks(a, b)
        fact("change: the sleep was asked", sh("systemctl suspend 2>&1; echo rc=$?; sleep 3; journalctl -b -u systemd-logind -u systemd-suspend -o cat --no-pager | tail -8")[1])
        woke = wait(lambda: sleeps_done() > slept, 90)
        back = a.hears(n, answer="back", change=number, reason="sleep")
        gave = journal_at("-u rouge-accounts", "a change was given up: sleep", since)
        entry = journal_at("-k", "PM: suspend entry", since)
        check("change: a sleep in the middle of a change: it is given up before the computer sleeps, and the one who asked stays",
              woke and number and back and gave and entry and gave <= entry and front() == a.tty()
              and b.hears(m, say="lock", change=number) and not any(x["front"] for x in b.log()[m:]),
              f"woke {woke}, given up at {gave}, suspend entry at {entry}; {said(a, n, b, m)}")
        b.mode()
        n, m, _, number = asks(a, b)
        check("change: after the wake a new press changes", a.hears(n, answer="done", change=number) and front() == b.tty(), said(a, n, b, m))
    else:
        check("change: a sleep in the middle of a change: it is given up before the computer sleeps, and the one who asked stays",
              False, f"not signed in: {where()}")
    both = "change: a sleep while the one who asked is being signed out: the change is over before the computer sleeps"
    a.mode()
    b.mode()
    p.sign_in_screen()
    if p.sign_in(p.A) and wait(lambda: front() == a.tty(), 10):
        closed(p.A)
        b.mode("shows nothing")
        since, slept, ended = time.monotonic(), sleeps_done(), given_up()
        n, m, _, number = asks(a, b)
        came = number and wait(lambda: front() == b.tty(), 10)
        sh(f"rouge-accounts signout {p.A} >/run/g27/signout.log 2>&1 & sleep 0.3; systemctl suspend")
        woke = wait(lambda: sleeps_done() > slept, 90)
        over = wait(lambda: given_up() > ended, 10)
        gone = wait(lambda: not p.running(p.A), 30)
        gave = journal_at("-u rouge-accounts", "a change was given up", since)
        entry = journal_at("-k", "PM: suspend entry", since)
        time.sleep(3)
        check(both, came and woke and over and gone and gave and entry and gave <= entry
              and b.hears(m, say="lock", change=number) and (front() == b.tty() or g.greeter_front()),
              f"came {bool(came)}, woke {bool(woke)}, signed out {bool(gone)}, given up at {gave}, suspend entry at {entry}; "
              f"{said(a, n, b, m)}; {out('tail -3 /run/g27/signout.log')}")
    else:
        check(both, False, f"not signed in: {where()}")
    # A third one is signed out while a change is slow: it does not wait for it.
    third, c = "change: a third person signed out while a change is slow is not kept waiting", Side(p, "g27c")
    a.mode()
    b.mode()
    c.mode()
    rc, o = sh(f"rouge-accounts create {c.name} --size 1G", env={"NEWPASSWORD": p.PASSWORD})
    signed = rc == 0
    for x in (c, a):
        if signed:
            p.sign_in_screen()
            signed = p.sign_in(x.name) and wait(lambda: front() == x.tty(), 10)
            if signed:
                closed(x.name)
    if signed and p.running(p.B):
        b.mode("sets up and on")
        n, m, _, number = asks(a, b)
        came = number and wait(lambda: front() == b.tty(), 10)
        t = clock()
        rc, o = sh(f"rouge-accounts signout {c.name}")
        took = round(clock() - t, 1)
        stamps = out(f"systemctl show rouge-screen@{c.name} -p ExecMainStartTimestampMonotonic "
                     f"-p ExecMainExitTimestampMonotonic --value").split()
        ran = round((int(stamps[1]) - int(stamps[0])) / 1e6, 1) if len(stamps) == 2 else None
        runs = os.path.exists("/run/rouge/accounts/changing")
        b.mode("shows nothing")
        check(third, came and rc == 0 and runs and ran is not None and 0 <= ran < 1.5 and front() == b.tty(),
              f"signed out in {took} s, the rules' run for them took {ran} s, the change still ran {runs}; {said(a, n, b, m)}")
        a.hears(n, limit=20, answer="back", change=number)
    else:
        check(third, False, f"not signed in: {rc} {o[-200:]} {where()}")
    fact("change: the account service said", out("journalctl -b -u rouge-accounts -o cat --no-pager | grep 'between people' | tail -12"))


if __name__ == "__main__":
    try:
        {"stand": stand, "change": change}[sys.argv[1]](*sys.argv[2:])
    except Stopped:
        pass
    print(f"end {sys.argv[1]}", flush=True)
