"""What a compositor says to the account service, and hears, as one person's screen gives way to
another's (T2315; between.rs, docs/proposals/between-people-line.md). The service is the check's own.
There is one compositor here, and `test_lock` sends it behind another session and brings it back.

First a person's session, then the same with a program that draws its locked screen, then what that
program asks for, then the cover's sign for somebody else, then the sign-in screen."""
import contextlib
import json
import os
import signal
import socket
import time

SECONDS = (84, 0)
LIMIT_S = 1.5  # in the place of every limit
LEFT, RIGHT = 105, 106


def step(hc, renderer, target, work):
    # (It draws the lock's field and nothing of its own: lock_password looks at that with both.)
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-between-people")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2315)")
    person(hc, renderer, target, rt, say)
    shift(hc, renderer, target, rt, say)
    program(hc, renderer, target, rt, say)
    request(hc, renderer, target, rt, say)
    cover(hc, renderer, target, rt, say)
    greeter(hc, renderer, target, rt, say)


class Line:
    """The compositor's side of the connection, as the service has it, and its lock."""

    def __init__(self, hc, ctl, accounts):
        self.hc, self.ctl, self.a, self.got = hc, ctl, accounts, None

    def words(self, since=0):
        return [(asks["op"], asks.get("change")) for _, asks in self.a.words[since:]]

    def says(self, want, *does, within=3):
        """What it says from now on, after `does`: `want`, and nothing more for a while."""
        n = len(self.a.words)
        for do in does:
            do()
        self.hc.wait_for(lambda: len(self.a.words) >= n + len(want), within, 0.01)
        time.sleep(0.15)
        self.got = self.words(n)
        return self.got == want

    def word(self, say, change, **more):
        return lambda: self.a.say(say=say, change=change, **more)

    def tells(self, **word):
        """Whether its connection still takes that."""
        try:
            self.a.say(**word)
        except OSError:
            return False
        return True

    def event(self, name):
        return lambda: self.hc.told_to(self.ctl, {"cmd": "test_lock", "event": name})

    def front(self):
        """Forward, until it has said that its first frame is there. (It says so once it has heard a number.)"""
        n = len(self.a.words)
        self.event("front")()
        if self.hc.ask(self.ctl, {"cmd": "lock_state"})["between"]["change"] is not None:
            self.hc.wait_for(lambda: "shown" in [w[0] for w in self.words(n)], 3, 0.01)

    def lock(self):
        return self.hc.lock_state(self.ctl)

    def keys(self):
        return self.hc.ask(self.ctl, {"cmd": "lock_state"})["between"]["keys"]

    def is_known(self, within=8):
        """The service has it on a connection, from which it has heard `people`."""
        n = len([w for w in self.words() if w[0] == "people"])
        return lambda: bool(self.hc.wait_for(lambda: len([w for w in self.words() if w[0] == "people"]) > n, within, 0.02))


def shift(hc, renderer, target, rt, say):
    """Shift held as the person signs in keeps the apps closed (T3096; restore.rs), by the service's word
    as by the permission file. Sessions that start behind the sign-in screen, as one does with the change
    between people: a compositor says that Shift sets all aside in its log."""
    held = "Shift is held at the sign-in"
    for name, what, permit, steps, want in (
        ("word", "the word `open`, and it comes to the front for the first time", None, ("open", "front"), True),
        ("file", "the permission file, and it comes to the front for the first time", 30, ("front",), True),
        ("neither", "neither, and it comes to the front locked", None, ("front",), False),
        ("again", "the word `open` for one that has been in front, locked: it is no sign-in", None, ("front", "away", "open", "front"), False),
        ("lapsed", "the word `open`, and `lock` before it comes to the front", None, ("open", "lock", "front"), False),
    ):
        env = {"ROUGE_COMPOSITOR_TEST_BEHIND": "1"}
        with hc.lock_with(renderer, target, rt, "wayland-shift-" + name, "vexqjypzwkbm", env, permit) as c:
            a = c.accounts
            l = Line(hc, c.ctl, a)
            assert hc.wait_for(c.can_lock, 5), "the service is not found"
            a.stop()
            a.knows = 1
            known = l.is_known()
            a.start()
            assert known(), f"it does not say `people`: {l.words()}"
            for step in steps:
                if step == "open":
                    assert l.says([("will_open", 1 + steps.index(step))], l.word("open", 1 + steps.index(step))), f"{name}: `open` is not taken: {l.got}"
                elif step == "lock":
                    assert l.says([("locked", 2)], l.word("lock", 2)), f"{name}: `lock`: {l.got}"
                else:
                    l.event(step)()
            stage = c.stage()
            hc.ask(c.ctl, {"cmd": "test_front", "shift": True})
            is_held = bool(hc.wait_for(lambda: held in c.logged(), 1))
            say(is_held == want, f"Shift held, {what}: {'the apps are set aside' if want else 'Shift does nothing'}: {is_held}, the screen {stage}")


def person(hc, renderer, target, rt, say):
    right = "vexqjypzwkbm"
    env = {"ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000))}
    with hc.lock_with(renderer, target, rt, "wayland-between", right, env) as c:
        a = c.accounts
        l = Line(hc, c.ctl, a)
        away, front, sleep = l.event("away"), l.front, l.event("sleep")
        shows = c.shows
        types = lambda text="ve": c.type(text)
        clear = lambda: hc.press(c.ctl, hc.ESCAPE)

        def opens():
            """By the password."""
            clear()
            c.type(right)
            hc.press(c.ctl, hc.ENTER)
            return hc.stage_is(c.ctl, "open")

        # A service of today.
        assert hc.wait_for(c.can_lock, 5), "the service is not found"
        away(), front()
        types()
        say(shows((2, None)) and not a.words and l.keys() == "take", f"a service that does not say that it knows the words: it is told none, and a screen that comes back takes keys: {c.seen()}, {l.words()}")
        a.conns[0].sendall(b'{"say":"lock","change":1}\n')
        say(hc.wait_for(lambda: a.came == 2, 5), f"and a word from it ends the connection: {a.came}")
        assert hc.wait_for(c.can_lock, 5), "no other connection"
        assert opens(), f"the password does not open it: {c.stage()}, {c.seen()}"

        # One that knows them, after a start of its own.
        a.stop()
        a.knows = 1
        known, began = l.is_known(), time.monotonic()
        a.start()
        ok = known()
        first = a.words[0][1] if a.words else None
        say(ok and first == {"op": "people", "version": 2, "shown": True}, f"it says `people` first, and that it is in front with a frame: {first}, after {time.monotonic() - began:.1f} s")

        # In front, open.
        say(l.says([("no", 1), ("no", 1)], l.word("get_ready", 1, picked=True), l.word("open", 1)) and c.stage() == "open", f"in front neither `get_ready` nor `open` fits: {l.got}")
        since = time.monotonic()
        ok = l.says([("locked", 2)], l.word("lock", 2))
        say(ok and c.stage() == "locked" and time.monotonic() - since > 1.2, f"`lock` locks it, and `locked` is said once the cover is all that is seen: {l.got}, {c.stage()}")
        say(l.says([("no", 2), ("no", 2), ("locked", 2)], l.word("get_ready", 2), l.word("open", 2), l.word("lock", 2)), f"locked in front: {l.got}")
        say(l.says([], l.word("lock", 1), within=0.3), f"a lower number has no answer: {l.got}")

        # The check that runs ends, and the answer goes over the next connection.
        a.takes = 1.0
        clear()
        c.type(right)
        n, came = len(a.asked), a.came
        hc.press(c.ctl, hc.ENTER)
        assert hc.wait_for(lambda: len(a.asked) > n, 3), "no check"
        waits = hc.wait_for(lambda: c.seen()[1] == "wait", 0.5, 0.03)
        # (The next connection would take the sign away too.)
        a.ready.clear()
        a.say(say="lock", change=3)
        gone = c.shows((0, None))
        ok = l.says([("people", None), ("locked", 3)], a.ready.set)
        time.sleep(1.2)
        a.takes = 0
        say(ok and a.came == came + 1 and c.stage() == "locked", f"`lock` during a check of the right password: that is over and opens nothing, and `locked` comes on the next connection: {l.got}, {c.stage()}")
        say(waits and gone, f"and its sign to wait has gone, with no other connection yet: {waits}, {gone}")

        # Behind, and brought forward.
        away()
        say(l.says([("no", 3)], l.word("open", 3)), f"behind, `open` after the `lock` of the same change: refused: {l.got}")
        say(l.says([("drawn", 4)], l.word("get_ready", 4, picked=True)), f"behind, with no program to draw: `drawn` at once: {l.got}")
        ok = l.says([("setting_up", 4), ("shown", 4)], front)
        took = shows((0, None))
        types()
        say(ok and took and shows((2, None)), f"brought to the front: `setting_up`, `shown`, and keys count, as it was picked: {l.got}, {c.seen()}")
        away(), front()
        gone = shows(None)
        types()
        time.sleep(0.2)
        say(gone and c.seen() is None and l.keys() == "never", f"it comes back and nobody picked it: no field, and no key counts: {c.seen()}")
        clear()
        ok = shows((0, None))
        types()
        say(ok and shows((2, None)), f"but after Escape: {c.seen()}")
        away(), front()
        gone = shows(None)
        for state in ("press", "release"):
            hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})
        say(gone and shows((0, None)), f"or a press: {c.seen()}")

        # A word lasts until the next, a sleep, or the connection's end.
        away()
        ok = l.says([("drawn", 5)], l.word("get_ready", 5, picked=True)) and l.says([("drawn", 6)], l.word("get_ready", 6))
        front()
        say(ok and shows(None), f"picked by one change, and not by the next: no key counts: {l.got}, {c.seen()}")
        away()
        ok = l.says([("drawn", 7)], l.word("get_ready", 7, picked=True))
        known = l.is_known()
        a.stop()
        a.start()
        ok = ok and known()
        front()
        say(ok and shows(None), f"nor once the connection has ended that said it: {c.seen()}")
        first = [asks for _, asks in a.words if asks["op"] == "people"][-1]
        say(first["shown"] is False, f"and on the next one it says that it is behind: {first}")

        # `open`.
        away()
        ok = l.says([("will_open", 8)], l.word("open", 8))
        still = c.stage()
        front()
        say(ok and still == "locked" and hc.stage_is(c.ctl, "open", 1), f"`open` behind: it is locked until it comes to the front, and open then: {l.got}, {still}, {c.stage()}")
        away()
        ok = l.says([("no", 8)], l.word("open", 8))
        front()
        time.sleep(0.2)
        say(ok and c.stage() == "locked", f"the same `open` once more: refused, and it stays locked: {l.got}, {c.stage()}")
        away()
        ok = l.says([("will_open", 9), ("no", 9)], l.word("open", 9), l.word("open", 9))
        ok = ok and l.says([("locked", 9)], l.word("lock", 9)) and l.says([("no", 9)], l.word("open", 9))
        front()
        time.sleep(0.2)
        say(ok and c.stage() == "locked", f"`lock` takes it back, and it is not given again: {l.got}, {c.stage()}")
        away()
        ok = l.says([("will_open", 10)], l.word("open", 10))
        sleep()
        ok = ok and l.says([("no", 10)], l.word("open", 10))
        front()
        time.sleep(0.2)
        say(ok and c.stage() == "locked", f"a sleep too: {l.got}, {c.stage()}")
        away()
        ok = l.says([("will_open", 11)], l.word("open", 11))
        known = l.is_known()
        a.stop()
        a.start()
        ok = ok and known()
        front()
        time.sleep(0.2)
        say(ok and c.stage() == "locked", f"and the end of the connection: {c.stage()}")

        # The next lock is the person's own.
        ok = opens()
        hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        types()
        say(ok and hc.stage_is(c.ctl, "locked") and shows((2, None)), f"locked by the person: keys count at once: {c.seen()}")

        # A word that is not read yet as the password goes out. (The key's connection has had
        # an answer before: a new one is accepted first, and the word would be read by then.)
        clear()
        c.type(right)
        came = a.came
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.connect(c.ctl)
            s.sendall(b'{"cmd": "lock_state"}\n')
            assert s.makefile("rb").readline(), "no answer"
            c.comp.send_signal(signal.SIGSTOP)
            s.sendall(json.dumps({"cmd": "test_key", "code": hc.ENTER}).encode() + b"\n")
            a.say(say="get_ready", change=12)
            n = len(a.words)
            c.comp.send_signal(signal.SIGCONT)
            s.recv(1)
        say(hc.stage_is(c.ctl, "open") and l.words(n) == [("no", 12)] and a.came == came, f"a word that comes in the moment of a Return: it has its answer, and the password its own, on one connection: {c.stage()}, {l.words(n)}, {a.came - came}")
        hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        assert hc.stage_is(c.ctl, "locked"), f"it is not locked: {c.stage()}"

        # What is none of its words.
        known, came = l.is_known(), a.came
        a.say(say="unlock", change=13)
        say(hc.wait_for(lambda: a.came == came + 1, 5) and c.stage() == "locked", f"another word ends the connection, and does nothing: {c.stage()}")
        assert known(), "no other connection"

        # What could not be said is said on the next connection, as long as it is true.
        def later(*does):
            """What it says on the next, after `does` with none."""
            known, n = l.is_known(), len(a.words)
            a.stop()
            for do in does:
                do()
            a.start()
            ok = known()
            time.sleep(0.2)
            return l.words(n) if ok else None

        def is_seen():
            l.event("front")()
            assert hc.wait_for(lambda: l.lock()["shown"], 3, 0.01), "no frame"

        there, gone, asleep = later(away, is_seen), later(away, is_seen, away), later(is_seen, sleep)
        ok = there == [("people", None), ("setting_up", 12), ("shown", 12)] and gone == asleep == [("people", None)]
        say(ok, f"in front with no connection: that is said on the next, but not from behind another session, nor after a sleep: {there}, {gone}, {asleep}")

        away()
        c.comp.send_signal(signal.SIGSTOP)
        a.say(say="open", change=14)
        said = later(lambda: c.comp.send_signal(signal.SIGCONT))
        front()
        time.sleep(0.2)
        say(said == [("people", None)] and c.stage() == "locked", f"an `open` whose answer had no connection any more: it lapses, and is not answered on the next: {said}, {c.stage()}")

        # In front as the connection ends, with no `lock` on the next: an open desktop stays open, and leaving the
        # front locks it, however it was opened.
        def left(*does):
            """The lock after `does`, once the connection has ended, behind another session, and back; and who counts keys then."""
            did, known = all(do() is not False for do in does), l.is_known()
            a.stop()
            stages = [c.stage()]
            a.start()
            did = known() and did
            for goes in (away, front):
                goes()
                time.sleep(0.2)
                stages.append(c.stage())
            return [did, *stages, l.keys()]

        given = lambda op, change, answer, **more: lambda: l.says([(answer, change)], l.word(op, change, **more))
        ends = {"the word": left(away, given("open", 15, "will_open"), front, lambda: hc.stage_is(c.ctl, "open")), "the password": left(opens),
                "nothing, but picked": left(away, given("get_ready", 16, "drawn", picked=True), l.event("front"))}
        want = {how: [True, "locked" if "picked" in how else "open", "locked", "locked", "never"] for how in ends}
        say(ends == want, f"the connection ends in front: it is locked once another session was there, and nobody picked it, opened by {ends}")


def program(hc, renderer, target, rt, say):
    right, blue = "vexqjypzwkbm", (32, 64, 160)
    env = {"ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000))}
    with hc.lock_draws(renderer, target, rt, "wayland-between-draws", right, env) as (c, born):
        d, a = born(), c.accounts
        l = Line(hc, c.ctl, a)
        away, front = l.event("away"), l.front
        until = lambda pred, within=3: bool(hc.wait_for(lambda: pred(d.answers()), within, 0.02))
        is_blue = lambda: hc.close(hc.pixel(c.look(), 40, 40), blue)
        assert until(lambda t: t.get("stage") == "open"), f"its first state: {d.told()}"
        assert d.up() == "configured %d %d" % hc.SIZE, "its surface"
        a.stop()
        known = l.is_known()
        a.knows = 1
        a.start()
        assert known(), "the service does not hear of it"

        away()
        ok = until(lambda t: t.get("stage") == "locked" and t["rests"])
        say(ok and "field" in d.told(), f"behind another session it is told to rest: {d.told()}")
        n, told = len(a.words), d.told()["n"]
        a.say(say="get_ready", change=1, picked=True)
        ok = bool(hc.wait_for(lambda: d.told()["n"] > told, 3, 0.02))
        t = d.told()
        time.sleep(0.4)
        say(ok and not t["rests"] and t["stage"] == "locked" and len(a.words) == n, f"`get_ready`: it is told to draw anew, still behind, and `drawn` waits for that: {t}, {l.words(n)}")
        d.answers()
        say(hc.wait_for(lambda: l.words(n) == [("drawn", 1)], 1, 0.02), f"it has drawn, and `drawn` is said: {l.words(n)}")
        front()
        ok = hc.wait_for(lambda: l.words(n)[-1:] == [("shown", 1)], 2, 0.01)
        say(ok and is_blue(), f"the first frame has its picture: {l.words(n)}, {hc.pixel(c.look(), 40, 40)}")
        say(until(lambda t: t["field"]), f"and it is told that there is a field: {d.told()}")

        away()
        assert until(lambda t: t["rests"]), "no rest"
        n, since = len(a.words), time.monotonic()
        a.say(say="get_ready", change=2)
        ok = hc.wait_for(lambda: l.words(n) == [("drawn", 2)], LIMIT_S + 2, 0.02)
        took = time.monotonic() - since
        front()
        hc.wait_for(lambda: l.words(n)[-1:] == [("shown", 2)], 2, 0.01)
        rows = c.look()
        say(ok and took >= LIMIT_S and hc.padlock_seen(rows) and hc.beside_cover(rows) is None, f"it does not draw: `drawn` once its time is over ({took:.1f} s), and the cover comes to the front: {l.words(n)}")
        ok = until(lambda t: t["field"] is False)
        say(ok and hc.wait_for(is_blue, 2), f"it draws after all, and is seen; it is told that there is no field: {d.told()}")
        hc.press(c.ctl, hc.ESCAPE)
        say(until(lambda t: t["field"]), f"and of one after Escape: {d.told()}")

        away()
        assert until(lambda t: t["rests"]), "no rest"
        told = d.told()["n"]
        a.say(say="get_ready", change=3, picked=True)
        ok = hc.wait_for(lambda: d.told()["n"] > told and not d.told()["rests"], 3, 0.02)
        a.say(say="lock", change=3)
        # (Its answer has come too: the words after it are counted from here.)
        ok = ok and until(lambda t: t["rests"]) and hc.wait_for(lambda: l.words()[-1:] == [("locked", 3)], 2, 0.01)
        say(ok, f"the change is given up: it rests again: {d.told()}")

        told, n = d.told()["n"], len(a.words)
        a.say(say="get_ready", change=4, picked=True)
        ok = hc.wait_for(lambda: d.told()["n"] > told and not d.told()["rests"], 3, 0.02)
        known = l.is_known()
        a.stop()
        a.start()
        ok = ok and known()
        time.sleep(0.2)
        say(ok and l.words(n) == [("people", None)] and until(lambda t: t["rests"]), f"the connection ends before it has drawn: `drawn` is not said on the next, and it rests: {l.words(n)}")

        a.say(say="get_ready", change=5, picked=True)
        ok, since = until(lambda t: not t["rests"]) and hc.wait_for(lambda: l.words()[-1] == ("drawn", 5), 2, 0.01), time.monotonic()
        ok = until(lambda t: t["rests"], LIMIT_S + 2) and ok
        took = time.monotonic() - since
        front()
        say(ok and took > LIMIT_S - 0.2 and l.keys() == "never", f"it has drawn, and nobody is brought forward: it rests after a while ({took:.1f} s), and was not picked any more: {d.told()['rests']}, {l.keys()}")

        away()
        assert until(lambda t: t["rests"]), "no rest"
        a.say(say="get_ready", change=6, picked=True)
        assert until(lambda t: not t["rests"]) and hc.wait_for(lambda: l.words()[-1] == ("drawn", 6), 2, 0.01), f"it has not drawn: {l.words()[-2:]}"
        hc.press(c.ctl, hc.CAPS)
        ok = hc.wait_for(lambda: d.told()["caps"], 1, 0.01)
        front()
        waits = l.keys()
        say(ok and waits == "after the frame" and hc.wait_for(lambda: l.keys() == "take", 3, 0.02), f"it does not draw what it was told after that: keys count all the same, once the cover is seen: {waits}, {l.keys()}")
        hc.press(c.ctl, hc.CAPS)


def request(hc, renderer, target, rt, say):
    """The person asks for somebody else, on the program that draws the locked screen."""
    right, tom = "vexqjypzwkbm", "tomasz"
    env = {"ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000)), "ROUGE_COMPOSITOR_LOG": "trace"}
    with hc.lock_draws(renderer, target, rt, "wayland-between-asks", right, env) as (c, born):
        d, a = born(), c.accounts
        l = Line(hc, c.ctl, a)
        away, front, sleep = l.event("away"), l.front, l.event("sleep")
        until = lambda pred, within=3: bool(hc.wait_for(lambda: pred(d.answers()), within, 0.02))
        users = lambda since: [asks.get("user") for _, asks in a.words[since:] if asks["op"] == "change"]
        assert until(lambda t: t.get("stage") == "open"), f"its first state: {d.told()}"
        assert d.up() == "configured %d %d" % hc.SIZE, "its surface"
        assert hc.wait_for(c.can_lock, 5), "the service is not found"
        hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        assert until(lambda t: t.get("stage") == "locked"), f"it is not locked: {d.told()}"

        def click():
            assert hc.wait_for(lambda: d.answers() and c.program()["shown"] == 1, 3), f"it is not seen: {c.program()}"
            n = int(d.p("pointer").split()[3])
            for state in ("press", "release"):
                hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})
            assert hc.wait_for(lambda: int(d.p("pointer").split()[3]) == n + 2, 2), "a click on it"

        def asks(user=tom):
            """After a press on it. Whether the service has heard just that."""
            click()
            n = len(a.words)
            d.says({"choose": user})
            hc.wait_for(lambda: users(n), 3, 0.01)
            return users(n) == [user]

        def none_after(do):
            n = len(a.words)
            do()
            time.sleep(0.3)
            return not users(n)

        def restarts(**how):
            """The service anew: nothing is left of a change, whatever came of it."""
            a.stop()
            for of, is_so in how.items():
                setattr(a, of, is_so)
            known = l.is_known()
            a.start()
            assert known(), "the service does not hear of it"

        def pressed():
            click()
            d.says({"choose": tom})

        # Offered only where the service can do it, and only after a press.
        restarts(knows=1)
        ok = until(lambda t: t.get("others") is False)
        say(ok and none_after(pressed), f"the service does not say that it brings others forward: nothing is offered, nor asked for: {d.told()}, {l.words()}")
        restarts(others=True)
        ok = until(lambda t: t.get("others") is True)
        # (A press is good for a second, and until the next key.)
        time.sleep(1.2)
        say(ok and none_after(lambda: d.says({"choose": tom})), f"it does: it is offered, and with no press nothing is asked for: {d.told()}, {l.words()}")

        # Not begun.
        restarts()
        c.type("ve")
        assert until(lambda t: t["typed"] == 2), f"typed: {d.told()}"
        ok = asks()
        waits = until(lambda t: t["change"] and not t["field"] and t["typed"] == 0 and t["check"] == "ready")
        c.type("ve")
        time.sleep(0.2)
        t = d.answers()
        say(ok and waits and t["typed"] == 0, f"after a press the service is asked, once, by the sign-in name; what was typed goes, and no key counts: {l.words()}, {t}")
        a.say(step="changing", change=19)
        say(none_after(pressed), f"and not a second time meanwhile: {l.words()}")
        a.say(answer="back", change=19, reason="start")
        say(until(lambda t: not t["change"] and t["field"] and (t["check"], t["why"]) == ("cannot", "start")), f"given up by the service: the field is back, and says why: {d.told()}")
        ok = asks()
        a.say(answer="busy")
        say(ok and until(lambda t: not t["change"] and t["field"] and t["check"] == "wait" and t["why"] is None), f"another change runs: the sign to wait: {d.told()}")
        ok = asks()
        a.say(answer="unavailable", reason="memory")
        say(ok and until(lambda t: not t["change"] and t["field"] and (t["check"], t["why"]) == ("cannot", "memory")), f"it cannot be done, and why: {d.told()}")
        c.type("ve")
        say(until(lambda t: t["typed"] == 2 and (t["check"], t["why"]) == ("ready", None)), f"the next key is typed, and takes the sign with it: {d.told()}")
        n = len(a.words)
        click()
        d.says({"choose": None})
        hc.wait_for(lambda: users(n), 3, 0.01)
        say(a.words[n:] and a.words[-1][1] == {"op": "change"}, f"somebody else with no name: the sign-in screen: {a.words[n:]}")
        a.say(answer="busy")
        assert until(lambda t: not t["change"]), "it is not over"

        # During a check of the right password.
        a.takes = 1.0
        hc.press(c.ctl, hc.ESCAPE)
        c.type(right)
        n, came = len(a.asked), a.came
        hc.press(c.ctl, hc.ENTER)
        assert hc.wait_for(lambda: len(a.asked) > n, 3), "no check"
        m = len(a.words)
        ok = asks()
        time.sleep(1.2)
        a.takes = 0
        say(ok and a.came == came + 1 and [w[0] for w in l.words(m)] == ["people", "change"] and c.stage() == "locked",
            f"during a check of the right password: that is over and opens nothing, and the next connection asks for the change: {l.words(m)}, {c.stage()}")
        a.say(answer="busy")
        assert until(lambda t: not t["change"]), "it is not over"

        # Taken, and given up.
        came, n = a.came, d.told()["n"]
        ok, since = asks(), time.monotonic()
        a.say(step="changing", change=20)
        # (Its own: the last state told can still be that of the password's check before.)
        waits = until(lambda t: t["change"] and t["check"] == "wait")
        took = time.monotonic() - since
        checks = [t["check"] for t in d.lines() if t.get("n", 0) > n and t.get("change")]
        say(ok and waits and took > LIMIT_S / 2 - 0.1 and checks[0] == "ready" and checks[-1] == "wait", f"it is taken: only after a moment ({took:.1f} s) there is a sign to wait: {checks}")
        hc.press(c.ctl, hc.ESCAPE)
        over = until(lambda t: not t["change"] and t["field"] and t["check"] == "ready")
        say(ok and over and hc.wait_for(lambda: a.came == came + 1, 3), f"Escape: the connection ends, and the field is empty: {d.told()}, {a.came - came}")
        restarts()
        came, since = a.came, time.monotonic()
        ok = asks()
        over = until(lambda t: not t["change"] and (t["check"], t["why"]) == ("cannot", "error"), LIMIT_S + 2)
        say(ok and over and time.monotonic() - since > LIMIT_S - 0.2 and hc.wait_for(lambda: a.came == came + 1, 3), f"no answer in its time: the same, with a sign: {d.told()}, {a.came - came}")
        restarts()
        came = a.came
        ok = asks()
        away()
        over = until(lambda t: not t["change"], LIMIT_S + 2)
        say(ok and over and hc.wait_for(lambda: a.came == came + 1, 3), f"nor behind another session: the same: {d.told()}, {a.came - came}")
        front()
        restarts()
        came = a.came
        ok = asks()
        a.say(step="changing", change=21)
        time.sleep(0.1)
        sleep()
        over = until(lambda t: not t["change"] and t["check"] == "ready")
        say(ok and over and hc.wait_for(lambda: a.came == came + 1, 3) and c.stage() == "locked", f"a sleep: the same, with an empty field: {d.told()}, {a.came - came}")
        restarts()
        came = a.came
        ok = asks()
        a.say(step="changing", change=22)
        a.say(answer="done", change=21)
        over = until(lambda t: not t["change"] and (t["check"], t["why"]) == ("cannot", "error"))
        say(ok and over and hc.wait_for(lambda: a.came == came + 1, 5), f"another change's end is no answer: the connection ends, and the change with it: {d.told()}, {a.came - came}")
        restarts()

        # The other one comes forward.
        came = a.came
        ok = asks()
        a.say(step="changing", change=23)
        time.sleep(0.1)
        away()
        time.sleep(LIMIT_S + 0.3)
        still = d.told()["change"]
        a.say(answer="done", change=23)
        over = until(lambda t: not t["change"])
        ok = ok and still and over and a.came == came
        ok = l.says([("setting_up", 23), ("shown", 23)], front) and ok
        say(ok and until(lambda t: not t["field"] and t["check"] == "ready"), f"it goes on behind, without a limit, until the other's screen is there; back in front, nobody picked it: {l.got}, {d.told()}")
        ok = asks()
        a.say(step="changing", change=24)
        time.sleep(0.1)
        away()
        front()
        still = until(lambda t: t["change"] and not t["rests"])
        a.say(answer="back", change=24, reason="silent")
        over = until(lambda t: not t["change"] and not t["field"] and (t["check"], t["why"]) == ("cannot", "silent"))
        say(ok and still and over, f"brought back, as the other's desktop does not answer: it says why, and takes no key yet: {still}, {d.told()}")
        click()
        say(until(lambda t: t["field"] and t["check"] == "cannot"), f"until a press: {d.told()}")
        ok = asks()
        a.say(step="changing", change=25)
        time.sleep(0.1)
        away()
        a.say(answer="back", change=25, reason="error")
        over = until(lambda t: not t["change"] and t["rests"])
        front()
        say(ok and over and until(lambda t: not t["rests"] and not t["field"] and (t["check"], t["why"]) == ("ready", None)), f"given up while a third session is in front: back in front later, it says nothing of that: {d.told()}")
        came = a.came
        ok = asks()
        a.say(step="changing", change=23)
        # (Before its limit does the same.)
        over = until(lambda t: not t["change"] and (t["check"], t["why"]) == ("cannot", "error"), LIMIT_S / 2)
        say(ok and over and hc.wait_for(lambda: a.came == came + 1, 5), f"it is taken with a number of before: the connection ends, and the change with it: {d.told()}, {a.came - came}")
        restarts()

        # What was begun before a sleep, or before another session was in front.
        click()
        sleep()
        say(none_after(lambda: d.says({"choose": tom})), f"a press from before a sleep asks for nothing after it: {l.words()[-2:]}")
        click()
        d.says({"menu": "open"})
        assert hc.wait_for(lambda: c.program()["menu"], 2, 0.02), "no menu"
        away()
        # (At rest it is still seen as it comes back. Else that alone would close the menu.)
        assert until(lambda t: t["rests"]), "no rest"
        front()
        ok = l.keys() == "never" and not c.program()["menu"]
        hc.press(c.ctl, hc.ESCAPE)
        say(ok and l.keys() == "take", f"a menu from before another session was in front is closed, and the first Escape brings the field: {ok}, {l.keys()}")

        hc.press(c.ctl, hc.ESCAPE)
        c.type(right)
        hc.press(c.ctl, hc.ENTER)
        say(hc.stage_is(c.ctl, "open") and tom not in c.logged(), f"the password opens it, and with the log at its loudest the name is not in it: {c.stage()}")


def alone(hc, rows):
    """The lock's sign where there is no field: in its middle, and nothing around it."""
    (w, h), left, top = hc.FIELD, (len(rows[0]) // 4 - hc.FIELD[0]) // 2, len(rows) // 2 + hc.FIELD_DOWN
    light = lambda x, y: min(hc.pixel(rows, left + int(x), top + int(y))) > 150
    found = [name for name, (x, y) in hc.SIGNS.items() if light(x - (w - h) / 2, y)]
    return "+".join(found) or None if hc.field_seen(rows) is None else "a field"


def cover(hc, renderer, target, rt, say):
    """With no program that draws the locked screen: the sign under the field."""
    right = "vexqjypzwkbm"
    env = {"ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000))}
    TAB, middle = 15, (hc.SIZE[0] // 2, hc.SIZE[1] // 2 + hc.FIELD_DOWN + hc.FIELD[1] + 24 + 18)  # lock.rs OTHERS_DOWN, and half of OTHERS
    with hc.lock_with(renderer, target, rt, "wayland-between-cover", right, env) as c:
        a = c.accounts
        l = Line(hc, c.ctl, a)

        def restarts(**how):
            a.stop()
            for of, is_so in how.items():
                setattr(a, of, is_so)
            known = l.is_known()
            a.start()
            assert known(), "the service does not hear of it"

        def points(x, y):
            hc.told_to(c.ctl, {"cmd": "test_motion", "x": x, "y": y})

        def click(x, y):
            for state in ("press", "release"):
                hc.told_to(c.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})

        def sign():
            """None, `sign`, or `keys` where Return is for it."""
            points(1, 1)
            rows = c.look()
            at = lambda y: min(hc.pixel(rows, middle[0], middle[1] + y))
            if at(-5) < 150:
                return None
            return "keys" if at(-17) > 150 else "sign"

        def sign_is(want):
            return bool(hc.wait_for(lambda: sign() == want, 3, 0.03))

        def asked(*does):
            n = len(a.words)
            for do in does:
                do()
            hc.wait_for(lambda: len(a.words) > n, 0.5, 0.01)
            return [asks for _, asks in a.words[n:] if asks["op"] == "change"]

        def has_pointer(within):
            """Whether it is seen in that time, away from all that is drawn on the cover."""
            points(200, 100)

            def is_there():
                rows = c.look()
                return any(not hc.close(hc.pixel(rows, x, y), hc.COVER) for x in range(196, 216) for y in range(96, 120))

            return bool(hc.wait_for(is_there, within, 0.03))

        restarts(knows=1)
        hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        assert hc.stage_is(c.ctl, "locked") and c.shows((0, None)), f"it is not locked: {c.stage()}"
        nothing = asked(lambda: click(*middle), lambda: hc.press(c.ctl, TAB, hc.ENTER))
        say(sign_is(None) and not nothing and not has_pointer(0.5), f"a service that brings nobody else forward: no sign on the cover, no pointer, and nothing asks: {sign()}, {nothing}")
        restarts(others=True)
        there = sign_is("sign") and has_pointer(2) and hc.padlock_seen(c.look())
        say(there, f"one that does: a sign under the field, and the pointer: {sign()}, {has_pointer(0.5)}")
        l.event("away")(), l.front()
        bare = c.shows(None) and sign_is("sign")
        hc.press(c.ctl, hc.ESCAPE)
        say(bare and c.shows((0, None)) and sign_is("sign"), f"it has the same place where there is no field, as nobody picked this screen: {bare}, {c.seen()}, {sign()}")
        nothing = asked(lambda: click(200, 100), lambda: click(hc.SIZE[0] // 2, hc.SIZE[1] // 2), lambda: click(middle[0] - 30, middle[1]), lambda: click(middle[0], middle[1] - 30), lambda: hc.press(c.ctl, hc.ENTER))
        say(not nothing, f"a press beside it asks for nobody, nor does Return: {nothing}")
        c.type("ve")
        got = asked(lambda: click(*middle))
        gone, first = sign_is(None), alone(hc, c.look())
        a.say(step="changing", change=1)
        # (Within the limit of a change that nobody ends.)
        waits = hc.wait_for(lambda: alone(hc, c.look()) == "wait", LIMIT_S - 0.4, 0.03)
        say(got == [{"op": "change"}] and gone and first is None and waits, f"a press on it: the service is asked for the sign-in screen; the field is gone, and after a moment there is a sign to wait: {got}, {first}, {waits}")
        a.say(answer="back", change=1, reason="error")
        say(c.shows((0, "cannot")) and sign_is("sign"), f"it cannot be done: the field is back with its sign, empty: {c.seen()}, {sign()}")
        c.type("ve")
        hc.press(c.ctl, TAB)
        ok = sign_is("keys")
        got = asked(lambda: hc.press(c.ctl, hc.ENTER))
        say(ok and got == [{"op": "change"}], f"Tab and Return do it too: {got}")
        a.say(answer="busy")
        ok = c.shows((0, "wait"))
        hc.press(c.ctl, TAB)
        ok = sign_is("keys") and ok
        c.type(right)
        ok = sign_is("sign") and ok
        got = asked(lambda: hc.press(c.ctl, hc.ENTER))
        say(ok and not got and hc.stage_is(c.ctl, "open"), f"any other key is the password's again, and so is Return after it: {got}, {c.stage()}")


def greeter(hc, renderer, target, rt, say):
    ann, mei, tom = "annwyl", "meifang", "tomasz"
    everyone = [{"user": u, "name": u.title(), "state": "inactive", "unsaved": False} for u in (ann, mei, tom)]

    @contextlib.contextmanager
    def screen(name, limit=LIMIT_S, draws=False, **how):
        """A sign-in screen that starts in front, and its service. `draws`: with a program that draws it."""
        sock, args, listener = os.path.join(rt, name + ".accounts"), ("--no-shell-folders",), socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        if draws:
            folder, path = os.path.join(rt, name + ".shell.d"), os.path.join(rt, name + ".draws")
            os.mkdir(folder, 0o700)
            with open(os.path.join(folder, "draws.shell"), "w") as f:
                f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {path}\nlock = yes\n")
            listener.bind(path)
            listener.listen(4)
            args = ("--shell-folders", folder)
        a = hc.Accounts(sock, "right", everyone)
        a.knows, a.most, a.last = 1, 6, tom
        for of, is_so in how.items():
            setattr(a, of, is_so)
        env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock, "ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(limit * 1000)), "ROUGE_COMPOSITOR_LOG": "trace"}
        comp, ctl, _, log = hc.lock_start(renderer, target, rt, name, None, env, args)
        l = Line(hc, ctl, a)
        l.d = None
        l.picture = lambda: hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]
        l.seen = lambda: hc.field_seen(l.picture())
        l.shows = lambda want, within=3: bool(hc.wait_for(lambda: l.seen() == want, within, 0.03))
        l.logged = lambda: open(log.name, errors="replace").read()
        l.types = lambda text, *then: hc.press(ctl, *(hc.KEYS[k] for k in text), *then)
        try:
            if draws:
                l.d = hc.LockDrawer(listener, 10)
            yield a, l
        finally:
            if l.d:
                l.d.p.close()
            hc.stop(comp, log)
            a.stop()
            listener.close()

    def signs_in(a, l):
        """Whose password it is that is typed now."""
        n = len(a.tries)
        l.types("right", hc.ENTER)
        return a.tries[n].user if hc.wait_for(lambda: len(a.tries) > n, 3, 0.01) else None

    with screen("wayland-greeter-picked", greets={"say": "get_ready", "change": 1, "picked": True, "user": mei}) as (a, l):
        ok = l.shows((0, None))
        # (Its first frame may be on the screen before or after it has heard a number.)
        words = [w for w in l.words() if w[0] != "shown"]
        say(ok and words == [("people", None), ("drawn", 1)], f"the sign-in screen is told who was picked, right after its `people`: there is a field: {words}, {l.seen()}")
        who = signs_in(a, l)
        say(who == mei, f"and it is theirs, not of the one who signed in last: {who}")
        l.shows((0, None))
        l.types("ve")
        ok = l.shows((2, None)) and l.says([("drawn", 2)], l.word("get_ready", 2, picked=True, user=ann))
        ok = ok and l.shows((0, None))
        who = signs_in(a, l)
        say(ok and who == ann, f"another word: what was typed goes, and somebody else is chosen: {l.got}, {who}")
        say(l.says([("no", 2), ("locked", 2)], l.word("open", 2), l.word("lock", 2)) and l.lock()["stage"] == "locked", f"it has nothing to open: {l.got}")
        # One that waits for its connection, for the same person.
        n = len(a.tries)
        a.ready.clear()
        l.types("right", hc.ENTER)
        waits = l.shows((5, "wait"))
        ok = l.says([("drawn", 3)], l.word("get_ready", 3, picked=True, user=ann))
        a.ready.set()
        ok = l.shows((0, None)) and ok
        time.sleep(0.3)
        say(waits and ok and len(a.tries) == n, f"a sign-in that is not sent yet goes with what was typed: {l.got}, {l.seen()}, {len(a.tries) - n}")
        found = [n for n in (ann, mei, tom) if n in l.logged()]
        say(not found, f"with the log at its loudest no name is in it: {found}")

    # Somebody who is not in the list (yet).
    others = [everyone[0], everyone[2]]
    wait_s = 3
    with screen("wayland-greeter-absent", limit=wait_s, people=others, greets={"say": "get_ready", "change": 1, "picked": True, "user": mei}) as (a, l):
        assert hc.wait_for(lambda: ("drawn", 1) in l.words(), 5, 0.01), "no `drawn`"
        time.sleep(0.3)
        nobody = l.seen()
        l.types("ve")
        a.people = everyone
        ok = l.shows((0, None))
        who = signs_in(a, l)
        say(nobody is None and ok and who == mei, f"who was picked is not in the list: nobody is chosen, and no key counts, until they are: {nobody}, {who}")
        a.people = others
        ok = l.shows((0, None)) and l.says([("drawn", 2)], l.word("get_ready", 2, picked=True, user=ann)) and l.shows((0, None))
        ok = ok and l.says([("drawn", 3)], l.word("get_ready", 3, picked=True, user=mei)) and l.shows(None)
        ok = ok and l.says([("drawn", 4)], l.word("get_ready", 4, picked=True)) and l.shows((0, None))
        a.people = everyone
        time.sleep(0.3)
        who = signs_in(a, l)
        say(ok and who == tom, f"nor is another chosen in their place, and the next word ends it: then somebody is, as at the start: {l.got}, {who}")
        # One who does not come (T2472).
        lists = lambda: l.logged().count("the accounts: ")
        n, a.people = lists(), others
        ok = hc.wait_for(lambda: lists() > n, 3, 0.02) and l.says([("drawn", 5)], l.word("get_ready", 5, picked=True, user=mei))
        since = time.monotonic()
        time.sleep(0.5)
        l.types("ve")
        ok = ok and l.seen() is None and l.shows((0, None), wait_s + 2)
        took = time.monotonic() - since
        who = signs_in(a, l)
        say(ok and wait_s - 1 < took < wait_s + 1 and who == tom, f"who was picked does not come: the wait for them has an end, and somebody is chosen as at the start: {l.got}, {took:.1f} s, {who}")

    # With a program that draws it, and a limit longer than its own second.
    with screen("wayland-greeter-draws", limit=6, draws=True) as (a, l):
        d = l.d
        until = lambda pred, within=3: bool(hc.wait_for(lambda: pred(d.answers()), within, 0.02))
        is_its = lambda: hc.close(hc.pixel(l.picture(), 40, 40), (32, 64, 160))

        def presses(user):
            for state in ("press", "release"):
                hc.told_to(l.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})
            d.says({"choose": user})
            time.sleep(0.1)

        assert until(lambda t: t.get("people")) and d.up() == "configured %d %d" % hc.SIZE, f"it is told of nobody: {d.told()}"
        assert until(lambda t: is_its()), "it is not seen"
        assert hc.wait_for(lambda: l.words(), 5, 0.01), "no `people`"
        presses(ann)
        t = d.answers()
        say(l.keys() == "wait" and t.get("chosen") == tom, f"a press while it waits to hear who was picked chooses nobody: {l.keys()}, {t.get('chosen')}")
        n, since = len(a.words), time.monotonic()
        a.say(say="get_ready", change=1, picked=True, user=mei)
        ok = hc.wait_for(lambda: d.told().get("chosen") == mei, 2, 0.01)
        old, keys = is_its(), l.keys()
        l.types("ve")
        presses(ann)
        ok = ok and old and keys == l.keys() == "after the frame" and not l.words(n)
        say(ok, f"another is picked, and the program still shows the one before: no key counts, and no press: {old}, {keys}, {l.words(n)}")
        ok = hc.wait_for(lambda: l.words(n) == [("drawn", 1)] and l.keys() == "take", 3, 0.01)
        took = time.monotonic() - since
        is_cover = l.shows((0, None)) and not is_its()
        who = signs_in(a, l)
        say(ok and took > 0.9 and is_cover and who == mei, f"it does not draw: after {took:.1f} s the cover takes its place, and keys count, for the one who was picked: {l.words(n)}, {is_cover}, {who}")
        a.say(say="get_ready", change=2, picked=True, user=ann)
        ok = until(lambda t: (t.get("chosen"), t.get("field")) == (ann, True)) and hc.wait_for(is_its, 2, 0.02)
        say(ok and hc.wait_for(lambda: l.words(n)[-1:] == [("drawn", 2)] and l.keys() == "take", 1, 0.01), f"and once it draws they count: {d.told()}, {l.words(n)}, {l.keys()}")
        for ways in (("sleep",), ("away", "front")):
            n, since = d.told()["n"], time.monotonic()
            hc.press(l.ctl, hc.ESCAPE, hc.ESCAPE, hc.ESCAPE)
            is_aside = hc.wait_for(lambda: not is_its(), 2, 0.02)
            for way in ways:
                hc.told_to(l.ctl, {"cmd": "test_lock", "event": way})
            is_old = hc.wait_for(is_its, 0.3, 0.02)
            is_new = until(lambda t: t["n"] > n) and hc.wait_for(is_its, 2, 0.02)
            say(is_aside and is_new and not is_old, f"Escape three times puts it aside, and it has another chance after {ways[0]}, as this screen never opens, with a new picture: {is_aside}, {is_old}, {is_new}")
            hc.press(l.ctl, hc.ESCAPE)
            took = time.monotonic() - since
            time.sleep(0.1)
            say(until(lambda t: is_its(), 1) and took < 1.8, f"and one Escape after {ways[0]} puts nothing aside: {is_its()}, {took:.1f} s after the first (from 1.8 s on, the check itself was too slow)")

    # Its button for Return, as the meaning of that changes: the chosen one has a field, and then is signed in.
    picked = {"say": "get_ready", "change": 1, "picked": True, "user": mei}
    with screen("wayland-greeter-returns", limit=6, draws=True, others=True, greets=picked) as (a, l):
        d = l.d
        until = lambda pred, within=3: bool(hc.wait_for(lambda: pred(d.answers()), within, 0.02))
        button = lambda state: hc.told_to(l.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})
        changes = lambda: [asks for _, asks in a.words if asks["op"] == "change"]

        def lets_go():
            button("release")
            d.says({"submit": "now"})
            time.sleep(0.3)

        assert until(lambda t: t.get("people")) and d.up() == "configured %d %d" % hc.SIZE, f"it is told of nobody: {d.told()}"
        assert until(lambda t: (t["chosen"], t.get("field")) == (mei, True) and l.keys() == "take", 5), f"nobody can sign in: {d.told()}"
        l.types("ve")
        ok = until(lambda t: t["typed"] == 2)
        button("press")
        a.people = [{**p, "state": "active"} if p["user"] == mei else p for p in everyone]
        ok = until(lambda t: t["field"] is False) and ok
        lets_go()
        early = changes(), len(a.tries)
        button("press")
        lets_go()
        say(ok and early == ([], 0) and changes() == [{"op": "change", "user": mei}] and not a.tries,
            f"pressed for a password and let go as they are signed in, it does nothing; pressed then, it asks for their own locked screen: {early}, {changes()}, {len(a.tries)}")

    # A service that comes and goes.
    with screen("wayland-greeter-comes-and-goes") as (a, l):
        assert hc.wait_for(lambda: l.words(), 5, 0.01), "no `people`"
        since = time.monotonic()
        while l.keys() == "wait" and time.monotonic() - since < LIMIT_S * 3:
            known = l.is_known()
            a.stop()
            a.start()
            assert known(), "the service does not hear of it"
        say(l.keys() == "take", f"nobody says who was picked, on one connection after the other: keys count after the same time ({time.monotonic() - since:.1f} s): {l.keys()}")

    with screen("wayland-greeter-untold") as (a, l):
        assert hc.wait_for(lambda: l.words(), 5, 0.01), "no `people`"
        since = time.monotonic()
        l.types("ve")
        early = l.seen()
        ok = l.shows((0, None), LIMIT_S + 2)
        took = time.monotonic() - since
        l.types("ve")
        say(early is None and ok and took > LIMIT_S - 0.3 and l.shows((2, None)), f"nobody says who was picked: no field and no key until its time is over ({took:.1f} s): {early}, {l.seen()}")
        ok = l.says([("drawn", 1)], l.word("get_ready", 1))
        say(ok and l.shows(None), f"it is told after all, and nobody picked it: the field goes, and what was typed: {l.got}, {l.seen()}")
        hc.press(l.ctl, hc.ESCAPE)
        say(l.shows((0, None)), f"until Escape: {l.seen()}")

    signed_in = [{**p, "state": "active"} if p["user"] == mei else p for p in everyone]
    with screen("wayland-greeter-signed-in", people=signed_in, last=mei) as (a, l):
        ok = l.shows((0, None), LIMIT_S + 5)
        l.types("ve")
        say(ok and l.shows((2, None)), f"somebody who is signed in, and a service that brings nobody forward: there is a field, as before: {l.seen()}")
        a.stop()
        a.others = True
        known = l.is_known()
        a.start()
        ok = known() and l.shows(None)
        # (An arrow chooses only while nothing is typed.)
        hc.press(l.ctl, RIGHT)
        ok = l.shows((0, None)) and ok
        hc.press(l.ctl, LEFT)
        ok = l.shows(None) and ok
        n = len(a.words)
        l.types("ve", hc.ENTER)
        hc.wait_for(lambda: len(a.words) > n, 3, 0.01)
        asked = [asks for _, asks in a.words[n:]]
        ok = l.tells(step="changing", change=1) and ok
        time.sleep(0.2)
        first = alone(hc, l.picture())
        say(ok and asked == [{"op": "change", "user": mei}] and first is None and not a.tries, f"it does: no field for them, and Return asks for their own locked screen, with nothing in the field's place: {asked}, {first}, {len(a.tries)}")
        hc.press(l.ctl, RIGHT)
        l.types("ve")
        # (Within the limit of a change that nobody ends.)
        waits = hc.wait_for(lambda: alone(hc, l.picture()) == "wait", LIMIT_S - 0.4, 0.03)
        ok = l.tells(answer="back", change=1, reason="silent")
        cannot = hc.wait_for(lambda: alone(hc, l.picture()) == "cannot", 2, 0.03)
        say(ok and waits and cannot, f"no key counts meanwhile, after a moment there is a sign, and what came of it is seen, with no field: {waits}, {alone(hc, l.picture())}")

        def asks():
            """By Return. For whom."""
            n = len(a.words)
            hc.press(l.ctl, hc.ENTER)
            hc.wait_for(lambda: len(a.words) > n, 3, 0.01)
            return [asks.get("user") for _, asks in a.words[n:]]

        ok = asks() == [mei]
        a.say(answer="unavailable", reason="closing")
        waits = hc.wait_for(lambda: alone(hc, l.picture()) == "wait", 2, 0.03)
        a.people = [{**p, "state": "closing"} if p["user"] == mei else p for p in everyone]
        ok = l.shows((0, "wait")) and ok
        a.people = everyone
        say(ok and waits and l.shows((0, None)), f"they are being signed out: a sign to wait, until that is over: {waits}, {l.seen()}")

        # Escape, where the sign stands alone, for another than the first.
        a.people = [{**p, "state": "active"} if p["user"] != tom else p for p in everyone]
        ok = l.shows(None)
        hc.press(l.ctl, LEFT)
        ok = asks() == [ann] and ok
        a.say(answer="busy")
        waits = hc.wait_for(lambda: alone(hc, l.picture()) == "wait", 2, 0.03)
        hc.press(l.ctl, hc.ESCAPE)
        gone = hc.wait_for(lambda: alone(hc, l.picture()) is None, 1, 0.03)
        still = asks()
        a.say(answer="busy")
        waits = hc.wait_for(lambda: alone(hc, l.picture()) == "wait", 2, 0.03) and waits
        hc.press(l.ctl, hc.ESCAPE, hc.ESCAPE)
        first = asks()
        say(ok and waits and gone and still == [ann] and first == [mei], f"Escape takes a sign away that stands alone, and nothing else; the next one goes back to the first: {waits}, {gone}, {still}, {first}")
        a.say(answer="busy")
        a.people = signed_in
        hc.press(l.ctl, RIGHT)
        ok = l.shows((0, None))
        who = signs_in(a, l)
        say(ok and who == tom, f"and the next person has a field: {l.seen()}, {who}")

    # Any word but `active` asks for the password, with a service that brings people forward (T2507).
    with screen("wayland-greeter-open", people=signed_in, last=mei, others=True) as (a, l):
        ok, did = l.shows(None, LIMIT_S + 5), []
        for state in ("moon", "open"):
            a.people = signed_in
            ok = l.shows(None) and ok
            a.people = [{**p, "state": state} if p["user"] == mei else p for p in everyone]
            ok = l.shows((0, None)) and ok
            n = len(a.words), len(a.tries)
            hc.press(l.ctl, hc.ENTER)
            time.sleep(0.4)
            did += [asks for _, asks in a.words[n[0]:]] + a.tries[n[1]:]
        who = signs_in(a, l)
        say(ok and not did and who == mei, f"somebody whose folder is open with no desktop, or whose state is not known: a field, Return alone does nothing, and they sign in with the password: {l.seen()}, {did}, {who}")
