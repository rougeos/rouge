"""What a compositor says to the account service, and hears, as one person's screen gives way to
another's (T2315; between.rs, docs/proposals/between-people-line.md). The service is the check's own.
There is one compositor here, and `test_lock` sends it behind another session and brings it back.

First a person's session, then the same with a program that draws its locked screen, then the sign-in
screen."""
import contextlib
import os
import time

SECONDS = (45, 0)
LIMIT_S = 1.5  # in the place of every limit


def step(hc, renderer, target, work):
    # (It draws the lock's field and nothing of its own: lock_password looks at that with both.)
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-between-people")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2315)")
    person(hc, renderer, target, rt, say)
    program(hc, renderer, target, rt, say)
    greeter(hc, renderer, target, rt, say)


class Line:
    """The compositor's side of the connection, as the service has it, and its lock."""

    def __init__(self, hc, ctl, accounts):
        self.hc, self.ctl, self.a = hc, ctl, accounts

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

    def event(self, name):
        return lambda: self.hc.told_to(self.ctl, {"cmd": "test_lock", "event": name})

    def lock(self):
        return self.hc.lock_state(self.ctl)

    def keys(self):
        return self.hc.ask(self.ctl, {"cmd": "lock_state"})["between"]["keys"]

    def is_known(self, within=8):
        """The service has it on a connection, from which it has heard `people`."""
        n = len([w for w in self.words() if w[0] == "people"])
        return lambda: bool(self.hc.wait_for(lambda: len([w for w in self.words() if w[0] == "people"]) > n, within, 0.02))


def person(hc, renderer, target, rt, say):
    right = "vexqjypzwkbm"
    env = {"ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000))}
    with hc.lock_with(renderer, target, rt, "wayland-between", right, env) as c:
        a = c.accounts
        l = Line(hc, c.ctl, a)
        away, front, sleep = (l.event(e) for e in ("away", "front", "sleep"))
        shows = c.shows
        types = lambda text="ve": c.type(text)
        clear = lambda: hc.press(c.ctl, hc.ESCAPE)

        def opens():
            """By the password."""
            clear()
            c.type(right)
            hc.press(c.ctl, hc.ENTER)
            assert hc.stage_is(c.ctl, "open"), f"the password does not open it: {c.stage()}, {c.seen()}"

        # A service of today.
        assert hc.wait_for(c.can_lock, 5), "the service is not found"
        away(), front()
        types()
        say(shows((2, None)) and not a.words and l.keys() == "take", f"a service that does not say that it knows the words: it is told none, and a screen that comes back takes keys: {c.seen()}, {l.words()}")
        a.conns[0].sendall(b'{"say":"lock","change":1}\n')
        say(hc.wait_for(lambda: a.came == 2, 5), f"and a word from it ends the connection: {a.came}")
        assert hc.wait_for(c.can_lock, 5), "no other connection"
        opens()

        # One that knows them, after a start of its own.
        a.stop()
        a.knows = 1
        known, began = l.is_known(), time.monotonic()
        a.start()
        ok = known()
        first = a.words[0][1] if a.words else None
        say(ok and first == {"op": "people", "version": 1, "shown": True}, f"it says `people` first, and that it is in front with a frame: {first}, after {time.monotonic() - began:.1f} s")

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
        ok = l.says([("people", None), ("locked", 3)], l.word("lock", 3))
        time.sleep(1.2)
        a.takes = 0
        say(ok and a.came == came + 1 and c.stage() == "locked", f"`lock` during a check of the right password: that is over and opens nothing, and `locked` comes on the next connection: {l.got}, {c.stage()}")

        # Behind, and brought forward.
        away()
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
        assert shows(None), "a field"
        for state in ("press", "release"):
            hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})
        say(shows((0, None)), f"or a press: {c.seen()}")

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
        opens()
        hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        types()
        say(hc.stage_is(c.ctl, "locked") and shows((2, None)), f"locked by the person: keys count at once: {c.seen()}")

        # What is none of its words.
        came = a.came
        a.say(say="unlock", change=12)
        say(hc.wait_for(lambda: a.came == came + 1, 5) and c.stage() == "locked", f"another word ends the connection, and does nothing: {c.stage()}")


def program(hc, renderer, target, rt, say):
    right, blue = "vexqjypzwkbm", (32, 64, 160)
    env = {"ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000))}
    with hc.lock_draws(renderer, target, rt, "wayland-between-draws", right, env) as (c, born):
        d, a = born(), c.accounts
        l = Line(hc, c.ctl, a)
        away, front = (l.event(e) for e in ("away", "front"))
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
        ok = hc.wait_for(lambda: l.words(n)[-1] == ("shown", 1), 2, 0.01)
        say(ok and is_blue(), f"the first frame has its picture: {l.words(n)}, {hc.pixel(c.look(), 40, 40)}")
        say(until(lambda t: t["field"]), f"and it is told that there is a field: {d.told()}")

        away()
        assert until(lambda t: t["rests"]), "no rest"
        n, since = len(a.words), time.monotonic()
        a.say(say="get_ready", change=2)
        ok = hc.wait_for(lambda: l.words(n) == [("drawn", 2)], LIMIT_S + 2, 0.02)
        took = time.monotonic() - since
        front()
        hc.wait_for(lambda: l.words(n)[-1] == ("shown", 2), 2, 0.01)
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
        say(ok and until(lambda t: t["rests"]), f"the change is given up: it rests again: {d.told()}")


def greeter(hc, renderer, target, rt, say):
    ann, mei, tom = "annwyl", "meifang", "tomasz"
    everyone = [{"user": u, "name": u.title(), "state": "inactive", "unsaved": False} for u in (ann, mei, tom)]

    @contextlib.contextmanager
    def screen(name, **how):
        """A sign-in screen that starts in front, and its service."""
        sock = os.path.join(rt, name + ".accounts")
        a = hc.Accounts(sock, "right", everyone)
        a.knows, a.most, a.last = 1, 6, tom
        for of, is_so in how.items():
            setattr(a, of, is_so)
        env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock, "ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000)), "ROUGE_COMPOSITOR_LOG": "trace"}
        comp, ctl, _, log = hc.lock_start(renderer, target, rt, name, None, env)
        l = Line(hc, ctl, a)
        l.picture = lambda: hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]
        l.seen = lambda: hc.field_seen(l.picture())
        l.shows = lambda want, within=3: bool(hc.wait_for(lambda: l.seen() == want, within, 0.03))
        l.logged = lambda: open(log.name, errors="replace").read()
        l.types = lambda text, *then: hc.press(ctl, *(hc.KEYS[k] for k in text), *then)
        try:
            yield a, l
        finally:
            hc.stop(comp, log)
            a.stop()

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
        found = [n for n in (ann, mei, tom) if n in l.logged()]
        say(not found, f"with the log at its loudest no name is in it: {found}")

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
