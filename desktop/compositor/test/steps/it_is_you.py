"""An app asks whether it is really the person (T2530, D475; administrator.rs). The question has the keys at once
only where a window of the asking app has them, by the sandbox that the window's program came through; else they
go on where they went until the person presses the question with the pointer.

The check is the account service, and also the program that draws the question: a green block. The lines are those
of test/reauthentication-lines.jsonl."""
import json
import os
import re
import socket
import time

SECONDS = (142, 153)  # pixman and gles on a hosted runner, as the check prints them
LINES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "reauthentication-lines.jsonl")

# As the real program names it: with its app's id.
NAME = "com.rougeos.Lock.question"
GREEN, BLOCK = (32, 192, 64), (300, 80)
ON_IT = (100, 50)
CAPS, SHIFT, SUPER_TAB, KEY_M, KEY_H = 58, 42, 15, 50, 35
SPACE, LEFT, RIGHT, F3, F4, ALT, KEY_N, TAB = 57, 105, 106, 61, 62, 56, 49, 15
# Where no card is, and nothing else of the desktop's.
BESIDE = (700, 500)
PANEL = "org.rouge.Shell.launcher"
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
    config = os.path.join(rt, "config")
    os.mkdir(config, 0o700)
    # A piece with what the desktop's keys open: the launcher, the dock and the banners.
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(1)
    probe_client = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    pieces = {"desk": f"command = {probe_client} --connect {path}\nfeed = yes\nlauncher = {PANEL}\ndock = dock\nbanners = banners\n"}
    env = {"ROUGE_SHORTCUT_KEY_FOLDER": config, "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::popup_grab=debug"}
    with listener, hc.lock_draws(renderer, target, rt, "wayland-it-is-you", right, env, pieces=pieces) as (c, born):
        desk = hc.ShellProbe(listener)
        q = Question(hc, c, born, say)
        q.service()
        q.program()
        boxes, probes = [], []

        def window(rgb, app=None, engine="org.flatpak", says=None, size="200 150"):
            """A window, of the sandbox of `app` if it has one; `says`: what it calls itself."""
            env = c.cenv
            if app:
                boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, "wayland-it-is-you"), engine=engine, app=app, instance=str(len(boxes) + 1)))
                env = dict(env, WAYLAND_DISPLAY=boxes[-1].path)
            probe = hc.Probe(target, env)
            probes.append(probe)
            before = {w["id"] for w in q.windows()}
            probe(f"toplevel {size} {rgb}" + (f" app={says}" if says else ""))
            new = hc.wait_for(lambda: {w["id"] for w in q.windows()} - before, 5)
            assert new, "the window does not map"
            return Window(hc, c, q, probe, new.pop())

        try:
            other = Window(hc, c, q, c.win, q.windows()[0]["id"])
            mine = window("0000ff", APP)
            in_front(hc, c, q, say, unlock, mine, secret)
            mid_word(hc, c, q, say, unlock, window, secret)
            behind(hc, c, q, say, unlock, mine, other, secret)
            typing_on(hc, c, q, say, unlock, other)
            whose(hc, c, q, say, asks, unlock, mine, window)
            with open(os.path.join(os.path.dirname(LINES), "administrator-lines.jsonl"), encoding="utf-8") as f:
                admin = next(l["to_compositor"] for l in map(json.loads, f) if l.get("to_compositor", {}).get("say") == "ask")
            replaced(hc, c, q, say, unlock, admin, mine, secret)
            locks(hc, c, q, say, unlock, mine, other, right, secret)
            paused(hc, c, q, say, unlock, mine, secret)
            held_modifier(hc, c, q, say, unlock, mine)
            shortcuts(hc, c, q, say, unlock, other)
            missed(hc, c, q, say, unlock, window)
            early(hc, c, q, say, unlock, window)
            elsewhere(hc, c, q, say, unlock, window)
            under_a_surface(hc, c, q, say, unlock, window)
            menus(hc, c, q, say, unlock, window)
            second_card(hc, c, q, say, unlock, window)
            just_before(hc, c, q, say, unlock, window)
            reaching_nothing(hc, c, q, say, unlock, window)
            held_across(hc, c, q, say, unlock, window)
            chords(hc, c, q, say, unlock, window, desk, config)
            banner(hc, c, q, say, unlock, window, desk)
            held_in_launcher(hc, c, q, say, unlock, window, desk)
            goes(hc, c, q, say, unlock, window)
            not_whole(q, say, unlock)
            nobody(hc, c, q, say, unlock, window, [c.win, *probes])
            logged = c.logged()
            found = [n for n in ("Paul", secret[:6], secret[6:]) if n in logged]
            # (What an app is called is in other lines of the log: that of the sandbox that it came through.)
            found += [line for line in logged.splitlines() if "question" in line and APP in line]
            say(not found, f"neither a name, an app's id nor what was typed is in the log: {found}")
        finally:
            desk.close()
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
        # (Past the moment in which a press where a card has just been is nobody's.)
        time.sleep(1.1)
        ws = self.q.windows()
        at = next(n for n, w in enumerate(ws) if w["id"] == self.id)
        w, over = ws[at], [o for o in ws[at + 1:] if o["mapped"]]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(5, w["width"], 10) for dy in range(5, w["height"], 10))
        x, y = next((p for p in points if not any(inside(o, *p) for o in over)), (None, None))
        assert x is not None, f"nothing of window {self.id} is free to click: {ws}"
        self.hc.told_to(self.c.ctl, {"cmd": "test_click", "x": x, "y": y})
        ok = self.hc.wait_for(lambda: any(v["id"] == self.id and v["focused"] for v in self.q.windows()), 3)
        assert ok, f"window {self.id} is not focused: {self.q.windows()}"
        time.sleep(0.1)

    def mods(self):
        return int(self.probe("mods").split()[1])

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

    seen = 0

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

    def surface(self, screen):
        """The program's surface for a question, on that screen."""
        self.d.p(f"layer-destroy {NAME}")
        self.d.p(f"layer {NAME} overlay 0 0 20c040 anchor=tlbr screen={screen} argb")
        self.d.p(f"layer-unmap {NAME}")
        self.d.p("layer-map %s %d %d 20c040 argb" % (NAME, *BLOCK))

    def button(self, at, **how):
        """A press and its release there, whoever gets them."""
        for state in ("press", "release"):
            self.hc.told_to(self.c.ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state, **how})

    def puts(self, **said):
        self.accounts.speaker.sendall(json.dumps(said, ensure_ascii=False).encode() + b"\n")

    def words(self):
        return [asks for _, asks in self.accounts.words if asks["op"] in ("asked", "confirm", "decline")]

    def says(self, *want, within=3):
        """Whether these, and nothing beside them, are what is said since the last time."""
        self.hc.wait_for(lambda: self.words()[self.seen:] == list(want), within, 0.01)
        time.sleep(0.05)
        got = self.words()[self.seen:]
        self.seen += len(got)
        return got == list(want)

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
        # (A card that has the keys by itself waits for a pause in them too.)
        assert self.hc.wait_for(lambda: self.state("types"), 3, 0.02), "no key counts"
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


def with_a_dialog(hc, q, window, rgb, app=None, size="400 300"):
    """A window with a dialog of it over it, and the keyboard in the window: it is not the one on top, so who
    goes back to it is told apart from who goes to the top."""
    under = window(rgb, app, size=size)
    before = {w["id"] for w in q.windows()}
    under.probe("d open over 80 60 aa5533 over=main")
    new = hc.wait_for(lambda: {w["id"] for w in q.windows()} - before, 5)
    assert new, "the dialog does not map"
    under.dialog = new.pop()
    under.focus()
    top = [w["id"] for w in q.windows() if w["mapped"]][-1]
    assert top == under.dialog, f"the dialog is not on top: {q.windows()}"
    return under


def closes(hc, q, w):
    """Its app ends, with all of its windows: what follows counts on none of them."""
    w.probe.close()
    left = {w.id, getattr(w, "dialog", w.id)}
    assert hc.wait_for(lambda: not left & {o["id"] for o in q.windows()}, 3), f"they are still there: {q.windows()}"


def codes(hc, text):
    return [hc.KEYS[letter] for letter in text]


def in_front(hc, c, q, say, ask, mine, secret):
    a = c.accounts
    mine.focus()
    keys = mine.keys()
    n = q.stands(ask)
    # (The base's line says `catalogue` and brings no name: it is drawn as one that only the app names.)
    want = {"what": "unlock", "app": {"id": APP, "sure": "appSays", "name": None}, "keys": True, "thing": None, "people": [], "chosen": 0}
    got = {k: q.told().get(k) for k in want}
    say(got == want and q.state("keys"), f"the asking app is in front: the question has the keys at once, and the program is told who asks: {got}")
    c.type("vex")
    say(q.until(typed=3) and mine.keys() == keys, f"what is typed is the question's, and none of it the app's: {q.told().get('typed')}, {mine.keys() - keys}")
    hc.press(c.ctl, hc.ESCAPE)
    say(q.says({"op": "decline", "question": n, "why": "person"}) and q.is_gone() and mine.has(*codes(hc, "v")), f"Escape is no, and the app has the keys again: {q.words()[-1]}")
    q.ends(n)


def mid_word(hc, c, q, say, ask, window, secret):
    """A card that has the keys by itself comes while the person types in the asking app: the rest of the word is
    nobody's, until a pause or a press."""
    a = c.accounts
    app = window("808000", APP)
    app.focus()
    for how in ("a pause", "a press"):
        sent = len(a.approved)
        n = next(q.numbers)
        hc.press(c.ctl, hc.KEYS["v"])
        q.puts(**{**ask, "question": n})
        began = time.monotonic()
        # Over its first picture and the half second after it, and on.
        while time.monotonic() - began < 1.6:
            hc.press(c.ctl, hc.KEYS["v"])
            q.d.answers()
            time.sleep(0.05)
        hc.press(c.ctl, hc.ENTER)
        time.sleep(0.1)
        got = q.until(number=str(n), typed=0), q.state("keys") and q.state("counts"), len(a.approved) - sent, q.state("stands")
        say(got == (True, True, 0, True), f"what is typed on as a card takes the keys by itself is not in its field, and its Return sends nothing: {got}, {q.told().get('typed')}")
        if how == "a pause":
            time.sleep(0.9)
        else:
            while time.monotonic() - began < 2.4:
                hc.press(c.ctl, hc.KEYS["v"])
                time.sleep(0.05)
            q.click()
        c.type("vex")
        say(q.until(typed=3), f"after {how} what is typed is its own: {q.told().get('typed')}")
        hc.press(c.ctl, hc.ESCAPE)
        q.says({"op": "asked", "question": n}, {"op": "decline", "question": n, "why": "person"})
        q.ends(n)
        q.is_gone()
    closes(hc, q, app)


def behind(hc, c, q, say, ask, mine, other, secret):
    a = c.accounts
    other.focus()
    n = q.stands(ask)
    say(q.told().get("keys") is False and not q.state("keys") and q.state("input"), f"the asking app is not in front: the question stands, without the keys: {q.told().get('keys')}")
    hc.press(c.ctl, CAPS)
    had, kept = other.keys(), mine.keys()
    for code in (*codes(hc, TYPED), hc.ENTER, hc.ESCAPE):
        hc.press(c.ctl, code)
    ok = hc.wait_for(lambda: other.keys() == had + len(TYPED) + 2, 2)
    time.sleep(0.2)
    say(ok and mine.keys() == kept and q.until(typed=0) and len(q.words()) and q.words()[-1] == {"op": "asked", "question": n} and not a.approved,
        f"what is typed before a press goes to the window that had the keys, and none to the question: {other.keys() - had} of {len(TYPED) + 2}, typed {q.told().get('typed')}, {q.words()[-1]}")
    say(q.until(caps=False, typed=0), f"and nothing of a key is told, with Caps Lock on: {q.told()}")
    hc.press(c.ctl, CAPS)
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
    assert q.until(typed=len(secret)), f"what is typed is not in the app's field: {q.told()}"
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
    assert q.until(typed=len(secret)), f"what is typed is not in the app's field: {q.told()}"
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
    # Past the pause of 0.7 s it is the window's, though the answer is still to come.
    time.sleep(0.9)
    say(mine.has(*codes(hc, "v")) and not q.told(), f"after a pause in the keys they are the window's while it waits: {q.told()}")
    q.puts(answer="right", question=n)
    shown = hc.wait_for(lambda: q.told().get("number") == str(m), 3, 0.01) and q.until(number=str(m)) and q.says({"op": "asked", "question": m})
    say(shown and hc.wait_for(lambda: q.state("types"), 3, 0.02), f"then it is shown, and the yes for the app's is no yes: {q.words()[-2:]}")
    # (With something in its field, which a Return would send.)
    c.type(part)
    assert q.until(typed=len(part)), f"what is typed is not in its field: {q.told()}"
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.ENTER, "state": "release"})
    time.sleep(0.2)
    say(len(a.approved) == sent and q.until(typed=len(part)) and q.state("stands"), f"Return let go sends nothing: {len(a.approved) - sent}, {q.told().get('typed')}")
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
    one = {"id": "com.onepassword.OnePassword", "sure": "appSays", "name": None}
    asks = {**asks, "with-the-catalogues-name": {**asks["ask-unlock"], "app_name": "Passwords"}}
    for name, what, app in [("with-the-catalogues-name", "unlock", {**one, "sure": "catalogue", "name": "Passwords"}),
                            ("ask-a-what-that-is-not-known", "else", one),
                            ("ask-an-app-that-only-says-its-name", "reauthenticate", {"id": "org.example.Vault", "sure": "appSays", "name": None}),
                            ("ask-a-program-outside-a-sandbox", "reauthenticate", {"id": None, "sure": "notKnown", "name": None}),
                            ("ask-ssh-agent", "sshAgent", one),
                            ("ask-command-line", "commandLine", one)]:
        n = q.stands(asks[name])
        got = q.told().get("what"), q.told().get("app")
        say(got == (what, app), f"{name}: it is shown and not declined, as {what}: {got}")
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
        had = front.keys()
        c.type(secret)
        if has_keys:
            assert q.until(typed=len(secret)), f"what is typed is not in its field: {q.told()}"
        else:
            assert hc.wait_for(lambda: front.keys() == had + len(secret), 2) and q.until(typed=0), f"what is typed is not the window's: {front.keys() - had}, {q.told()}"
        key()
        ok = q.says({"op": "decline", "question": n, "why": "locked"})
        locked = bool(hc.wait_for(lambda: q.d.answers().get("stage") == "locked", 5, 0.02))
        # (Without the keys what was typed went to the window: the memory says nothing of the question's.)
        got = ok, locked, not q.told(), q.d.told().get("typed"), has_keys and hc.found_in(c.comp.pid, secret) != []
        say(got[:4] == (True, True, True, 0) and not got[4], f"the screen locks over one {what}: it goes, and nothing typed is the lock's: {got}")
        q.ends(n, "locked")
        say(opens() and q.is_gone() and front.has(*codes(hc, "v")), f"and the lock's own password opens it, with the window as it was ({what}): {c.stage()}")


def not_whole(q, say, ask):
    for what, line in [("no app", {k: v for k, v in ask.items() if k != "app"}), ("somebody else's password", {**ask, "by": [{**ask["by"][0], "own": False}]})]:
        n = next(q.numbers)
        q.puts(**{**line, "question": n})
        # (The program answers that it has drawn, so that one that was taken would be said to be shown: a
        # question that nobody draws is declined with the same word after 1.5 s, which is why this has 1 s.)
        want = {"op": "decline", "question": n, "why": "cannot"}
        q.hc.wait_for(lambda: q.d.answers() and q.words()[q.seen:] == [want], 1, 0.01)
        say(q.says(want, within=0), f"one with {what} is declined at once: {q.words()[-1]}")
        q.ends(n, "not_shown")


def types(hc, c, q, for_seconds):
    """Keys, one every 50 ms: how many."""
    sent, began = 0, time.monotonic()
    while time.monotonic() - began < for_seconds:
        hc.press(c.ctl, hc.KEYS["v"])
        sent += 1
        q.d.answers()
        time.sleep(0.05)
    return sent


def paused(hc, c, q, say, ask, mine, secret):
    """One with the keys ends by itself while the person types, and another comes that has none."""
    a = c.accounts
    stranger = {**ask, "app": "com.example.Stranger"}
    mine.focus()
    n = q.stands(ask)
    c.type(secret)
    assert q.until(typed=len(secret)), f"what is typed is not in its field: {q.told()}"
    q.ends(n, "withdrawn")
    had, sent = mine.keys(), len(a.approved)
    m = next(q.numbers)
    q.puts(**{**stranger, "question": m})
    types(hc, c, q, 1.5)
    for code in (hc.ENTER, hc.ESCAPE, hc.KEYS["v"]):
        hc.press(c.ctl, code)
    got = q.state("counts"), q.state("keys"), q.told().get("typed"), mine.keys() - had, len(a.approved) - sent
    say(got == (True, False, 0, 0, 0) and q.says({"op": "asked", "question": m}), f"the keys that follow one that had them reach no app, and not the next that has none: {got}, {q.words()[-2:]}")
    q.ends(m, "withdrawn")
    types(hc, c, q, 0.3)
    say(q.is_gone() and mine.keys() == had, f"nor does that one's end let them through while the person types on: {mine.keys() - had}")
    time.sleep(1)
    say(mine.has(*codes(hc, "v")), "after a pause in them the next one is the window's")


def held_modifier(hc, c, q, say, ask, mine):
    """Shift goes down in the question and is let go after it."""
    mine.focus()
    n = q.stands(ask)
    assert q.state("keys") and mine.mods() == 0, f"it has not the keys, or a modifier is down before: {q.told()}, {mine.mods()}"
    hc.told_to(c.ctl, {"cmd": "test_key", "code": SHIFT, "state": "press"})
    q.ends(n, "withdrawn")
    assert q.is_gone(), f"it stands: {q.told()}"
    down = mine.mods()
    hc.told_to(c.ctl, {"cmd": "test_key", "code": SHIFT, "state": "release"})
    ok = hc.wait_for(lambda: mine.mods() == 0, 2)
    say(down != 0 and ok, f"the app is not left with a modifier down that was pressed in the question: {down}, then {mine.mods()}")
    time.sleep(1)


def shortcuts(hc, c, q, say, ask, other):
    """Beside a question without the keys, what would switch, close, minimize or hide is nobody's."""
    stranger = {**ask, "app": "com.example.Stranger"}
    other.focus()
    n = q.stands(stranger)
    before = q.windows()
    other.probe("syms")
    for code in (KEY_M, KEY_H, hc.KEYS["q"], hc.KEYS["w"], SUPER_TAB):
        hc.press(c.ctl, code, held=(hc.SUPER,))
    time.sleep(0.3)
    syms = [s.split("@")[0] for s in other.probe("syms").split()[1:]]
    # (That the probe tells the keys it gets at all: the one that opens them is among them.)
    assert any(s.startswith("Super") for s in syms), f"the window is told no key: {syms}"
    got = sorted({s for s in syms if s.lower() in ("m", "h", "q", "w", "tab")}), q.windows() == before
    say(got == ([], True) and other.has(*codes(hc, "v")), f"the shortcuts that switch, close, minimize or hide reach no window and do nothing; another key goes on to the app: {got}, {syms}")
    q.click()
    q.until(keys=True)
    hc.press(c.ctl, hc.ESCAPE)
    q.says({"op": "decline", "question": n, "why": "person"})
    q.ends(n)


def missed(hc, c, q, say, ask, window):
    """It ends as the person goes to press it: what is behind it gets neither the press nor the keys after it."""
    stranger = {**ask, "app": "com.example.Stranger"}
    big = window("808080", size="1200 700")
    front = window("404040")
    front.focus()
    inside = lambda w: next(o for o in q.windows() if o["id"] == w.id)
    at = lambda o: o["x"] <= ON_IT[0] < o["x"] + o["width"] and o["y"] <= ON_IT[1] < o["y"] + o["height"]
    assert at(inside(big)) and not at(inside(front)), f"the card is not over the big window alone: {q.windows()}"
    click = lambda: [hc.told_to(c.ctl, {"cmd": "test_button", "x": ON_IT[0], "y": ON_IT[1], "state": s}) for s in ("press", "release")]
    presses = lambda: int(big.probe("pointer").split()[3])
    n = q.stands(stranger)
    before, keys = presses(), (big.keys(), front.keys())
    q.ends(n, "time")
    assert q.is_gone(), f"it stands: {q.told()}"
    click()
    time.sleep(1.2)
    hc.press(c.ctl, hc.KEYS["v"])
    got = presses() - before, big.keys() - keys[0], front.keys() - keys[1]
    say(got == (0, 0, 0), f"a press where the card was, just after it ended by itself, reaches nothing, and the keys after it neither: {got}")
    time.sleep(1)
    click()
    say(hc.wait_for(lambda: presses() == before + 2, 2), f"a press there later is the window's: {presses() - before}")
    # A key right after such a press, and the next one 0.85 s later: both within what the press holds.
    n = q.stands(stranger)
    keys = big.keys(), front.keys()
    q.ends(n, "time")
    assert q.is_gone(), f"it stands: {q.told()}"
    click()
    hc.press(c.ctl, hc.KEYS["v"])
    time.sleep(0.85)
    hc.press(c.ctl, hc.KEYS["v"])
    time.sleep(0.2)
    got = big.keys() - keys[0], front.keys() - keys[1]
    say(got == (0, 0), f"a key soon after such a press does not shorten what the press holds: {got}")
    time.sleep(1)
    # (Else they lie over the windows of what follows.)
    for w in (front, big):
        w.probe.close()
    assert hc.wait_for(lambda: not {front.id, big.id} & {o["id"] for o in q.windows()}, 3), f"they are still there: {q.windows()}"


def early(hc, c, q, say, ask, window):
    """A press on the card before it counts is taken: the keys leave the app, and count once it does."""
    stranger = {**ask, "app": "com.example.Stranger"}
    other = window("606060")
    other.focus()
    n = next(q.numbers)
    q.puts(**{**stranger, "question": n})
    assert hc.wait_for(lambda: q.d.answers() is not None and q.state("seen"), 3, 0.005), "it is not seen"
    had = other.keys()
    q.click()
    is_early = not q.state("counts")
    c.type("qz")
    got = is_early, q.state("keys"), other.keys() - had
    say(got == (True, True, 0), f"a press before it counts takes the keys from the app, and what follows is nobody's until then: {got}")
    assert hc.wait_for(lambda: q.state("counts"), 3, 0.02), "no key counts"
    say(q.until(typed=0), f"none of those is in the field: {q.told().get('typed')}")
    c.type("vex")
    say(q.until(typed=3), f"and then what is typed is the question's: {q.told().get('typed')}")
    hc.press(c.ctl, hc.ESCAPE)
    q.says({"op": "asked", "question": n}, {"op": "decline", "question": n, "why": "person"})
    q.ends(n)


def elsewhere(hc, c, q, say, ask, window):
    """Who has the keyboard beside a question without the keys, and after it."""
    stranger = {**ask, "app": "com.example.Stranger"}

    # A surface of the shell's that takes what is typed keeps it, also from the window beneath.
    beneath = with_a_dialog(hc, q, window, "123456")
    for kind in ("exclusive", "ondemand"):
        beneath.focus()
        # (The surface is the shell's own piece's, which alone is offered such a thing.)
        shell, name = c.menu, f"dialog-{kind}"
        shell(f"layer {name} top 200 100 654321 anchor=tl keyboard={kind}")
        if kind == "ondemand":
            hc.told_to(c.ctl, {"cmd": "test_click", "x": 50, "y": 50})
        count = lambda: int(shell("keys").split()[1])
        n0 = count()
        hc.press(c.ctl, hc.KEYS["v"])
        assert hc.wait_for(lambda: count() == n0 + 1, 2), f"the {kind} surface has not the keys"
        n = q.stands(stranger)
        had, below = count(), beneath.keys()
        c.type("vex")
        ok = hc.wait_for(lambda: count() == had + 3, 2)
        say(ok and beneath.keys() == below, f"a surface of the shell's ({kind}) keeps what is typed, and the window beneath gets none: {count() - had}, {beneath.keys() - below}")
        q.ends(n, "time")
        q.is_gone()
        hc.press(c.ctl, hc.KEYS["v"])
        say(hc.wait_for(lambda: count() == had + 4, 2), f"and has them after it ({kind}): {count() - had}")
        shell(f"layer-destroy {name}")
        time.sleep(1)
        focused = [w["id"] for w in q.windows() if w["focused"]]
        say(focused == [beneath.id] and beneath.has(*codes(hc, "v")), f"as that surface ({kind}) goes, the window beneath has the keys, not the one on top: {focused}, {beneath.id}")

    closes(hc, q, beneath)

    # A list that the person is choosing from is closed, and the keys meant for it are nobody's.
    first, second = window("111111"), window("222222")
    second.focus()
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.SUPER, "state": "press"})
    hc.press(c.ctl, SUPER_TAB)
    n = q.stands(stranger)
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.SUPER, "state": "release"})
    had = first.keys(), second.keys()
    c.type("vex")
    time.sleep(0.3)
    got = first.keys() - had[0], second.keys() - had[1], q.until(typed=0)
    say(got == (0, 0, True), f"keys meant for a list that the question closed reach no window: {got}")
    q.ends(n, "time")
    q.is_gone()
    time.sleep(1)

    # A window that is unmapped and lives on has the keyboard no more once the question ends.
    gone = window("333333")
    gone.focus()
    n = q.stands(stranger)
    gone.probe("unmap")
    q.ends(n, "time")
    q.is_gone()
    focused = [w["id"] for w in q.windows() if w["focused"]]
    say(len(focused) == 1 and focused != [gone.id], f"with its window unmapped meanwhile another has the keyboard after it: {focused}")
    time.sleep(1)


def under_a_surface(hc, c, q, say, ask, window):
    """The window beneath a surface of the shell's that has the keys beside a card: the card is pressed, the surface
    closes, or another takes the keys alone. The window is not the one on top."""
    stranger = {**ask, "app": "com.example.Stranger"}
    beneath = with_a_dialog(hc, q, window, "654321")
    focused = lambda: [w["id"] for w in q.windows() if w["focused"]]
    back = lambda what: say(hc.wait_for(lambda: focused() == [beneath.id], 2) and beneath.has(*codes(hc, "v")),
                            f"{what}: the keys go back to the window beneath: {focused()}, {beneath.id}")
    shell = c.menu

    def surface(kind):
        """One that has the keys, over the window that had them."""
        beneath.focus()
        name = f"beneath-{kind}"
        shell(f"layer {name} top 200 100 654321 anchor=tl keyboard={kind}")
        if kind == "ondemand":
            hc.told_to(c.ctl, {"cmd": "test_click", "x": 50, "y": 50})
        n = int(shell("keys").split()[1])
        hc.press(c.ctl, hc.KEYS["v"])
        assert hc.wait_for(lambda: int(shell("keys").split()[1]) == n + 1, 2), f"the {kind} surface has not the keys"
        return name

    def gone(name):
        shell(f"layer-destroy {name}")
        time.sleep(0.2)

    for kind in ("ondemand", "exclusive"):
        # The card is pressed, and answered no.
        name = surface(kind)
        n = q.stands(stranger)
        q.click()
        q.until(keys=True)
        hc.press(c.ctl, hc.ESCAPE)
        q.says({"op": "decline", "question": n, "why": "person"})
        q.ends(n)
        q.is_gone()
        if kind == "exclusive":
            gone(name)
        back(f"a press on the card beside a surface ({kind}), and after the card")
        if kind == "ondemand":
            gone(name)

        # The surface closes while the card stands.
        name = surface(kind)
        n = q.stands(stranger)
        gone(name)
        q.ends(n, "time")
        q.is_gone()
        back(f"a surface ({kind}) that closes while the card stands")
        time.sleep(1)

    # Another takes the keys alone while the card stands.
    name = surface("ondemand")
    n = q.stands(stranger)
    shell("layer late overlay 100 100 00ff00 anchor=br keyboard=exclusive")
    time.sleep(0.2)
    q.ends(n, "time")
    q.is_gone()
    had = int(shell("keys").split()[1])
    hc.press(c.ctl, hc.KEYS["v"])
    say(hc.wait_for(lambda: int(shell("keys").split()[1]) == had + 1, 2) and not focused(), f"one that takes the keys alone meanwhile has them after the card: {focused()}")
    gone("late")
    back("and as that one goes")
    gone(name)
    closes(hc, q, beneath)
    time.sleep(1)


def menus(hc, c, q, say, ask, window):
    """A menu beside a question without the keys: one that the app asks for, one that is open as it comes, and one
    of the bar's."""
    stranger = {**ask, "app": "com.example.Stranger"}
    app = window("505050")
    app.focus()
    menu = lambda: app.probe("popup 80 60 ff0000 grab last")
    hc.press(c.ctl, hc.KEYS["v"])
    assert menu() == "ok done 0", "with no question a key's serial opens no menu"
    app.probe("popup-destroy")
    n = q.stands(stranger)
    had = app.keys()
    hc.press(c.ctl, hc.KEYS["v"])
    assert hc.wait_for(lambda: app.keys() == had + 1, 2), "the window has not the keys"
    got = menu()
    say(got == "ok done 1", f"beside a question a menu gets no grab, though the app has the keys: {got}")
    app.probe("popup-destroy")
    q.click()
    say(q.until(keys=True) and (c.type("vex") or q.until(typed=3)), f"and the card is pressed and takes what is typed: {q.told()}")
    hc.press(c.ctl, hc.ESCAPE)
    q.says({"op": "decline", "question": n, "why": "person"})
    q.ends(n)

    app.focus()
    hc.press(c.ctl, hc.KEYS["v"])
    assert menu() == "ok done 0", "no menu opens"
    n = q.stands(stranger)
    done = int(app.probe("popup-done").split()[-1])
    say(done >= 1 and app.has(*codes(hc, "v")), f"a menu that is open as it comes is closed, and the keys go on to its window: {done}")
    app.probe("popup-destroy")
    q.ends(n, "time")
    q.is_gone()

    app.focus()
    c.click_menu()
    c.menu("popup-of bar 10 60 40 ff00ff grab last")
    bar = lambda: int(c.menu("keys").split()[1])
    had = bar()
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.KEYS["w"], "state": "press"})
    assert hc.wait_for(lambda: bar() == had + 1, 2), "the bar's menu has not the keys"
    n = q.stands(stranger)
    had = bar(), app.keys()
    c.type("vex")
    time.sleep(0.3)
    got = bar() - had[0], app.keys() - had[1]
    say(got == (0, 0), f"with a menu of the bar's open as it comes, the keys go neither back to the bar nor to a window: {got}")
    c.menu("popup-destroy")
    q.ends(n, "time")
    q.is_gone()
    held = app.probe("enter-keys")
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.KEYS["w"], "state": "release"})
    say(held == "held" and app.has(*codes(hc, "v")), f"and the window has them after it, with nothing that was held in the menu: {held!r}")

    # A menu that follows one of the bar's (T2389), asked for beside a question: refused for the question.
    app.focus()
    c.click_menu()
    popup = "popup-of bar 10 60 40 ff00ff grab last"
    assert c.menu(popup) == "ok done 0", "the bar's menu does not open"
    c.menu("popup-destroy")
    n = q.stands(stranger)
    got = c.menu(popup)
    why = re.findall(r"popup grab refused \(([^)]*)\)", c.logged())[-1:]
    say(got == "ok done 1" and why == ["after a menu: the screen is locked, or a question stands"], f"a menu that would follow one of the bar's is refused beside a question, for that: {got}, {why}")
    c.menu("popup-destroy")
    q.ends(n, "time")
    q.is_gone()


def second_card(hc, c, q, say, ask, window):
    """One card ends by itself and another is in its place at once: a press meant for the first."""
    stranger = {**ask, "app": "com.example.Stranger"}
    app = window("707070")
    app.focus()
    n = q.stands(stranger)
    q.ends(n, "time")
    began = time.monotonic()
    assert q.is_gone(), f"it stands: {q.told()}"
    m = next(q.numbers)
    q.puts(**{**stranger, "question": m})
    assert hc.wait_for(lambda: q.d.answers() is not None and q.state("seen"), 3, 0.005), "it is not seen"
    q.button(ON_IT)
    took = time.monotonic() - began
    got = q.state("keys")
    if took < 1:
        say(not got, f"a press where a card has just ended gives the next one there no keys: {got}, {took:.2f} s after")
    else:
        print(f"UNJUDGED the press came {took:.2f} s after the card's end", flush=True)
    time.sleep(1.2)
    q.click()
    say(q.until(keys=True), f"a press on it later does: {q.told()}")
    hc.press(c.ctl, hc.ESCAPE)
    q.says({"op": "asked", "question": m}, {"op": "decline", "question": m, "why": "person"})
    q.ends(m)


def just_before(hc, c, q, say, ask, window):
    """A press on the card a moment before it ends by itself."""
    mine = window("606060", APP)
    mine.focus()
    n = q.stands(ask)
    had = mine.keys()
    q.click()
    q.ends(n, "time")
    assert q.is_gone(), f"it stands: {q.told()}"
    time.sleep(0.9)
    hc.press(c.ctl, hc.KEYS["v"])
    time.sleep(0.2)
    say(mine.keys() == had, f"the keys that follow a press on it just before it ended by itself reach no app: {mine.keys() - had}")
    time.sleep(1)
    say(mine.has(*codes(hc, "v")), "and after a pause the next one does")


def reaching_nothing(hc, c, q, say, ask, window):
    """Presses that give no question the keys and reach neither an app nor the desktop leave the pause as it is."""
    stranger = {**ask, "app": "com.example.Stranger"}
    mine = window("606060", APP)
    mine.focus()
    n = q.stands(ask)
    q.ends(n, "time")
    had = mine.keys()
    m = next(q.numbers)
    q.puts(**{**stranger, "question": m})
    # (For longer than a press where the card was is kept for it.)
    types(hc, c, q, 1.3)
    for at, how in [(BESIDE, {}), (ON_IT, {"button": 0x111})]:
        q.button(at, **how)
        types(hc, c, q, 0.3)
    got = q.state("keys"), mine.keys() - had
    say(got == (False, 0), f"a press beside the card, or of another button on it, lets none of the keys through: {got}")
    q.says({"op": "asked", "question": m})
    q.ends(m, "withdrawn")
    q.is_gone()
    time.sleep(1)


def held_across(hc, c, q, say, ask, window):
    """A key is held down as the card is pressed."""
    stranger = {**ask, "app": "com.example.Stranger"}
    app = window("909090")
    app.focus()
    n = q.stands(stranger)
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.KEYS["v"], "state": "press"})
    q.click()
    q.until(keys=True)
    time.sleep(0.2)
    typed = q.told().get("typed")
    hc.press(c.ctl, hc.ESCAPE)
    q.says({"op": "decline", "question": n, "why": "person"})
    q.ends(n)
    q.is_gone()
    held = app.probe("enter-keys")
    hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.KEYS["v"], "state": "release"})
    say(typed == 0 and held == "held" and app.has(*codes(hc, "v")), f"a key held as the card is pressed is not the card's, and is not held for the window after it: {typed}, {held!r}")


def chords(hc, c, q, say, ask, window, desk, config):
    """Beside a question without the keys, no key of the desktop's does anything, and none reaches the app."""
    stranger = {**ask, "app": "com.example.Stranger"}
    app = window("a0a0a0")
    desk("layer dock top 400 50 222222 anchor=b exclusive=50 keyboard=none")
    desk(f"layer {PANEL} overlay 200 120 cc2222 anchor=t margin=50 keyboard=exclusive")

    def chosen(key):
        with open(os.path.join(config, "keyboard.json.new"), "w") as f:
            json.dump({"shortcutKey": key.lower()}, f)
        os.rename(os.path.join(config, "keyboard.json.new"), os.path.join(config, "keyboard.json"))
        assert hc.wait_for(lambda: c.logged().rfind(f"the key for shortcuts: {key}") == c.logged().rfind("the key for shortcuts: "), 5), f"{key} is not chosen"

    for key, what, chords, names in [
        ("Command", "the launcher, the desktops, the dock, what waits, the menu, and quitting by either modifier",
         [((hc.SUPER,), SPACE), ((hc.CONTROL, hc.SUPER), LEFT), ((hc.CONTROL, hc.SUPER), RIGHT), ((hc.CONTROL,), F3), ((hc.CONTROL, hc.SUPER), KEY_N),
          ((hc.CONTROL,), hc.ESCAPE), ((hc.CONTROL,), hc.KEYS["q"]), ((hc.CONTROL,), hc.KEYS["w"])],
         ("space", "left", "right", "f3", "n", "escape", "q", "w")),
        ("Control", "switching windows and closing one", [((ALT,), F4), ((ALT,), TAB), ((hc.SUPER,), hc.KEYS["q"])], ("f4", "tab", "q")),
    ]:
        chosen(key)
        app.focus()
        n = q.stands(stranger)
        before, desks = q.windows(), desk("keys")
        app.probe("syms")
        for held, code in chords:
            hc.press(c.ctl, code, held=held)
        time.sleep(0.3)
        syms = [s.split("@")[0].lower() for s in app.probe("syms").split()[1:]]
        assert any(s.startswith(("control", "alt", "super")) for s in syms), f"the window is told no key: {syms}"
        is_open = hc.ask(c.ctl, {"cmd": "launcher"})["launcher"]["open"]
        got = sorted(set(syms) & set(names)), q.windows() == before, desk("keys") == desks, is_open
        say(got == ([], True, True, False) and app.has(*codes(hc, "v")), f"{what}: nothing is done, no window is sent the key, and another key goes on to the app: {got}")
        if key == "Command":
            # The keys that change the layout are typing, and go where the typing goes.
            app.probe("syms")
            hc.press(c.ctl, SPACE, held=(hc.CONTROL,))
            time.sleep(0.3)
            syms = [s.split("@")[0].lower() for s in app.probe("syms").split()[1:]]
            say("space" in syms and not q.state("keys"), f"Control-Space beside the question goes to the app, as all typing does: {syms}")
        q.ends(n, "time")
        q.is_gone()
    chosen("Command")
    desk(f"layer-destroy {PANEL}")
    desk("layer-destroy dock")
    time.sleep(1)


def banner(hc, c, q, say, ask, window, desk):
    """Escape, with the keys in a notification, would give them back."""
    stranger = {**ask, "app": "com.example.Stranger"}
    app = window("b0b0b0")
    app.focus()
    desk("layer banners overlay 200 60 445566 anchor=t keyboard=ondemand")
    time.sleep(0.2)
    q.button((hc.SIZE[0] // 2, 20))
    count = lambda: int(desk("keys").split()[1])
    had = count()
    hc.press(c.ctl, hc.KEYS["v"])
    assert hc.wait_for(lambda: count() == had + 1, 2), "the banner has not the keys"
    n = q.stands(stranger)
    had = count()
    hc.press(c.ctl, hc.ESCAPE)
    hc.press(c.ctl, hc.KEYS["v"])
    time.sleep(0.3)
    say(count() == had + 1, f"Escape beside a question leaves the keys where they are, and is not sent: {count() - had}")
    q.ends(n, "time")
    q.is_gone()
    desk("layer-destroy banners")
    time.sleep(1)


def held_in_launcher(hc, c, q, say, ask, window, desk):
    """A key is held in the launcher as a question comes, which closes it; and one is, from which an app is
    opening, so that nobody has the keys as the question comes."""
    stranger = {**ask, "app": "com.example.Stranger"}
    app = window("c0c0c0")
    desk(f"layer {PANEL} overlay 200 120 cc2222 anchor=t margin=50 keyboard=exclusive")
    time.sleep(0.2)

    def opens():
        hc.press(c.ctl, SPACE, held=(hc.SUPER,))
        desk(f"layer-draw {PANEL} 200 120 cc2222")
        last = [l["launcherViews"] for l in map(json.loads, json.loads(desk("feed"))["lines"]) if "launcherViews" in l][-1]
        desk("feed-write " + (json.dumps({"launcher": "drawn", "n": last}) + "\n").encode().hex())
        assert hc.wait_for(lambda: hc.ask(c.ctl, {"cmd": "launcher"})["launcher"]["open"], 3), "the launcher does not open"

    for code, is_opening in [(hc.KEYS["v"], False), (hc.ENTER, True)]:
        app.focus()
        opens()
        had = int(desk("keys").split()[1])
        hc.told_to(c.ctl, {"cmd": "test_key", "code": code, "state": "press"})
        assert hc.wait_for(lambda: int(desk("keys").split()[1]) == had + 1, 2), "the launcher has not the keys"
        if is_opening:
            desk("pointer")
            assert desk("token last").split()[-1], "no token"
            desk(f"layer-keyboard {PANEL} none")
            assert hc.wait_for(lambda: not any(w["focused"] for w in q.windows()), 2), "a window has the keys"
        n = q.stands(stranger)
        q.ends(n, "time")
        q.is_gone()
        held = app.probe("enter-keys")
        hc.told_to(c.ctl, {"cmd": "test_key", "code": code, "state": "release"})
        how = "that an app was opening from" if is_opening else "that the question closed"
        say(held == "held" and app.has(*codes(hc, "v")), f"a key held in the launcher, {how}, is not held for the window after it: {held!r}")
        time.sleep(1)
    desk(f"layer-destroy {PANEL}")
    time.sleep(1)


def goes(hc, c, q, say, ask, window):
    """An app's question as its screen is unplugged, and as its connection ends: with the keys and without."""
    stranger = {**ask, "app": "com.example.Stranger"}
    for line, has_keys in [(ask, True), (stranger, False)]:
        for how in ("screen", "connection"):
            front = with_a_dialog(hc, q, window, "d0d0d0", APP if has_keys else None)
            second = None
            if how == "screen":
                second = hc.ask(c.ctl, {"cmd": "test_screen_add", "width": 800, "height": 600})["output"]
                q.surface(1)
                hc.told_to(c.ctl, {"cmd": "test_motion", "x": hc.SIZE[0] + 100, "y": 100})
            n = q.stands(line)
            assert q.state("keys") == has_keys, f"it has the keys: {q.state('keys')}"
            if has_keys:
                c.type("vex")
                assert q.until(typed=3), f"what is typed is not in its field: {q.told()}"
            if how == "screen":
                hc.told_to(c.ctl, {"cmd": "test_screen_remove", "output": second})
                ok = q.says({"op": "decline", "question": n, "why": "cannot"}) and q.is_gone()
                q.surface(0)
                q.ends(n, "not_shown")
            else:
                c.accounts.stop()
                ok = q.is_gone()
                q.service()
                q.seen = len(q.words())
            time.sleep(1)
            got = bool(ok), [w["id"] for w in q.windows() if w["focused"]] == [front.id], front.has(*codes(hc, "v"))
            say(got == (True, True, True), f"one {'with' if has_keys else 'without'} the keys goes with its {how}, and the window has the keys: {got}")
            closes(hc, q, front)


def nobody(hc, c, q, say, ask, window, others):
    """Nobody had the keyboard as it came, and a window came meanwhile. (Last: it takes every window away.)"""
    stranger = {**ask, "app": "com.example.Stranger"}
    for p in others:
        p("unmap")
    time.sleep(0.3)
    focused = lambda: [(w["id"], w["mapped"]) for w in q.windows() if w["focused"]]
    assert not focused(), f"a window has the keyboard: {focused()}"
    n = q.stands(stranger)
    new = window("444444")
    q.ends(n, "time")
    q.is_gone()
    say(new.has(*codes(hc, "v")), f"with nobody at the keyboard as it came, a window that came meanwhile has it after: {q.windows()}")
