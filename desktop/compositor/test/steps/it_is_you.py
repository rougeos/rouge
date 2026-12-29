"""An app asks whether it is really the person (T2530, D475; administrator.rs). The question has the keys at once
only where a window of the asking app has them, by the sandbox that the window's program came through; else they
go on where they went until the person presses the question with the pointer.

The check is the account service, and also the program that draws the question: a green block. The lines are those
of test/reauthentication-lines.jsonl."""
import json
import os
import time

SECONDS = (30, 30)  # pixman and gles on a hosted runner, as the check prints them
LINES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "reauthentication-lines.jsonl")

# As the real program names it: with its app's id.
NAME = "com.rougeos.Lock.question"
GREEN, BLOCK = (32, 192, 64), (300, 80)
ON_IT = (100, 50)
APP = "com.example.Vault"
# Keys by where they are.
TYPED = "vexqj"


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-it-is-you")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2530)")
    with open(LINES, encoding="utf-8") as f:
        asks = {l["name"]: l["to_compositor"] for l in map(json.loads, f) if l.get("to_compositor", {}).get("say") == "ask"}
    right, secret = "vexqjypzwkbm", "kwzbmpyjqxev"
    # The base's line of an app that unlocks, asked by the app of this check's window.
    unlock = {**asks["ask-unlock"], "app": APP}
    with hc.lock_draws(renderer, target, rt, "wayland-it-is-you", right) as (c, born):
        q = Question(hc, c, born, say)
        q.service()
        q.program()
        boxes, probes = [], []

        def window(rgb, app=None, engine="org.flatpak", says=None):
            """A window, of the sandbox of `app` if it has one; `says`: what it calls itself."""
            env = c.cenv
            if app:
                boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, "wayland-it-is-you"), engine=engine, app=app, instance=str(len(boxes) + 1)))
                env = dict(env, WAYLAND_DISPLAY=boxes[-1].path)
            probe = hc.Probe(target, env)
            probes.append(probe)
            before = {w["id"] for w in q.windows()}
            probe(f"toplevel 200 150 {rgb}" + (f" app={says}" if says else ""))
            new = hc.wait_for(lambda: {w["id"] for w in q.windows()} - before, 5)
            assert new, "the window does not map"
            return Window(hc, c, q, probe, new.pop())

        try:
            other = Window(hc, c, q, c.win, q.windows()[0]["id"])
            mine = window("0000ff", APP)
            in_front(hc, c, q, say, unlock, mine, secret)
            behind(hc, c, q, say, unlock, mine, other, secret)
            typing_on(hc, c, q, say, unlock, other)
            whose(hc, c, q, say, asks, unlock, mine, window)
            with open(os.path.join(os.path.dirname(LINES), "administrator-lines.jsonl"), encoding="utf-8") as f:
                admin = next(l["to_compositor"] for l in map(json.loads, f) if l.get("to_compositor", {}).get("say") == "ask")
            replaced(hc, c, q, say, unlock, admin, mine, secret)
            locks(hc, c, q, say, unlock, mine, other, right, secret)
            not_whole(q, say, unlock)
            logged = c.logged()
            found = [n for n in ("Paul", secret[:6], secret[6:]) if n in logged]
            # (What an app is called is in other lines of the log: that of the sandbox that it came through.)
            found += [line for line in logged.splitlines() if "question" in line and APP in line]
            say(not found, f"neither a name, an app's id nor what was typed is in the log: {found}")
        finally:
            for p in probes:
                p.close()
            for b in boxes:
                b.close()


class Window:
    def __init__(self, hc, c, q, probe, i):
        self.hc, self.c, self.q, self.probe, self.id = hc, c, q, probe, i

    def keys(self):
        return int(self.probe("keys").split()[1])

    def focus(self):
        """The person clicks in it, where no other window is over it."""
        ws = self.q.windows()
        at = next(n for n, w in enumerate(ws) if w["id"] == self.id)
        w, over = ws[at], ws[at + 1:]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(5, w["width"], 10) for dy in range(5, w["height"], 10))
        x, y = next(p for p in points if not any(inside(o, *p) for o in over))
        self.hc.told_to(self.c.ctl, {"cmd": "test_click", "x": x, "y": y})
        ok = self.hc.wait_for(lambda: any(v["id"] == self.id and v["focused"] for v in self.q.windows()), 3)
        assert ok, f"window {self.id} is not focused: {self.q.windows()}"
        time.sleep(0.1)

    def has(self, *codes):
        """Whether it gets these keys."""
        n = self.keys()
        for code in codes:
            self.hc.press(self.c.ctl, code)
        return bool(self.hc.wait_for(lambda: self.keys() == n + len(codes), 2))


class Question:
    def __init__(self, hc, c, born, say):
        self.hc, self.c, self.born, self.accounts = hc, c, born, c.accounts
        self.numbers = iter(range(1, 1000))

    def windows(self):
        return self.hc.ask(self.c.ctl, {"cmd": "windows"})["windows"]

    def service(self):
        a = self.accounts
        a.stop()
        a.knows, a.others, a.speaker = 2, True, None
        a.start()
        assert self.hc.wait_for(lambda: a.speaker and self.c.can_lock(), 10), "the service is not found"

    def program(self):
        self.d = self.born()
        assert self.hc.wait_for(lambda: self.d.answers().get("stage"), 5, 0.02), "it is told nothing"
        self.d.up()
        self.d.p(f"layer {NAME} overlay 0 0 20c040 anchor=tlbr screen=0 argb")
        self.d.p(f"layer-unmap {NAME}")
        self.d.p("layer-map %s %d %d 20c040 argb" % (NAME, *BLOCK))

    def puts(self, **said):
        self.accounts.speaker.sendall(json.dumps(said, ensure_ascii=False).encode() + b"\n")

    def words(self):
        return [asks for _, asks in self.accounts.words if asks["op"] in ("asked", "confirm", "decline")]

    def says(self, *want, within=3):
        self.hc.wait_for(lambda: self.words()[-len(want):] == list(want), within, 0.01)
        time.sleep(0.05)
        return self.words()[-len(want):] == list(want)

    def told(self):
        return self.d.told().get("question") or {}

    def until(self, **want):
        is_so = lambda: self.d.answers() and all(self.told().get(k) == v for k, v in want.items())
        return bool(self.hc.wait_for(is_so, 3, 0.02))

    def state(self, what):
        return self.hc.ask(self.c.ctl, {"cmd": "lock_state"})["question"][what]

    def stands(self, ask):
        """One that is seen, and counts: its number."""
        n = next(self.numbers)
        self.puts(**{**ask, "question": n})
        # (First that it is told, then that it answers: only an answer after that says that it has drawn this one.)
        assert self.hc.wait_for(lambda: self.told().get("number") == str(n), 3, 0.01), f"question {n} is not told: {self.d.told()}, {self.words()[-2:]}"
        assert self.until(number=str(n)) and self.says({"op": "asked", "question": n}), f"question {n} is not shown: {self.told()}, {self.words()[-2:]}"
        assert self.hc.wait_for(lambda: self.state("counts"), 3, 0.02), "no key counts"
        return n

    def click(self):
        """On the block, which gets it."""
        had = lambda: int(self.d.p("pointer").split()[3])
        n = had()
        for state in ("press", "release"):
            self.hc.told_to(self.c.ctl, {"cmd": "test_button", "x": ON_IT[0], "y": ON_IT[1], "state": state})
        assert self.hc.wait_for(lambda: had() == n + 2, 2), f"a click on it: {n} to {had()}"

    def is_gone(self):
        return bool(self.hc.wait_for(lambda: self.d.answers() and not self.told() and not self.state("stands") and not self.state("input"), 3, 0.02))

    def ends(self, n, how="declined"):
        self.puts(say="ended", question=n, how=how)


def codes(hc, text):
    return [hc.KEYS[letter] for letter in text]


def in_front(hc, c, q, say, ask, mine, secret):
    a = c.accounts
    mine.focus()
    keys = mine.keys()
    n = q.stands(ask)
    want = {"what": "unlock", "app": {"id": APP, "sure": "catalogue"}, "keys": True, "thing": None, "people": [], "chosen": 0}
    got = {k: q.told().get(k) for k in want}
    say(got == want and q.state("keys"), f"the asking app is in front: the question has the keys at once, and the program is told who asks: {got}")
    c.type("vex")
    say(q.until(typed=3) and mine.keys() == keys, f"what is typed is the question's, and none of it the app's: {q.told().get('typed')}, {mine.keys() - keys}")
    hc.press(c.ctl, hc.ESCAPE)
    say(q.says({"op": "decline", "question": n, "why": "person"}) and q.is_gone() and mine.has(*codes(hc, "v")), f"Escape is no, and the app has the keys again: {q.words()[-1]}")
    q.ends(n)


def behind(hc, c, q, say, ask, mine, other, secret):
    a = c.accounts
    other.focus()
    n = q.stands(ask)
    had, kept = other.keys(), mine.keys()
    say(q.told().get("keys") is False and not q.state("keys") and q.state("input"), f"the asking app is not in front: the question stands, without the keys: {q.told().get('keys')}")
    say(q.until(caps=False, typed=0), f"and nothing of a key is told: {q.told()}")
    for code in (*codes(hc, TYPED), hc.ENTER, hc.ESCAPE):
        hc.press(c.ctl, code)
    ok = hc.wait_for(lambda: other.keys() == had + len(TYPED) + 2, 2)
    time.sleep(0.2)
    say(ok and mine.keys() == kept and q.until(typed=0) and len(q.words()) and q.words()[-1] == {"op": "asked", "question": n} and not a.approved,
        f"what is typed before a press goes to the window that had the keys, and none to the question: {other.keys() - had} of {len(TYPED) + 2}, typed {q.told().get('typed')}, {q.words()[-1]}")
    q.click()
    say(q.until(keys=True) and q.state("keys"), f"a press on it gives it the keys: {q.told().get('keys')}")
    had = other.keys()
    c.type(secret)
    say(q.until(typed=len(secret)) and other.keys() == had, f"and then what is typed is its own: {q.told().get('typed')}, {other.keys() - had}")
    hc.press(c.ctl, hc.ENTER)
    ok = q.until(check="checking") and hc.wait_for(lambda: a.approved, 2, 0.01)
    say(ok and a.approved == [({"op": "approve", "question": n, "by": 0, "length": len(secret)}, secret.encode())], f"Return sends the person's own password: {[l for l, _ in a.approved]}")
    q.puts(answer="wrong", question=n, seconds=0)
    say(q.until(check="wrong", typed=0) and q.state("stands"), f"a wrong one: it stands, and says so: {q.told()}")
    c.type(secret)
    hc.press(c.ctl, hc.ENTER)
    q.until(check="checking")
    q.puts(answer="right", question=n)
    say(q.says({"op": "confirm", "question": n}) and q.is_gone() and other.has(*codes(hc, "v")), f"right: it is confirmed, and the window has the keys again: {q.words()[-1]}")
    q.ends(n, "answered")

    # A press, and then no.
    n = q.stands(ask)
    q.click()
    q.until(keys=True)
    hc.press(c.ctl, hc.ESCAPE)
    say(q.says({"op": "decline", "question": n, "why": "person"}) and q.is_gone() and other.has(*codes(hc, "v")), f"after a press Escape is no: {q.words()[-1]}")
    q.ends(n)

    # Ended by the service without ever having the keys: nothing of the person's typing is lost.
    # (Its time is up; the app gives it up; a word that is not known here.)
    for how in ("time", "withdrawn", "asker"):
        n = q.stands(ask)
        had = other.keys()
        q.ends(n, how)
        gone = q.is_gone()
        say(gone and other.has(*codes(hc, TYPED)) and q.words()[-1] == {"op": "asked", "question": n}, f"one that never had the keys ends ({how}), with no word of it: what is typed on stays the window's: {other.keys() - had}")


def replaced(hc, c, q, say, ask, admin, mine, secret):
    """An administrator's question ends an app's: the service says that it has ended, then asks."""
    a = c.accounts
    part = secret[:6]
    mine.focus()
    n = q.stands(ask)
    # (All of it: a shorter text is found by chance in what a process has.)
    c.type(secret)
    q.until(typed=len(secret))
    q.ends(n, "behind")
    m = q.stands(admin)
    got = q.told().get("what"), q.told().get("typed"), not hc.found_in(c.comp.pid, secret)
    say(got == ("restart", 0, True), f"what was typed for the app's is gone before the administrator's takes a key: {got}")
    hc.press(c.ctl, hc.ESCAPE)
    q.says({"op": "decline", "question": m, "why": "person"})
    q.ends(m)

    # While the password of the app's is checked, with Return held down across the change.
    mine.focus()
    n = q.stands(ask)
    c.type(secret)
    q.until(typed=len(secret))
    sent = len(a.approved)
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.ENTER, "state": "press"})
    assert hc.wait_for(lambda: len(a.approved) > sent, 2, 0.01), "Return sends nothing"
    sent += 1
    q.ends(n, "behind")
    m = next(q.numbers)
    q.puts(**{**admin, "question": m})
    time.sleep(0.2)
    had = mine.keys()
    c.type("vex")
    time.sleep(0.1)
    got = q.d.answers() and not q.told(), q.words()[-1], mine.keys() - had
    say(got == (True, {"op": "asked", "question": n}, 0), f"the administrator's is not declined while that answer is still to come, and shows nothing yet; what is typed is nobody's: {got}")
    q.puts(answer="right", question=n)
    shown = hc.wait_for(lambda: q.told().get("number") == str(m), 3, 0.01) and q.until(number=str(m)) and q.says({"op": "asked", "question": m})
    say(shown and hc.wait_for(lambda: q.state("counts"), 3, 0.02), f"then it is shown, and the yes for the app's is no yes: {q.words()[-2:]}")
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.ENTER, "state": "release"})
    time.sleep(0.2)
    say(len(a.approved) == sent and q.until(typed=0) and q.state("stands"), f"Return let go sends nothing, and its field has nothing: {len(a.approved) - sent}, {q.told().get('typed')}")
    c.type(part)
    hc.press(c.ctl, hc.ENTER)
    ok = hc.wait_for(lambda: len(a.approved) > sent, 2, 0.01)
    say(ok and a.approved[-1] == ({"op": "approve", "question": m, "by": 0, "length": len(part)}, part.encode()), f"and what goes for it is what was typed for it: {a.approved[-1][0]}")
    q.puts(answer="right", question=m)
    say(q.says({"op": "confirm", "question": m}) and q.is_gone(), f"which is its yes: {q.words()[-1]}")
    q.ends(m, "answered")


def typing_on(hc, c, q, say, ask, other):
    """The person types in another window as it comes: none of those keys is its."""
    other.focus()
    n = next(q.numbers)
    had, sent = other.keys(), 0
    q.puts(**{**ask, "question": n})
    began = time.monotonic()
    # Over its first picture, and the half second after it.
    while time.monotonic() - began < 1.5:
        hc.press(c.ctl, hc.KEYS["v"])
        sent += 1
        q.d.answers()
        time.sleep(0.02)
    ok = hc.wait_for(lambda: other.keys() == had + sent, 3)
    say(ok and q.until(number=str(n), typed=0) and q.state("counts") and not q.state("keys"), f"a question that comes while the person types elsewhere takes none of the keys: {other.keys() - had} of {sent}, typed {q.told().get('typed')}")
    q.click()
    q.until(keys=True)
    hc.press(c.ctl, hc.ESCAPE)
    q.says({"op": "decline", "question": n, "why": "person"})
    q.ends(n)


def whose(hc, c, q, say, asks, ask, mine, window):

    def without_keys(line, front, what):
        front.focus()
        n = q.stands(line)
        had = front.keys()
        got = q.told().get("keys"), front.has(*codes(hc, "v")), q.told().get("typed")
        say(got == (False, True, 0), f"{what}: no keys before a press: {got}")
        q.click()
        q.until(keys=True)
        hc.press(c.ctl, hc.ESCAPE)
        q.says({"op": "decline", "question": n, "why": "person"})
        q.ends(n)

    claims = window("ff8000", says=APP)
    without_keys(ask, claims, "a window that only says that it is the asking app's")
    stranger = window("ff00ff", app="com.example.Stranger", says=APP)
    without_keys(ask, stranger, "another app's sandbox")
    foreign = window("00ffff", app=APP, engine="org.other")
    without_keys(ask, foreign, "a sandbox of another kind with the app's id")
    without_keys(asks["ask-a-program-outside-a-sandbox"], mine, "a program outside a sandbox asks")
    # (Nothing names it, so no window is its own, also not one of an app that the line has all the same.)
    without_keys({**asks["ask-a-program-outside-a-sandbox"], "app": APP}, mine, "one that nothing names, whatever its line says")

    mine.focus()
    for name, what, app in [("ask-a-what-that-is-not-known", "else", {"id": "com.onepassword.OnePassword", "sure": "catalogue"}),
                            ("ask-an-app-that-only-says-its-name", "reauthenticate", {"id": "org.example.Vault", "sure": "appSays"}),
                            ("ask-a-program-outside-a-sandbox", "reauthenticate", {"id": None, "sure": "notKnown"}),
                            ("ask-ssh-agent", "sshAgent", {"id": "com.onepassword.OnePassword", "sure": "catalogue"}),
                            ("ask-command-line", "commandLine", {"id": "com.onepassword.OnePassword", "sure": "catalogue"})]:
        said = len(q.words())
        n = q.stands(asks[name])
        got = q.told().get("what"), q.told().get("app")
        say(got == (what, app) and q.words()[said:] == [{"op": "asked", "question": n}], f"{name}: it is shown and not declined, as {what}: {got}")
        q.click()
        q.until(keys=True)
        hc.press(c.ctl, hc.ESCAPE)
        q.says({"op": "decline", "question": n, "why": "person"})
        q.ends(n)


def locks(hc, c, q, say, ask, mine, other, right, secret):
    key = lambda: hc.press(c.ctl, hc.KEYS["q"], hc.KEYS["a"], held=(hc.CONTROL, hc.SUPER))

    def opens():
        hc.press(c.ctl, hc.ESCAPE)
        c.type(right)
        hc.press(c.ctl, hc.ENTER)
        return bool(hc.wait_for(lambda: q.d.answers().get("stage") == "open", 5, 0.02))

    for front, what, has_keys in [(mine, "with the keys", True), (other, "without the keys", False)]:
        front.focus()
        n = q.stands(ask)
        if has_keys:
            c.type(secret)
            q.until(typed=len(secret))
        key()
        ok = q.says({"op": "decline", "question": n, "why": "locked"})
        locked = bool(hc.wait_for(lambda: q.d.answers().get("stage") == "locked", 5, 0.02))
        got = ok, locked, not q.told(), q.d.told().get("typed"), not hc.found_in(c.comp.pid, secret)
        say(got == (True, True, True, 0, True), f"the screen locks over one {what}: it goes, and nothing typed is the lock's: {got}")
        q.ends(n, "locked")
        say(opens() and q.is_gone() and front.has(*codes(hc, "v")), f"and the lock's own password opens it, with the window as it was ({what}): {c.stage()}")


def not_whole(q, say, ask):
    for what, line in [("no app", {k: v for k, v in ask.items() if k != "app"}), ("somebody else's password", {**ask, "by": [{**ask["by"][0], "own": False}]})]:
        n = next(q.numbers)
        q.puts(**{**line, "question": n})
        # (The program answers that it has drawn, so that one that was taken would be said to be shown: a
        # question that nobody draws is declined with the same word after 1.5 s, which is why this has 1 s.)
        want = {"op": "decline", "question": n, "why": "cannot"}
        ok = q.hc.wait_for(lambda: q.d.answers() and q.words()[-1:] == [want], 1, 0.01)
        say(ok, f"one with {what} is declined at once: {q.words()[-1]}")
        q.ends(n, "not_shown")
