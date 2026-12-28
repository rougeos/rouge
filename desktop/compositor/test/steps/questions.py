"""T1734: the system's question (questions.rs). The piece whose file says `questions = NAMESPACE` is
told on its feed whether it may show one, says which is up, and the person's press on that surface
makes the waiting start's token good again."""
import json
import os
import socket
import time

SECONDS = (1, 6)

APP = "org.example.Mail"
OTHER = "org.example.Other"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-questions")
    folder, entries = (os.path.join(rt, d) for d in ("shell.d", "entries"))
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    for app in (APP, OTHER):
        open(os.path.join(entries, app + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\nquestions = question\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "questions", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes, boxes = [], []

    def told():
        r = desk("feed")
        states = [s for s in (json.loads(x) for x in json.loads(r)["lines"]) if "question" in s] if r.startswith("{") else []
        return states[-1] if states else None

    def question():
        """Without the count of how often none could be shown (`hidden`)."""
        q = (told() or {}).get("question")
        return None if q is None else {k: v for k, v in q.items() if k != "hidden"}

    def hidden():
        return ((told() or {}).get("question") or {}).get("hidden")

    def opening():
        """The apps told as opening; None before anything was told."""
        state = told()
        return None if state is None else [a["id"] for a in state.get("apps", []) if "opening" in a]

    def becomes(want, what):
        hc.wait_for(lambda: what() == want, 5)
        return what()

    def say(**line):
        return desk("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())

    def click(x, y):
        hc.check(hc.ask(ctl, {"cmd": "test_click", "x": x, "y": y}).get("ok"), f"{renderer}: a click at {x},{y} (set-up) (T1734)")

    def logged(words, times):
        """What the compositor refuses it says in its log: the line was read."""
        def count():
            with open(os.path.join(rt, "questions.log"), errors="replace") as f:
                return sum(words in line for line in f)
        return bool(hc.wait_for(lambda: count() >= times, 5))

    def press_on_bar():
        click(10, 10)

    def press_on_question(after=0.6):
        """Half a second after what was last put there, or `after` seconds."""
        time.sleep(after)
        click(400, 300)

    def start_token(app=APP):
        """As the launcher gets one, at the person's press on it."""
        press_on_bar()
        return desk(f"token last {app}").split()[1]

    def windows():
        return hc.ask(ctl, {"cmd": "windows"})["windows"]

    def focused():
        return [w["id"] for w in windows() if w["focused"]]

    def opens_with(token, env=None):
        """A program with a window, which shows that token: the window. `env`: of a sandbox."""
        before = {w["id"] for w in windows()}
        app = hc.Probe(target, env or cenv)
        probes.append(app)
        app("asked off")
        app("toplevel 200 150 aa5533")
        app(f"activate {token}")
        hc.wait_for(lambda: {w["id"] for w in windows()} - before, 5)
        hc.wait_for(lambda: any(w["focused"] or w["attention"] for w in windows() if w["id"] not in before), 2)
        return next((w for w in windows() if w["id"] not in before), None)

    try:
        desk = hc.ShellProbe(listener)
        desk("layer bar top 800 28 336699 anchor=tlr")
        desk("layer question overlay 200 100 993366")
        other = hc.Probe(target, cenv)
        probes.append(other)
        other("toplevel 300 200 33aa55")
        first = becomes({"mayShow": True}, question)
        hc.check(first == {"mayShow": True}, f"{renderer}: the piece is told that it may show a question, and of none: {first} (T1734)")

        # Between `up` and the card on the screen the person goes on in their window.
        click(400, 390)
        window = focused()
        token = start_token()
        say(question="up", number="0", app=APP, token=token)
        at_first = becomes({"mayShow": True, "up": "0", "asked": True}, question)
        click(400, 390)
        then = becomes({"mayShow": True, "up": "0", "asked": False}, question)
        desk("layer question overlay 200 100 993366 keyboard=exclusive")
        press_on_bar()
        hc.check(window and at_first.get("asked") is True and then.get("asked") is False and focused() == window,
                 f"{renderer}: a press elsewhere before the card is there: not asked, and the card takes no keyboard by itself: {window} {at_first} {then} {focused()} (T1734)")
        say(question="down", number="0")
        becomes({"mayShow": True}, question)
        click(400, 390)

        token = start_token()
        began = becomes([APP], opening)
        say(question="up", number="1", app=APP, token=token)
        up = becomes({"mayShow": True, "up": "1", "asked": True}, question)
        # As the piece does on being told: its surface asks for the keyboard.
        desk("layer question overlay 200 100 993366 keyboard=exclusive")
        hc.wait_for(lambda: focused() == [], 5)
        hc.check(began == [APP] and up == {"mayShow": True, "up": "1", "asked": True} and becomes([], opening) == [] and focused() == [],
                 f"{renderer}: up for a start of the person's press: asked, the card has the keyboard, and its app is not told as opening any more: {began} {up} {opening()} {focused()} (T1734)")

        say(question="up", number="2", app=APP)
        second = becomes({"mayShow": True, "up": "2", "asked": False}, question)
        say(question="up", number="1", app=APP, token=token)
        again = becomes({"mayShow": True, "up": "1", "asked": True}, question)
        hc.check(second == {"mayShow": True, "up": "2", "asked": False} and again == up,
                 f"{renderer}: a new up takes the place of the one that stands: {second} {again} (T1734)")

        refused = "answered with no press"
        say(question="answered", number="1")
        first_refused = logged(refused, 1)
        unpressed = question()
        press_on_bar()
        say(question="answered", number="1")
        hc.check(first_refused and logged(refused, 2) and unpressed == up and becomes({"mayShow": True, "up": "1", "asked": False}, question) == {"mayShow": True, "up": "1", "asked": False},
                 f"{renderer}: answered counts with no press on the question's surface neither before one nor after one on the piece's bar: {unpressed} {question()} (T1734)")

        press_on_question()
        say(question="answered", number="1")
        after = becomes({"mayShow": True}, question)
        renewed = becomes([APP], opening)
        stranger = opens_with(token)
        sandbox = hc.Sandbox(rt, "mail", os.path.join(rt, "questions"), engine="org.example.Sandbox", app=APP)
        boxes.append(sandbox)
        w = opens_with(token, dict(cenv, WAYLAND_DISPLAY=sandbox.path))
        hc.check(after == {"mayShow": True} and renewed == [APP] and stranger and stranger["attention"] and not stranger["focused"],
                 f"{renderer}: answered on the surface: down, the app opens again, and a window of another with the start's token takes no keyboard: {after} {renewed} {stranger} (T1734)")
        hc.check(bool(w and w["focused"] and not w["attention"]),
                 f"{renderer}: a window of the app that was asked about takes it, with the start's token: {w} (T1734)")

        stale = start_token()
        click(700, 500)
        say(question="up", number="3", app=APP, token=stale)
        hc.check(becomes({"mayShow": True, "up": "3", "asked": False}, question) == {"mayShow": True, "up": "3", "asked": False},
                 f"{renderer}: up after the person pressed elsewhere: not asked: {question()} (T1734)")
        say(question="down", number="3")
        hc.check(becomes({"mayShow": True}, question) == {"mayShow": True}, f"{renderer}: down takes it: {question()} (T1734)")
        press_on_question()
        say(question="answered", number="3")
        read = logged(refused, 3)
        unopened = opening()
        # The person is in a window again, below the question's surface: an unasked window takes
        # the keyboard from nobody only where nobody has it.
        click(400, 390)
        busy = next(iter(focused()), None)
        w = opens_with(stale)
        hc.check(read and unopened == [] and busy and w and w["attention"] and not w["focused"],
                 f"{renderer}: a token of a question that went down is as before: {unopened} {busy} {w} (T1734)")

        # A press that already brought its window forward asks for nothing more.
        used = start_token()
        opens_with(used)
        say(question="up", number="5", app=APP, token=used)
        hc.check(becomes({"mayShow": True, "up": "5", "asked": False}, question) == {"mayShow": True, "up": "5", "asked": False},
                 f"{renderer}: up with a token whose press is used: not asked: {question()} (T1734)")
        say(question="down", number="5")
        becomes({"mayShow": True}, question)

        # Another app that opens meanwhile keeps its wait: nobody has the keyboard until it has.
        window = opens_with(start_token())
        had = focused()
        old = start_token()
        start_token(OTHER)
        hc.wait_for(lambda: focused() == [], 5)
        waits = focused()
        say(question="up", number="6", app=APP, token=old)
        becomes({"mayShow": True, "up": "6", "asked": False}, question)
        hc.check(window and had == [window["id"]] and waits == [] and focused() == [],
                 f"{renderer}: a question for an older start ends no other app's wait: {had} {waits} {focused()} (T1734)")
        say(question="down", number="6")
        becomes({"mayShow": True}, question)

        # A question that is down keeps its token no longer than any other: the oldest of a maker goes.
        kept = start_token()
        say(question="up", number="7", app=APP, token=kept)
        becomes({"mayShow": True, "up": "7", "asked": True}, question)
        say(question="down", number="7")
        becomes({"mayShow": True}, question)
        for _ in range(20):
            start_token()
        first_count = hc.ask(ctl, {"cmd": "test_tokens"})["tokens"]
        kept = start_token()
        say(question="up", number="8", app=APP, token=kept)
        becomes({"mayShow": True, "up": "8", "asked": True}, question)
        for _ in range(20):
            start_token()
        held_count = hc.ask(ctl, {"cmd": "test_tokens"})["tokens"]
        say(question="down", number="8")
        becomes({"mayShow": True}, question)
        start_token()
        let_go_count = hc.ask(ctl, {"cmd": "test_tokens"})["tokens"]
        hc.check(held_count == first_count + 1 and let_go_count == first_count,
                 f"{renderer}: a held token is not pushed out, and once down it is: {first_count} {held_count} {let_go_count} (T1734)")

        token = start_token()
        say(question="up", number="4", app=APP, token=token)
        shown = becomes({"mayShow": True, "up": "4", "asked": True}, question)
        count = hidden()
        hc.ask(ctl, {"cmd": "lock"})
        shut = becomes({"mayShow": False, "up": "4", "asked": False}, question)
        hc.ask(ctl, {"cmd": "unlock"})
        opened = becomes({"mayShow": True, "up": "4", "asked": False}, question)
        hc.check(shown.get("asked") is True and shut == {"mayShow": False, "up": "4", "asked": False} and opened == {"mayShow": True, "up": "4", "asked": False} and hidden() == count + 1,
                 f"{renderer}: locked, it may not be shown and nobody asked for it; open again, it may, and the piece is told that it could not be seen: {shown} {shut} {opened} {count} {hidden()} (T1734)")

        def key(code, state=None):
            hc.ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

        say(question="up", number="9", app=APP, token=start_token())
        asked = becomes({"mayShow": True, "up": "9", "asked": True}, question)
        count = hidden()
        # Command held over Tab: an app is being chosen.
        key(125, "press")
        key(15)
        choosing = becomes({"mayShow": False, "up": "9", "asked": False}, question)
        key(125, "release")
        chosen = becomes({"mayShow": True, "up": "9", "asked": False}, question)
        hc.check(asked.get("asked") is True and choosing == {"mayShow": False, "up": "9", "asked": False} and chosen == {"mayShow": True, "up": "9", "asked": False} and hidden() == count + 1,
                 f"{renderer}: none may be shown over a choice in the switcher: {asked} {choosing} {chosen} {count} {hidden()} (T1734)")

        # A press counts half a second after the question was put where the person sees it.
        def too_soon(times):
            press_on_question(after=0)
            say(question="answered", number="11")
            return logged("began too soon", times) and (question() or {}).get("up") == "11"

        say(question="up", number="11", app=APP)
        becomes({"mayShow": True, "up": "11", "asked": False}, question)
        hc.check(too_soon(1), f"{renderer}: a press at once after up is no yes: {question()} (T1734)")
        time.sleep(0.6)
        desk("layer question overlay 200 100 993366")
        hc.check(too_soon(2), f"{renderer}: a press at once after a new surface of the question is drawn is no yes: {question()} (T1734)")
        time.sleep(0.6)
        hc.ask(ctl, {"cmd": "lock"})
        becomes({"mayShow": False, "up": "11", "asked": False}, question)
        hc.ask(ctl, {"cmd": "unlock"})
        becomes({"mayShow": True, "up": "11", "asked": False}, question)
        hc.check(too_soon(3), f"{renderer}: a press at once after the lock opens is no yes: {question()} (T1734)")
        time.sleep(0.6)
        say(question="up", number="11", app=APP)
        hc.check(too_soon(4), f"{renderer}: a press at once after the same question is said again is no yes: {question()} (T1734)")
        press_on_question()
        say(question="answered", number="11")
        hc.check(becomes({"mayShow": True}, question) == {"mayShow": True}, f"{renderer}: a press half a second on is: {question()} (T1734)")

        # Answered while none may be shown: it is over, and nothing is made good again.
        say(question="up", number="10", app=APP, token=start_token())
        becomes({"mayShow": True, "up": "10", "asked": True}, question)
        press_on_question()
        hc.ask(ctl, {"cmd": "lock"})
        say(question="answered", number="10")
        over = becomes({"mayShow": False}, question)
        hc.ask(ctl, {"cmd": "unlock"})
        hc.check(over == {"mayShow": False} and APP not in opening() and logged("while none may be shown", 1),
                 f"{renderer}: answered behind the lock: the question is over and no app opens: {over} {opening()} (T1734)")

        desk("feed-write 780a")
        hc.check(becomes({"mayShow": True}, question) == {"mayShow": True},
                 f"{renderer}: a piece that says what is none of the words is heard no more, and what it said is dropped: {question()} (T1734)")
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
