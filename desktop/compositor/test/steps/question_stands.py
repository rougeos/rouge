"""A question for an administrator stands (T2380; administrator.rs): over all of the desktop, with all of the
person's input, until a yes, a no or whatever else ends it. Then the apps have their input again, and nothing is
left of what was typed.

The check is the account service, and also the program that draws the question: a green block, so that a picture
says whether it is there and how dark what is behind it is."""
import json
import os
import resource
import socket
import time

SECONDS = (68, 4)  # pixman and gles on a hosted runner, as the check prints them
LINES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "administrator-lines.jsonl")

TAB, DOWN, RIGHT = 15, 108, 106
# As the real program names it: with its app's id.
NAME = "com.rougeos.Lock.question"
GREEN, BLOCK = (32, 192, 64), (300, 80)
ON_IT, BESIDE = (100, 50), (700, 500)
SPACE = 57
# The account's own, and the one in the person's list.
LAYOUTS = ["English (US)", "French"]
# How long the answer to a password may take here.
LIMIT_S = 3
# After an end that is not the person's own: how long no key is pressed before one is the window's again.
PAUSE = 0.7
# Before the 1.5 s after which one that is not drawn is declined too.
AT_ONCE = 1


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-question-stands")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2380 stands)")
    with open(LINES, encoding="utf-8") as f:
        asks = [l["to_compositor"] for l in map(json.loads, f) if l.get("to_compositor", {}).get("say") == "ask"]
    # What opens the lock, and what an administrator types here. (Of 12 characters, for `found_in`.)
    right, secret = "vexqjypzwkbm", "kwzbmpyjqxev"
    config = os.path.join(rt, "config")
    os.mkdir(config, 0o700)
    with open(os.path.join(config, "keyboard.json"), "w") as f:
        f.write('{"methods":[{"layout":"fr"}]}')
    env = {"ROUGE_SHORTCUT_KEY_FOLDER": config, "ROUGE_COMPOSITOR_TEST_CHECK_MS": str(LIMIT_S * 1000)}
    # The bar whose menu Control-Escape opens. It is the dock too.
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    pieces = {"bar": f"command = {probe} --connect {path}\nfeed = yes\nmenu = menus\ndock = dock\n"}
    with listener, hc.lock_draws(renderer, target, rt, "wayland-question-stands", right, env, pieces=pieces) as (c, born):
        c.bar = hc.ShellProbe(listener)
        c.bar("layer menus top 40 20 222222 anchor=bl keyboard=none")
        q = Question(hc, c, born, say)
        q.service()
        q.program()
        drawing(hc, c, q, say, asks[0])
        if renderer == "gles":
            return
        mid_word(hc, c, q, say, asks[0])
        answers(hc, c, q, say, asks, secret)
        presses(hc, c, q, say, asks, secret)
        locks(hc, c, q, say, asks[0], right, secret)
        endings(hc, c, q, say, asks[0], secret)
        moved(hc, c, q, say, asks[0])
        names(q, say, asks)
        one_layout(hc, c, q, say, asks[0], config)
        logged = c.logged()
        found = [n for n in ("Marie", "Anna", "Café", secret[:6], secret[6:]) if n in logged]
        say(not found, f"neither a name nor what was typed is in the log: {found}")
    no_room(hc, renderer, target, rt, say, asks[0])


class Question:
    def __init__(self, hc, c, born, say):
        self.hc, self.c, self.born, self.accounts = hc, c, born, c.accounts
        self.numbers = iter(range(1, 1000))

    # The service.

    def service(self, can_lock=True):
        """One that has these words."""
        a = self.accounts
        a.stop()
        a.knows, a.others, a.speaker = 2, True, None
        a.start()
        assert self.hc.wait_for(lambda: a.speaker and self.c.can_lock() == can_lock, 10), "the service is not found"

    def puts(self, **said):
        self.accounts.speaker.sendall(json.dumps(said, ensure_ascii=False).encode() + b"\n")

    def words(self):
        """What the compositor said of questions."""
        return [asks for _, asks in self.accounts.words if asks["op"] in ("asked", "confirm", "decline")]

    def says(self, *want, within=3):
        """That these are the last words, and none comes after them."""
        self.hc.wait_for(lambda: self.words()[-len(want):] == list(want), within, 0.01)
        time.sleep(0.05)
        return self.words()[-len(want):] == list(want)

    def ended(self, n, how="declined"):
        self.puts(say="ended", question=n, how=how)

    # The program.

    def program(self):
        """It starts, with both of its surfaces."""
        self.d = self.born()
        assert self.hc.wait_for(lambda: self.d.answers().get("stage"), 5, 0.02), "it is told nothing"
        self.d.up()
        self.surface(0)

    def surface(self, screen):
        self.d.p(f"layer {NAME} overlay 0 0 20c040 anchor=tlbr screen={screen} argb")
        self.d.p(f"layer-unmap {NAME}")
        self.d.p("layer-map %s %d %d 20c040 argb" % (NAME, *BLOCK))

    def told(self):
        return self.d.told().get("question") or {}

    def until(self, **want):
        """It answers until the question is told like that."""
        is_so = lambda: self.d.answers() and all(self.told().get(k) == v for k, v in want.items())
        return bool(self.hc.wait_for(is_so, 3, 0.02))

    def state(self, what):
        return self.hc.ask(self.c.ctl, {"cmd": "lock_state"})["question"][what]

    # Both.

    def puts_one(self, ask):
        """Its number, once the program is told of it."""
        n = next(self.numbers)
        self.puts(**{**ask, "question": n})
        assert self.hc.wait_for(lambda: self.told().get("number") == str(n), 3, 0.01), f"question {n} is not told: {self.d.told()}, {self.words()[-2:]}"
        return n

    def stands(self, ask):
        """One that is seen, and has the keys."""
        n = self.puts_one(ask)
        assert self.until(number=str(n)) and self.says({"op": "asked", "question": n}), f"question {n} is not shown: {self.words()[-2:]}"
        # (It has the keys by itself, and waits for a pause in them too.)
        assert self.hc.wait_for(lambda: self.state("types"), 3, 0.02), "no key counts"
        return n

    def types(self, text):
        self.c.type(text)
        return self.until(typed=len(text))

    def click(self):
        """On the block, which gets it."""
        had = lambda: int(self.d.p("pointer").split()[3])
        n = had()
        for state in ("press", "release"):
            self.hc.told_to(self.c.ctl, {"cmd": "test_button", "x": ON_IT[0], "y": ON_IT[1], "state": state})
        assert self.hc.wait_for(lambda: had() == n + 2, 2), f"a click on it: {n} to {had()}"

    def pixels(self, **of):
        rows = self.c.look(**of)
        w = self.window
        return self.hc.pixel(rows, *ON_IT), self.hc.pixel(rows, *w)

    def is_gone(self):
        """The window has the keys and is as it was, and nothing of the question is there."""
        self.d.answers()
        n = self.c.keys()
        self.hc.press(self.c.ctl, self.hc.KEYS["v"])
        has_key = self.hc.wait_for(lambda: self.c.keys() == n + 1, 2)
        is_red = self.hc.wait_for(lambda: self.hc.close(self.pixels()[1], (255, 0, 0)) and not self.hc.close(self.pixels()[0], GREEN), 2)
        got = {"key": bool(has_key), "drawn": bool(is_red), "told": not self.told(), "stands": not self.state("stands"), "input": not self.state("input")}
        return all(got.values()) or print(f"    it is not gone: {got}")

    def keeps(self, gap=0.0):
        """It has ended by itself, and the person types on: whether all of it is nobody's."""
        n = self.c.keys()
        for letter in "vexqj":
            self.c.type(letter)
            time.sleep(gap)
        self.c.press(self.hc.ENTER)
        time.sleep(0.05)
        return self.c.keys() == n

    def lets_go(self):
        """The same, and that a key after a pause is the window's."""
        has_gone = self.hc.wait_for(lambda: not self.state("stands"), 2, 0.005)
        is_kept = self.keeps() or print("    what was typed on went to the window")
        time.sleep(PAUSE)
        return bool(has_gone and is_kept) and self.is_gone()

    def is_wiped(self, secret):
        return not self.hc.found_in(self.c.comp.pid, secret)


def drawing(hc, c, q, say, ask):
    c.click_window()
    w = hc.window(c.ctl)
    q.window = (w["x"] + 40, w["y"] + w["height"] - 40)
    hc.told_to(c.ctl, {"cmd": "test_motion", "x": hc.SIZE[0] - 1, "y": hc.SIZE[1] - 1})
    dimmed = lambda color: hc.close(color, (178, 0, 0), 3)
    say(q.is_gone(), "with no question its block is not seen")

    # Until its picture is here.
    second = hc.ask(c.ctl, {"cmd": "test_screen_add", "width": 800, "height": 600})["output"]
    n = c.keys()
    number = q.puts_one(ask)
    hc.press(c.ctl, hc.KEYS["v"])
    has_key, (block, window) = c.keys() == n + 1, q.pixels()
    say(has_key and hc.close(window, (255, 0, 0)) and not hc.close(block, GREEN) and not q.words(), f"until it is drawn the window has the keys, and nothing is dimmed: {has_key}, {block}, {window}")
    people = [{**p, "own": p.get("own", False)} for p in ask["people"]]
    by = [{**p, "own": p.get("own", False)} for p in ask["by"]]
    main = hc.ask(c.ctl, {"cmd": "scale"})["outputs"][0]["name"]
    want = {"number": str(number), "screen": main, "what": "restart", "app": None, "keys": True, "thing": None, "people": people, "more": 0, "by": by, "moreBy": 0,
            "chosen": 0, "typed": 0, "caps": False, "check": "ready", "until": None, "why": None, "layouts": {"names": LAYOUTS, "on": 0}}
    say(q.told() == want, f"the program is told what it asks: {q.told()}")
    q.d.answers()
    ok = q.says({"op": "asked", "question": number})
    # The first half second.
    n = c.keys()
    c.press = lambda *keys, **how: hc.press(c.ctl, *keys, **how)
    c.press(hc.KEYS["v"], hc.ENTER, hc.ESCAPE)
    was_early = not q.state("counts")
    say(ok, f"once it is drawn it is said to be there: {q.words()}")
    if was_early:
        say(q.until(typed=0) and c.keys() == n and q.state("stands"), "in its first half second a key is nobody's, Return and Escape too")
    else:
        print("UNJUDGED the first half second was over before the keys were pressed", flush=True)
    block, window = q.pixels()
    say(hc.close(block, GREEN) and dimmed(window), f"it is over the desktop, which is dimmed: {block}, {window}")
    rows = c.look(captured=True)
    say(hc.close(hc.pixel(rows, *q.window), (255, 0, 0)) and not hc.close(hc.pixel(rows, *ON_IT), GREEN), f"what takes a picture of the screen has neither it nor the dimming: {hc.pixel(rows, *q.window)}, {hc.pixel(rows, *ON_IT)}")
    empty = hc.pixel(c.look(), *BESIDE)
    other = hc.pixel(c.look(output=second), *BESIDE)
    say(hc.close(empty, other, 3) and not hc.close(hc.pixel(c.look(output=second), *ON_IT), GREEN), f"a second screen is dimmed the same, and has no block: {empty}, {other}")

    # What comes later is under it.
    assert hc.wait_for(lambda: q.state("types"), 3), "no key counts"
    n = c.keys()
    c.menu("layer over overlay 0 0 ff00ff anchor=tlbr screen=0 keyboard=exclusive")
    time.sleep(0.2)
    c.type("we")
    block, window = q.pixels()
    entered = c.menu("keys")
    say(hc.close(block, GREEN) and hc.close(window, (178, 0, 178), 3), f"a surface over the whole screen that comes now is behind it, and dimmed: {block}, {window}")
    say(q.until(typed=2) and c.keys() == n and entered.startswith("keys 0 enter 0"), f"and has no key, though it asks for all of them; nor has the window: {entered}, {c.keys() - n}")
    c.menu("layer-destroy over")
    hc.told_to(c.ctl, {"cmd": "test_motion", "x": ON_IT[0], "y": ON_IT[1]})
    ok = hc.wait_for(lambda: not hc.close(hc.pixel(c.look(), ON_IT[0] + 1, ON_IT[1] + 3), GREEN, 40), 2)
    say(bool(ok), "the pointer is drawn over it")
    hc.told_to(c.ctl, {"cmd": "test_motion", "x": hc.SIZE[0] - 1, "y": hc.SIZE[1] - 1})
    c.press(hc.ESCAPE)
    say(q.says({"op": "decline", "question": number, "why": "person"}) and q.is_gone(), f"Escape is no, and it goes at once: {q.words()[-1]}")
    q.ended(number)
    hc.told_to(c.ctl, {"cmd": "test_screen_remove", "output": second})


def layout_of(c):
    """The one that the window has, by its name."""
    return c.win("typed").split(" ", 7)[7]


def mid_word(hc, c, q, say, ask):
    """An administrator's card comes while the person types: the rest of the word is nobody's, until a pause or a
    press."""
    a = c.accounts
    for how in ("a pause", "a press"):
        sent = len(a.approved)
        hc.press(c.ctl, hc.KEYS["v"])
        n = q.puts_one(ask)
        began = time.monotonic()
        # Over its first picture and the half second after it, and on.
        while time.monotonic() - began < 1.6:
            hc.press(c.ctl, hc.KEYS["v"])
            q.d.answers()
            time.sleep(0.05)
        hc.press(c.ctl, hc.ENTER)
        # And the key for the next layout, which goes on from what was typed like any other.
        hc.press(c.ctl, SPACE, held=(hc.CONTROL,))
        time.sleep(0.1)
        q.d.answers()
        on = q.told().get("layouts")
        say(on == {"names": LAYOUTS, "on": 0}, f"the key for the next layout does nothing while the card waits for a pause: {on}")
        got = q.until(number=str(n), typed=0), q.state("counts"), len(a.approved) - sent
        say(got == (True, True, 0), f"what is typed on as the card comes is not in its field, and its Return sends nothing: {got}, {q.told().get('typed')}")
        if how == "a pause":
            time.sleep(PAUSE + 0.2)
        else:
            while time.monotonic() - began < 2.4:
                hc.press(c.ctl, hc.KEYS["v"])
                time.sleep(0.05)
            q.click()
        say(q.types("vex"), f"after {how} what is typed is its own: {q.told().get('typed')}")
        hc.press(c.ctl, hc.ESCAPE)
        q.says({"op": "asked", "question": n}, {"op": "decline", "question": n, "why": "person"})
        q.ended(n)
        time.sleep(PAUSE)


def answers(hc, c, q, say, asks, secret):
    a, ask = c.accounts, asks[0]
    # The person writes with another layout, where some of the password's letters are elsewhere.
    layout = lambda: layout_of(c)
    switches = lambda to: hc.press(c.ctl, SPACE, held=(hc.CONTROL,)) or bool(hc.wait_for(lambda: layout() == to, 3, 0.02))
    is_other, before = switches("French"), q.d.told().get("layouts")
    n, keys = q.stands(ask), c.keys()
    own = hc.wait_for(lambda: layout() == "English (US)", 3, 0.02)
    is_on = lambda place: q.until(layouts={"names": LAYOUTS, "on": place}) and layout() == LAYOUTS[place]
    went = [is_on(0)]
    for place in (1, 0):
        c.press(SPACE, held=(hc.CONTROL,))
        went.append(is_on(place))
    say(before == {"names": LAYOUTS, "on": 0} and went == [True] * 3 and "layouts" not in q.d.told(), f"Control-Space goes to the next layout and back, and the program is told which is on, for the question alone: {before}, {went}, {q.d.told()}")
    ok = q.types(secret)
    at = hc.found_in(c.comp.pid, secret)
    say(ok and len(at) == 2, f"twelve characters are told as a number, and are in the memory once: {q.told().get('typed')}, {at}")
    c.press(hc.CAPS)
    ok = q.until(caps=True)
    c.press(hc.CAPS)
    say(ok and q.until(caps=False), "and Caps Lock is told")
    c.press(hc.ENTER)
    ok = q.until(check="checking", typed=12) and hc.wait_for(lambda: a.approved, 2, 0.01)
    say(ok and a.approved == [({"op": "approve", "question": n, "by": 0, "length": 12}, secret.encode())] and q.is_wiped(secret), f"Return sends them, and nothing is left of them: {[l for l, _ in a.approved]}, {q.told()}")
    c.type("v")
    c.press(hc.ENTER)
    c.press(SPACE, held=(hc.CONTROL,))
    time.sleep(0.1)
    say(q.until(typed=12) and len(a.approved) == 1 and is_on(0), "while they are checked no key counts, nor the one for the next layout")
    now = time.clock_gettime(time.CLOCK_BOOTTIME)
    q.puts(answer="wrong", question=n, seconds=30)
    ok = q.until(check="wrong", typed=0)
    say(ok and now + 30 <= q.told()["until"] <= now + 34, f"wrong, and until when to wait: {q.told()}")
    for said, want in [({"answer": "early", "seconds": 9}, ("wait", None)), ({"answer": "busy"}, ("wait", None)), ({"answer": "unavailable", "reason": "memory"}, ("cannot", "memory"))]:
        q.types("vex")
        c.press(hc.ENTER)
        ok = q.until(check="checking")
        q.puts(**said, question=n)
        say(ok and q.until(check=want[0], why=want[1], typed=0), f"{said}: {q.told()}")
    ok = q.types("v")
    say(ok and q.told()["check"] == "ready", f"and the next letter takes the sign away: {q.told()}")
    text = json.dumps(q.d.lines())
    say(secret[:4] not in text and c.keys() == keys and q.d.p("keys").startswith("keys 0 enter 0"), "no letter is in what the program is told, and neither it nor the window had a key")
    came = a.came
    c.press(hc.ENTER)
    q.until(check="checking")
    q.puts(answer="right", question=n)
    say(q.says({"op": "confirm", "question": n}) and q.is_gone() and a.came == came, f"right: it is confirmed, and the desktop is back before the service says so: {q.words()[-1]}")
    is_back = hc.wait_for(lambda: layout() == "French", 3, 0.02)
    say(is_other and own and is_back and switches("English (US)"), f"a password is typed with the account's own layout, and the one before it is back after: {is_other}, {bool(own)}, {bool(is_back)}")
    q.ended(n, "answered")

    # Given up while its password is out.
    q.stands(ask)
    q.types(secret)
    c.press(hc.ENTER)
    q.until(check="checking")
    said = len(q.words())
    c.press(hc.ESCAPE)
    ok = hc.wait_for(lambda: a.came == came + 1 and c.can_lock(), 5)
    say(ok and q.is_gone() and len(q.words()) == said, f"Escape while it is checked ends the connection, and says nothing on the next: {q.words()[said:]}")

    # The service ends it meanwhile.
    n = q.stands(ask)
    q.types(secret)
    q.ended(n, "withdrawn")
    say(q.lets_go() and q.is_wiped(secret), "it goes as the service says that it has ended, with what was typed")
    n = q.stands(ask)
    q.types("vex")
    c.press(hc.ENTER)
    q.until(check="checking")
    q.ended(n, "time")
    ok, came, m = q.lets_go(), a.came, next(q.numbers)
    q.puts(**{**ask, "question": m})
    is_declined = q.says({"op": "decline", "question": m, "why": "cannot"}, within=AT_ONCE)
    q.ended(m, "not_shown")
    said = len(q.words())
    q.puts(answer="right", question=n)
    time.sleep(0.2)
    say(ok and is_declined and len(q.words()) == said and a.came == came, f"one that comes while the answer for the one before is still to come is declined, and that answer is for no other: {q.words()[-1]}")
    m = q.stands(ask)
    q.types("we")
    c.press(hc.ENTER)
    is_sent = lambda: a.approved[-1][0]["question"] == m and a.approved[-1][1] == b"we"
    say(q.until(check="checking") and hc.wait_for(is_sent, AT_ONCE), f"and then the next one's password is sent: {a.approved[-1][0]}")
    q.puts(answer="unavailable", question=m, reason="over")
    say(q.lets_go(), "an answer that says that it is over takes it away")
    q.ended(m, "time")

    # An answer that never comes: while it stands, and where the service has ended it.
    for is_over in (False, True):
        n, came = q.stands(ask), a.came
        q.types("vex")
        c.press(hc.ENTER)
        q.until(check="checking")
        if is_over:
            q.ended(n, "time")
        ok = hc.wait_for(lambda: a.came == came + 1 and c.can_lock(), LIMIT_S + 3)
        say(ok and (q.is_gone() if is_over else q.lets_go()), f"with no answer in time the connection ends, {'also of a question that is over' if is_over else 'and the question with it'}: {a.came - came}")


def presses(hc, c, q, say, asks, secret):
    """What the program says counts after a press that it was sent, and after a key that it was told."""
    a = c.accounts
    ask = next(ask for ask in asks if len(ask["by"]) > 1)
    n = q.stands(ask)
    q.types(secret)
    sent, said = len(a.approved), len(q.words())
    q.d.says({"submit": "now"}, {"by": 1}, {"answer": "no"})
    time.sleep(0.3)
    say(len(a.approved) == sent and len(q.words()) == said and q.told()["chosen"] == 0 and q.state("stands"), f"with no press it can say what it likes: {q.told()}")
    before = c.win("pointer")
    q.click()
    say(c.win("pointer") == before, "a press on it is its own")
    q.d.says({"by": 1}, {"submit": "now"})
    say(q.until(chosen=1, typed=0) and q.is_wiped(secret) and len(a.approved) == sent, f"after one it may choose another administrator, and nothing more; what was typed is not for them: {q.told()}")
    q.click()
    q.d.says({"by": len(ask["by"])})
    time.sleep(0.1)
    say(q.until(chosen=1), "one that is not in the list is none")
    say(q.told()["layouts"] == {"names": LAYOUTS, "on": 0}, f"the layouts are those of the person in front, whoever's password it is: {q.told()['layouts']}")
    q.types("vex")
    q.click()
    q.d.says({"submit": "now"})
    ok = q.until(check="checking") and hc.wait_for(lambda: len(a.approved) > sent, 2, 0.01)
    say(ok and a.approved[-1] == ({"op": "approve", "question": n, "by": 1, "length": 3}, b"vex"), f"and Return is asked for: {a.approved[-1][0]}")
    q.puts(answer="wrong", question=n, seconds=0)
    q.until(check="wrong")
    q.click()
    changes = lambda: [asks for _, asks in a.words if asks["op"] == "change"]
    q.d.says({"choose": "marie"})
    time.sleep(0.2)
    say(not changes() and q.state("stands"), f"somebody else cannot be asked for here: {changes()}")
    # Beside it.
    before = c.win("pointer")
    for state in ("press", "release"):
        hc.told_to(c.ctl, {"cmd": "test_button", "x": q.window[0], "y": q.window[1], "state": state})
    say(c.win("pointer") == before and q.state("stands"), "a press beside it does nothing, and the window has none")

    # By the keys.
    lines = lambda: [l for l in q.d.lines() if "key" in l or "bar" in l or "menu" in l]
    had, sent = len(lines()), len(a.approved)
    q.types("vex")
    c.press(TAB, DOWN, hc.ENTER)
    ok = hc.wait_for(lambda: q.d.answers() and len(lines()) - had >= 3, 2, 0.02)
    say(ok and lines()[had:] == [{"key": "tab"}, {"key": "down"}, {"key": "return"}] and len(a.approved) == sent, f"Tab leaves the field, and Return is then for what it is on: {lines()[had:]}")
    q.d.says({"submit": "now"})
    # (It is told as checking before the service has it in hand.)
    ok = q.until(check="checking") and hc.wait_for(lambda: len(a.approved) > sent, 2, 0.01)
    say(ok and len(a.approved) == sent + 1, f"which may be the button: {q.told()['check']}, {len(a.approved) - sent} sent")
    q.puts(answer="wrong", question=n, seconds=0)
    q.until(check="wrong")
    q.types("vex")
    sent, said = len(a.approved), len(q.words())
    q.click()
    q.d.says({"menu": "open"}, {"submit": "now"})
    hc.wait_for(lambda: c.program()["menu"], 2)
    q.click()
    q.d.says({"menu": "open"}, {"answer": "no"})
    time.sleep(0.2)
    say(len(a.approved) == sent and len(q.words()) == said and q.state("stands"), f"the press that opens its menu is neither Return nor no: {q.words()[said:]}")
    c.press(hc.ESCAPE)
    say(hc.wait_for(lambda: not c.program()["menu"], 2) and q.state("stands"), "Escape closes its menu first")
    q.click()
    q.d.says({"answer": "no"})
    say(q.says({"op": "decline", "question": n, "why": "person"}) and q.is_gone(), f"a press on Cancel is no: {q.words()[-1]}")
    q.ended(n)


def locks(hc, c, q, say, ask, right, secret):
    a = c.accounts
    event = lambda what: hc.told_to(c.ctl, {"cmd": "test_lock", "event": what})
    # (Where the letter Q is, on either layout.)
    by_key = lambda: c.press(hc.KEYS["q"], hc.KEYS["a"], held=(hc.CONTROL, hc.SUPER))

    def is_locked():
        return bool(hc.wait_for(lambda: q.d.answers().get("stage") == "locked", 5, 0.02)) and not q.told()

    def opens():
        c.press(hc.ESCAPE)
        c.type(right)
        c.press(hc.ENTER)
        return bool(hc.wait_for(lambda: q.d.answers().get("stage") == "open", 5, 0.02))

    def away():
        event("away")
        event("front")

    # (With the other layout on: the lock begins with the account's own.)
    for what, does in [("the key that locks", by_key), ("another session in front", away), ("a sleep", lambda: event("sleep")), ("nobody using it", lambda: event("unused"))]:
        n = q.stands(ask)
        q.types(secret)
        c.press(SPACE, held=(hc.CONTROL,))
        is_other = q.until(layouts={"names": LAYOUTS, "on": 1})
        does()
        ok = q.says({"op": "decline", "question": n, "why": "locked"})
        got = ok, is_locked(), q.is_wiped(secret), q.d.told()["typed"], is_other, q.d.told()["layouts"]["on"]
        say(got == (True, True, True, 0, True, 0), f"{what}: it goes, the screen is locked, and neither what was typed nor its layout is the lock's: {got}")
        q.ended(n, "locked")
        say(opens() and q.is_gone(), f"and the lock's own password opens it, with the window as it was: {c.stage()}")

    # With its password out. (At once, and not by the limit for an answer.)
    n, came, asked = q.stands(ask), a.came, len(a.asked)
    q.types(secret)
    c.press(hc.ENTER)
    q.until(check="checking")
    by_key()
    ok = is_locked() and hc.wait_for(lambda: a.came == came + 1, LIMIT_S / 3)
    say(ok and opens() and a.asked[asked:] == [right.encode()], f"locked while it is checked: its connection ends, and the next password is the lock's: {a.came - came}, {c.stage()}")
    # And for a question that is over by then.
    n, came = q.stands(ask), a.came
    q.types("vex")
    c.press(hc.ENTER)
    q.until(check="checking")
    q.ended(n, "time")
    hc.wait_for(lambda: not q.state("stands"), 2)
    by_key()
    ok = is_locked() and hc.wait_for(lambda: a.came == came + 1, LIMIT_S / 3)
    say(ok and opens(), f"the same for an answer that is still to come: {a.came - came}, {c.stage()}")
    # One that is put while it is locked.
    by_key()
    assert is_locked(), "it is not locked"
    n = next(q.numbers)
    q.puts(**{**ask, "question": n})
    say(q.says({"op": "decline", "question": n, "why": "cannot"}) and c.stage() == "locked", f"put while it is locked it is declined: {q.words()[-1]}")
    q.ended(n, "not_shown")
    assert opens(), "it is not open"


def endings(hc, c, q, say, ask, secret):
    a = c.accounts
    # Its picture does not come.
    n, keys, t0 = q.puts_one(ask), c.keys(), time.monotonic()
    ok = q.says({"op": "decline", "question": n, "why": "cannot"})
    took = time.monotonic() - t0
    c.press(hc.KEYS["v"])
    say(ok and took < 2 and c.keys() == keys + 1, f"a program that does not draw it: declined within the service's 2 s, and the window had the keys all the while: {took:.1f} s")
    q.ended(n, "not_shown")
    say(q.is_gone(), "and it goes on")

    # It hangs.
    n = q.stands(ask)
    c.type("v")
    ok = hc.wait_for(lambda: c.program()["late"], 3, 0.02)
    keys = c.keys()
    c.type("wex")
    say(ok and c.keys() == keys and q.until(typed=1), f"a program that hangs: no key counts, and none is the window's: {q.told()}")
    ok = hc.wait_for(lambda: q.state("counts"), 2)
    c.type("vw")
    say(ok and q.until(typed=3), f"it answers, and they do again: {q.told()}")
    c.type("x")
    ok = q.says({"op": "decline", "question": n, "why": "cannot"}, within=9)
    say(ok, f"it hangs on: the program is ended, and the question with it: {q.words()[-1]}")
    is_kept = q.keeps()
    q.program()
    time.sleep(PAUSE)
    say(is_kept and q.is_gone(), f"what is typed on is nobody's, and the window has the keys after: {is_kept}")
    q.ended(n, "not_shown")

    # Its surface goes, and its screen.
    n = q.stands(ask)
    q.types(secret)
    q.d.p(f"layer-unmap {NAME}")
    say(q.says({"op": "decline", "question": n, "why": "cannot"}) and q.lets_go() and q.is_wiped(secret), f"its picture is taken away: {q.words()[-1]}")
    q.d.p("layer-map %s %d %d 20c040 argb" % (NAME, *BLOCK))
    q.ended(n, "not_shown")

    second = hc.ask(c.ctl, {"cmd": "test_screen_add", "width": 800, "height": 600})["output"]
    q.d.p(f"layer-destroy {NAME}")
    q.surface(1)
    hc.told_to(c.ctl, {"cmd": "test_motion", "x": hc.SIZE[0] + 100, "y": 100})
    n = q.stands(ask)
    q.types(secret)
    hc.told_to(c.ctl, {"cmd": "test_screen_remove", "output": second})
    say(q.says({"op": "decline", "question": n, "why": "cannot"}) and q.lets_go() and q.is_wiped(secret), f"its screen goes: {q.words()[-1]}")
    q.d.p(f"layer-destroy {NAME}")
    q.surface(0)
    q.ended(n, "not_shown")

    # Somebody types on for longer than the pause, and then presses.
    n = q.stands(ask)
    q.types("vex")
    entered = lambda: int(c.win("keys").split()[3])
    was = entered()
    q.ended(n, "time")
    hc.wait_for(lambda: not q.state("stands"), 2, 0.005)
    is_kept = q.keeps(gap=PAUSE / 3)
    bar_had, on = c.bar("keys"), layout_of(c)
    c.press(hc.ESCAPE, held=(hc.CONTROL,))
    c.press(SPACE, held=(hc.CONTROL,))
    c.click_window()
    n = c.keys()
    c.type("w")
    ok = hc.wait_for(lambda: c.keys() == n + 1, 2)
    say(is_kept and ok and entered() == was + 1 and c.bar("keys") == bar_had and layout_of(c) == on, f"typed on for longer than that it is nobody's still, the keys for the menu and for the next layout too, and a press of the pointer ends it: {is_kept}, {bool(ok)}, {was} to {entered()}, the bar {bar_had} to {c.bar('keys')}, {on} to {layout_of(c)}")
    # (And that the key does open it, in this very place.)
    c.press(hc.ESCAPE, held=(hc.CONTROL,))
    say(hc.wait_for(lambda: c.bar("keys") != bar_had, 2), "the key for the menu goes to the bar again after it")
    c.click_window()

    # The service goes.
    q.stands(ask)
    q.types(secret)
    said = len(q.words())
    a.stop()
    say(q.lets_go() and q.is_wiped(secret), "the service goes, and the question with it")
    q.service()
    time.sleep(0.2)
    n = len(q.words())
    say(n == said and q.stands(ask), f"nothing is said of it to the next one, which may ask: {q.words()[said:n]}")
    c.press(hc.ESCAPE)
    q.ended(int(q.words()[-1]["question"]))


def moved(hc, c, q, say, ask):
    """A window is moved from the dock as it comes (dock_move.rs)."""
    # (With a zone: one without is a dock that hides.)
    c.bar("layer dock top 400 50 222222 anchor=b exclusive=50 keyboard=none")
    time.sleep(0.2)
    for state in ("press", "release"):
        hc.told_to(c.ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": hc.SIZE[1] - 25, "state": state})
    c.bar("feed-write " + (json.dumps({"move": hc.window(c.ctl)["id"]}) + "\n").encode().hex())
    is_moved = lambda: hc.ask(c.ctl, {"cmd": "info"})["grabs"]["pointer"]
    assert hc.wait_for(is_moved, 2), "no window is moved from the dock"
    at = hc.window(c.ctl)
    n = q.stands(ask)
    is_still = is_moved()
    c.press(RIGHT)
    hc.told_to(c.ctl, {"cmd": "test_motion", "dx": 20, "dy": 20})
    now = hc.window(c.ctl)
    say(not is_still and (now["x"], now["y"]) == (at["x"], at["y"]),
        f"a window that is moved from the dock is put down as it comes, and neither a key nor the pointer moves it: {is_still}, {now['x']},{now['y']} from {at['x']},{at['y']}")
    c.press(hc.ESCAPE)
    q.ended(n)
    c.bar("layer-destroy dock")


def one_layout(hc, c, q, say, ask, config):
    """The person in front has one alone, whatever the administrators have."""
    with open(os.path.join(config, "keyboard.json.new"), "w") as f:
        f.write('{"methods":[]}')
    os.rename(os.path.join(config, "keyboard.json.new"), os.path.join(config, "keyboard.json"))
    assert hc.wait_for(lambda: "layouts" not in q.d.answers(), 5, 0.02), f"the list is told still: {q.d.told()}"
    n = q.stands(ask)
    c.press(SPACE, held=(hc.CONTROL,))
    ok = q.types("vex")
    say(ok and q.told()["layouts"] is None and layout_of(c) == LAYOUTS[0], f"with one layout none is named, and Control-Space does nothing: {q.told()}, {layout_of(c)}")
    c.press(hc.ESCAPE)
    q.ended(n)


def no_room(hc, renderer, target, rt, say, ask):
    """Where no memory may be locked there is no place for a password. (Root may.)"""
    if os.geteuid() == 0:
        return
    limit = resource.getrlimit(resource.RLIMIT_MEMLOCK)
    resource.setrlimit(resource.RLIMIT_MEMLOCK, (0, limit[1]))
    try:
        with hc.lock_draws(renderer, target, rt, "wayland-question-no-room", "vex") as (c, born):
            q = Question(hc, c, born, say)
            q.service(can_lock=False)
            q.program()
            n = next(q.numbers)
            q.puts(**{**ask, "question": n})
            say(q.says({"op": "decline", "question": n, "why": "cannot"}, within=AT_ONCE) and c.stage() == "open", f"with no place for a password it is declined: {q.words()[-1:]}")
    finally:
        resource.setrlimit(resource.RLIMIT_MEMLOCK, limit)


def names(q, say, asks):
    """A question that cannot be said as it is, is not said."""
    a = asks[0]
    person = lambda **p: {"name": "Paul", "user": "paul", **p}
    bad = {
        "nobody who can say yes": {**a, "by": []},
        "no name": {**a, "by": [person(name="")]},
        "a name of 65 letters": {**a, "by": [person(name="a" * 65)]},
        "a name with a line's end": {**a, "people": [person(name="Paul\nAnna")]},
        "a name that turns the rest round": {**a, "people": [person(name="Paul\u202e")]},
        "a sign-in name that is none": {**a, "by": [person(user="../paul")]},
        "a network with no name": {k: v for k, v in {**a, "what": "forget_network"}.items() if k != "thing"},
        "eleven who can say yes": {**a, "by": [person()] * 11},
        "a kind that is not known": {**a, "what": "set_the_time"},
    }
    got = []
    for what, ask in bad.items():
        n = next(q.numbers)
        q.puts(**{**ask, "question": n})
        t0 = time.monotonic()
        if not q.says({"op": "decline", "question": n, "why": "cannot"}) or time.monotonic() - t0 > 1:
            got.append(what)
        q.ended(n, "not_shown")
    say(not got, f"what cannot be said is declined at once: not {got}")
