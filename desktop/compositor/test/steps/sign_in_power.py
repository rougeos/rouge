"""Restart and Shut Down on the sign-in screen (T2455; leave_service.rs, leave.rs). The compositor asks the leave
service itself there: `Prepare`, then the call on the same connection. The check is that service, the account
service and the program that draws the screen.

It draws nothing of its own to tell, so with gles it returns at once."""
import contextlib
import json
import os
import signal
import socket
import threading
import time

SECONDS = (30, 0)  # pixman and gles

LIMIT_S = 3  # in the place of every limit
TAB, RIGHT = 15, 106


class LeaveService:
    """What the compositor says to it, by connection, and what a test has it say."""

    def __init__(self, path):
        self.path, self.calls, self.conns, self.gone = path, [], [], []
        self.listens(4)
        self.goes_on()

    def listens(self, room):
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(self.path)
        self.listener.listen(room)

    def goes_on(self):
        threading.Thread(target=self.accepts, daemon=True).start()

    def stands_still(self):
        """It takes no connection any more, and there is no room for one to wait in."""
        self.listener.shutdown(socket.SHUT_RDWR)
        self.listener.close()
        os.unlink(self.path)
        self.listens(0)
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as one:
            one.connect(self.path)

    def accepts(self):
        with contextlib.suppress(OSError):
            while True:
                s = self.listener.accept()[0]
                self.conns.append(s)
                threading.Thread(target=self.hears, args=(s, len(self.conns) - 1), daemon=True).start()

    def hears(self, s, n):
        heard = b""
        with contextlib.suppress(OSError):
            while chunk := s.recv(4096):
                *whole, heard = (heard + chunk).split(b"\0")
                self.calls += [(n, json.loads(one)) for one in whole]
        self.gone.append(n)

    def says(self, state=None, error=None, **parameters):
        self.sends({"error": error, "parameters": parameters} if error else {"parameters": {"state": state}})

    def sends(self, *said):
        """All of it at once."""
        with contextlib.suppress(OSError):  # (One that was closed.)
            self.conns[-1].sendall(b"".join(json.dumps(one).encode() + b"\0" for one in said))

    def ends(self):
        self.conns[-1].shutdown(socket.SHUT_RDWR)

    def close(self):
        for s in (self.listener, *self.conns):
            s.close()


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-sign-in-power")
    folder, sock, path = os.path.join(rt, "shell.d"), os.path.join(rt, "accounts"), os.path.join(rt, "draws")
    os.makedirs(folder, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2455)")
    ann, tom = "annwyl", "tomasz"
    with open(os.path.join(folder, "draws.shell"), "w") as f:
        f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {path}\nlock = yes\n")
    def drawers():
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(4)
        return listener

    listener = drawers()
    a = hc.Accounts(sock, "right", [{"user": u, "name": u.title(), "state": "inactive", "unsaved": False} for u in (ann, tom)])
    a.most, a.last = 6, tom
    s = LeaveService(os.path.join(rt, "leave"))
    env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock, "ROUGE_COMPOSITOR_TEST_CHECK_MS": str(LIMIT_S * 1000), "ROUGE_COMPOSITOR_TEST_LEAVE": s.path}
    comp, ctl, _, log = hc.lock_start(renderer, target, rt, "wayland-sign-in-power", None, env, ("--shell-folders", folder))
    d = hc.LockDrawer(listener, 10)
    program = lambda: hc.ask(ctl, {"cmd": "lock_state"})["program"]

    def until(pred, what, timeout=5):
        """The drawer answers each state until something is so of the last."""
        assert hc.wait_for(lambda: pred(d.answers()), timeout, 0.02), f"waited for {what}: {d.told()}, {program()}"

    def is_(what=None, timeout=2, **how):
        """That the state comes to say this of it, and nothing else, and that it is on the screen."""
        want = what and {"what": what, "closed": False, **how}
        is_drawn = lambda p: p["drawn"] == p["told"]
        return bool(hc.wait_for(lambda: d.answers().get("leave") == want and is_drawn(program()), timeout, 0.02))

    button = lambda state: hc.told_to(ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})

    def press(**also):
        for state in ("press", "release"):
            button(state)
        if also:
            d.says(also)

    def asks_for(what):
        press(start=what)
        assert is_(what, **{"is": "asks"}), f"no question: {d.told()}"
        n = len(s.calls)
        press(answer="yes")
        assert hc.wait_for(lambda: d.answers() and len(s.calls) > n, 3, 0.01), f"nothing is asked: {d.told()}"

    def sent():
        """A restart that is out: since when."""
        asks_for("restart")
        n, since = len(s.calls), time.monotonic()
        s.says("ready")
        assert hc.wait_for(lambda: len(s.calls) > n, 2, 0.01), f"nothing is called: {d.told()}"
        return since

    closed = lambda timeout=1: bool(hc.wait_for(lambda: len(s.gone) == len(s.conns), timeout, 0.01))
    failed = {"is": "failed"}
    called = lambda since=0: [(n, c["method"].rsplit(".", 1)[1], c.get("parameters")) for n, c in s.calls[since:]]
    types = lambda text, *then: hc.press(ctl, *(hc.KEYS[k] for k in text), *then)
    goes = {"is": "goes"}

    def takes_input():
        """Whether what is typed and pressed counts. Nothing is left of it."""
        was = d.answers()
        types("ve")
        time.sleep(0.1)
        typed = d.answers()["typed"]
        press(choose=ann if was["chosen"] == tom else tom)
        time.sleep(0.1)
        return typed == 2, d.answers()["chosen"] != was["chosen"]

    try:
        until(lambda t: t.get("stage") == "locked" and len(t.get("people", [])) == 2, "the people")
        d.up()
        until(lambda t: program()["shown"] == 1, "its picture")

        press(start="sleep")
        time.sleep(0.2)
        none = is_()
        press(start="shutDown")
        say(none and is_("shutDown", **{"is": "asks"}) and s.conns == [], f"Sleep is not offered; Shut Down asks first, and nobody is asked for it yet: {none}, {d.told()['leave']}, {len(s.conns)}")
        hc.press(ctl, hc.ESCAPE)
        gone = is_()
        asks_for("shutDown")
        first = s.calls[0][1]
        say(gone and first == {"method": "com.rougeos.Leave.Prepare", "parameters": {"what": "shutDown"}, "more": True} and is_("shutDown", **goes) and len(s.calls) == 1,
            f"after yes the service is asked whether it may happen now: {gone}, {s.calls}, {d.told()['leave']}")
        types("ve")
        until(lambda t: t["typed"] == 2, "the letters")
        s.says("ready")
        ok = hc.wait_for(lambda: len(s.calls) == 2, 2, 0.01)
        say(ok and s.calls[1] == (0, {"method": "com.rougeos.Leave.ShutDown", "parameters": {}, "more": True}), f"and told to do it once that is so, on the same connection: {s.calls[1:]}")
        n = len(a.tries)
        emptied = hc.wait_for(lambda: d.answers()["typed"] == 0, 2, 0.02)
        took = takes_input()
        types("right", hc.ENTER)
        time.sleep(0.2)
        say(emptied and is_("shutDown", **goes) and took == (False, False) and len(a.tries) == n, f"from then on nothing that is typed or pressed counts, nor what was typed before, and nobody can sign in: {bool(emptied)}, {took}, {len(a.tries) - n}")
        s.says("begun")
        begun = is_("shutDown", **{"is": "begun"})
        for event in ("away", "front"):
            hc.told_to(ctl, {"cmd": "test_lock", "event": event})
        until(lambda t: not t["rests"] and program()["shown"] == 1, "the end of its rest")
        stays, took = is_("shutDown", **{"is": "begun"}), takes_input()
        say(begun and stays and took == (False, False), f"the program is told that it has begun, and another session in front changes nothing of it: {d.told().get('leave')}, {took}")
        was = d.answers()["chosen"]
        button("press")
        s.says(error="com.rougeos.Leave.Failed", reason="takenBack")
        ok, is_closed = is_("shutDown", **failed), closed()
        button("release")
        d.says({"choose": ann if was == tom else tom})
        time.sleep(0.2)
        say(ok and d.answers()["chosen"] == was, f"a press that began while it stood counts for nothing after it: {ok}, {was}, {d.told()['chosen']}")
        took = takes_input()
        say(ok and is_closed and took == (True, True), f"taken back, it says so, the connection ends, and the screen takes input again: {ok}, {is_closed}, {took}")

        # Why it does not happen.
        for error, parameters, want in (
            ("com.rougeos.Leave.AdministratorNeeded", {"people": [tom, "ghost"], "more": 1}, {"is": "people", "people": [tom], "others": 2}),
            ("com.rougeos.Leave.Held", {"lines": [{"who": "fwupd", "why": "Writing the firmware"}]}, {"is": "held"}),
            ("com.rougeos.Leave.OfTomorrow", {}, {"is": "failed"}),
        ):
            n = len(s.calls)
            asks_for("restart")
            s.says(error=error, **parameters)
            ok = is_("restart", **want) and closed()
            say(ok and called(n)[0][1:] == ("Prepare", {"what": "restart"}) and len(called(n)) == 1 and not {"ghost", "fwupd"} & set(json.dumps(d.lines()).split('"')),
                f"{error.rsplit('.', 1)[1]}: it is told why, by no name that is not on this screen, and nothing is called: {d.told()['leave']}, {called(n)}")
        n = len(s.calls)
        asks_for("restart")
        s.says("ofTomorrow")
        time.sleep(0.2)
        waits = is_("restart", **goes) and len(called(n)) == 1
        since = time.monotonic()
        s.says("ready")
        ok = hc.wait_for(lambda: len(called(n)) == 2, 2, 0.01)
        say(waits and ok and called(n)[1][1:] == ("Restart", {}), f"a state that is not known means to wait for the next: {waits}, {called(n)}")

        # The service says something else, and goes.
        time.sleep(1.2)
        s.says("ofTomorrow")
        s.ends()
        waits, took = is_("restart", **goes), takes_input()
        ok = is_("restart", timeout=LIMIT_S + 3, **failed)
        lasted = time.monotonic() - since
        say(waits and took == (False, False) and ok and len(called(n)) == 2 and lasted > LIMIT_S - 0.5,
            f"with the call out and the connection gone nobody knows: it waits, takes nothing, and does not call again: {waits}, {took}, {ok}, {called(n)}")
        say(ok and lasted < LIMIT_S + 1, f"and nothing that is said makes that longer: {lasted:.1f} s")
        since = sent()
        time.sleep(1.2)
        s.sends({"error": "com.rougeos.Leave.Failed", "parameters": {"reason": "notYet"}}, {"parameters": {"state": "begun"}})
        waits, is_closed, took = is_("restart", **goes), closed(), takes_input()
        ok = is_("restart", timeout=LIMIT_S + 3, **failed)
        lasted = time.monotonic() - since
        say(waits and is_closed and took == (False, False) and ok and LIMIT_S - 0.5 < lasted < LIMIT_S + 1,
            f"nor where it has not happened yet: that is its last word, and the wait is no longer for it: {waits}, {is_closed}, {took}, {ok}, {lasted:.1f} s")

        # It is over by the clock, though the answer was here before we looked.
        since, n = sent(), len(d.lines())
        comp.send_signal(signal.SIGSTOP)
        s.says("begun")
        time.sleep(max(0, since + LIMIT_S + 0.3 - time.monotonic()))
        comp.send_signal(signal.SIGCONT)
        ok = is_("restart", timeout=1.5, **failed)
        came = [l["leave"]["is"] for l in d.lines()[n:] if l.get("leave")]
        say(ok and "begun" not in came and takes_input() == (True, True), f"what is read once its time is over gives it no other: {ok}, {came}")

        asks_for("restart")
        s.ends()
        say(is_("restart", timeout=1, **failed), f"before the call it has not happened: {d.told()['leave']}")
        asks_for("restart")
        ok = is_("restart", timeout=LIMIT_S + 2, **failed)
        say(ok and closed(), f"nor with no answer, and the connection is closed: {d.told()['leave']}")

        def is_called(more):
            """Whether it is, where that comes with "ready"."""
            n = len(s.calls)
            asks_for("restart")
            s.sends({"parameters": {"state": "ready"}}, more)
            return not (is_("restart", **failed) and closed() and len(called(n)) == 1)

        early = next((more for more in ({"error": "com.rougeos.Leave.Failed", "parameters": {}}, {"parameters": {"state": "begun"}}) if is_called(more)), None)
        say(not early, f"what comes with the leave to call is no answer to the call, which is not made: {early}")
        logged = lambda: sum("the leave service at Prepares: Waits" in line for line in open(os.path.join(rt, "wayland-sign-in-power.log"), errors="replace"))
        asks_for("restart")
        n = logged()
        s.sends(*[{"parameters": {"state": "ofTomorrow"}}] * 8)
        waits = not closed(0.3) and is_("restart", **goes)
        s.says("ofTomorrow")
        ok = is_("restart", timeout=1, **failed) and closed()
        say(waits and ok and logged() == n + 1, f"the ninth answer that is not known ends it, and the log has the first alone: {waits}, {ok}, {logged() - n}")

        # A sign-in, whom the service does not see.
        a.takes = 1
        types("were", hc.ENTER)
        until(lambda t: t["check"] == "checking", "the sign-in")
        n = len(s.conns)
        press(menu="open")
        shut = hc.wait_for(lambda: d.answers() and not program()["menu"], 0.5, 0.02)
        press(start="restart")
        time.sleep(0.2)
        none = bool(shut) and d.answers()["check"] == "checking" and "leave" not in d.told()
        until(lambda t: t["check"] == "wrong", "its end")
        say(none and len(s.conns) == n, f"while somebody signs in neither is offered: {none}, {d.told().get('leave')}")
        asks_for("restart")
        n = len(s.calls)
        types("were", hc.ENTER)
        until(lambda t: t["check"] == "checking", "the sign-in")
        s.says("ready")
        # (It is told that the password is looked at before it is told that the restart is over.)
        over = hc.wait_for(lambda: "leave" not in d.answers() and len(s.gone) == len(s.conns), 1, 0.01)
        until(lambda t: t["check"] == "wrong", "its end")
        say(over and len(s.calls) == n, f"and one that begins meanwhile ends what was only prepared: {over}, {called(n)}")
        a.takes = 0

        # The keys.
        was = d.answers()["chosen"]
        n = len(d.lines())
        hc.press(ctl, TAB, RIGHT)
        time.sleep(0.1)
        keys = [l["key"] for l in d.lines()[n:] if "key" in l]
        ok = program()["bar"] and d.answers()["chosen"] == was
        types("v")
        until(lambda t: t["typed"] == 1, "the letter")
        say(ok and keys == ["tab", "right"] and not program()["bar"], f"Tab goes to the bar, which has the arrows then, and what is typed is the field's: {ok}, {keys}, {program()['bar']}")
        hc.press(ctl, hc.ESCAPE)

        # Another session in front.
        asks_for("shutDown")
        hc.told_to(ctl, {"cmd": "test_lock", "event": "away"})
        ok = closed()
        hc.told_to(ctl, {"cmd": "test_lock", "event": "front"})
        until(lambda t: not t["rests"] and program()["shown"] == 1, "the end of its rest")
        say(ok and is_(), f"another session in front takes it back: {ok}, {d.told().get('leave')}")

        # A service that takes no connection.
        s.stands_still()
        came = []
        for want in (goes, failed):
            press(start="restart")
            assert is_("restart", **{"is": "asks"}), f"no question: {d.told()}"
            press(answer="yes")
            came.append(is_("restart", timeout=1, **want))
            for event in ("away", "front"):
                hc.told_to(ctl, {"cmd": "test_lock", "event": event})
            until(lambda t: not t["rests"] and program()["shown"] == 1, "the end of its rest")
            hc.press(ctl, hc.ESCAPE)
        n = len(s.conns)
        s.goes_on()
        ok = hc.wait_for(lambda: len(s.conns) == n + 2, 2, 0.01) and closed()
        asks_for("restart")
        say(came == [True, True] and ok, f"while one still waits to be let in there is no second, and then there is: {came}, {len(s.conns) - n}")
        s.ends()
        assert is_("restart", timeout=1, **failed), f"its end: {d.told()}"

        # The cover alone, with the call out.
        n = len(s.calls)
        asks_for("shutDown")
        s.says("ready")
        ok = hc.wait_for(lambda: len(called(n)) == 2, 2, 0.01)
        tries = len(a.tries)
        os.kill(d.pid, signal.SIGKILL)
        hc.wait_for(lambda: program()["shown"] == 0, 2, 0.01)
        types("right", hc.ENTER)
        time.sleep(0.3)
        seen = hc.field_seen(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2])
        say(ok and seen == (0, None) and len(a.tries) == tries, f"with that program gone the cover takes nothing either: {seen}, {len(a.tries) - tries}")

        # The setup of a new computer has a session of that class too, which is open.
        hc.stop(comp, log)
        d.p.close()
        listener.close()  # (The one that was started again after the last waits there.)
        os.unlink(path)
        listener = drawers()
        comp, ctl, _, log = hc.lock_start(renderer, target, rt, "wayland-sign-in-setup", None, env, ("--shell-folders", folder), how="open")
        d = hc.LockDrawer(listener, 10)
        until(lambda t: "n" in t, "its first state")
        n = len(s.conns)
        for also in ({"start": "restart"}, {"answer": "yes"}):
            press(**also)
            time.sleep(0.2)
            d.answers()
        told = [l["leave"] for l in d.lines() if l.get("leave")]
        say(told == [] and len(s.conns) == n and hc.lock_state(ctl)["stage"] == "open", f"nothing of this in the setup of a new computer: {told}, {len(s.conns) - n}, {hc.lock_state(ctl)['stage']}")
    finally:
        d.p.close()
        hc.stop(comp, log)
        a.stop()
        s.close()
        listener.close()
