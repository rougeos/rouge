"""T1734: the system's question (questions.rs). The piece whose file says `questions = NAMESPACE` is
told on its feed whether it may show one, says which is up, and the person's press on that surface
makes the waiting start's token good again."""
import json
import os
import socket

SECONDS = (1, 6)

APP = "org.example.Mail"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-questions")
    folder, entries = (os.path.join(rt, d) for d in ("shell.d", "entries"))
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    open(os.path.join(entries, APP + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\nquestions = question\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "questions", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes = []

    def told():
        r = desk("feed")
        states = [s for s in (json.loads(x) for x in json.loads(r)["lines"]) if "question" in s] if r.startswith("{") else []
        return states[-1] if states else None

    def question():
        return (told() or {}).get("question")

    def opening():
        return [a["id"] for a in (told() or {}).get("apps", []) if "opening" in a]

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

    def press_on_question():
        click(400, 300)

    def start_token():
        """As the launcher gets one, at the person's press on it."""
        press_on_bar()
        return desk(f"token last {APP}").split()[1]

    def windows():
        return hc.ask(ctl, {"cmd": "windows"})["windows"]

    def opens_with(token):
        """A program with a window, which shows that token: the window."""
        before = {w["id"] for w in windows()}
        app = hc.Probe(target, cenv)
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

        token = start_token()
        began = becomes([APP], opening)
        say(question="up", number="1", app=APP, token=token)
        up = becomes({"mayShow": True, "up": "1", "asked": True}, question)
        hc.check(began == [APP] and up == {"mayShow": True, "up": "1", "asked": True} and becomes([], opening) == [],
                 f"{renderer}: up for a start of the person's press: asked, and its app is not told as opening any more: {began} {up} {opening()} (T1734)")

        say(question="up", number="2", app=APP)
        hc.check(logged("a question is not taken", 1) and question() == up, f"{renderer}: a second question up replaces nothing: {question()} (T1734)")

        refused = "answered with no press"
        say(question="answered", number="1")
        first_refused = logged(refused, 1)
        unpressed = question()
        press_on_bar()
        say(question="answered", number="1")
        hc.check(first_refused and logged(refused, 2) and unpressed == up and question().get("up") == "1",
                 f"{renderer}: answered counts with no press on the question's surface neither before one nor after one on the piece's bar: {unpressed} {question()} (T1734)")

        press_on_question()
        say(question="answered", number="1")
        after = becomes({"mayShow": True}, question)
        again = becomes([APP], opening)
        w = opens_with(token)
        hc.check(after == {"mayShow": True} and again == [APP] and w and w["focused"] and not w["attention"],
                 f"{renderer}: answered on the surface: down, the app opens again, and its window with the start's token takes the keyboard: {after} {again} {w} (T1734)")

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
        busy = next((w["id"] for w in windows() if w["focused"]), None)
        w = opens_with(stale)
        hc.check(read and unopened == [] and busy and w and w["attention"] and not w["focused"],
                 f"{renderer}: a token of a question that went down is as before: {unopened} {busy} {w} (T1734)")

        token = start_token()
        say(question="up", number="4", app=APP, token=token)
        becomes({"mayShow": True, "up": "4", "asked": True}, question)
        hc.ask(ctl, {"cmd": "lock"})
        shut = becomes({"mayShow": False, "up": "4", "asked": False}, question)
        hc.ask(ctl, {"cmd": "unlock"})
        opened = becomes({"mayShow": True, "up": "4", "asked": False}, question)
        hc.check(shut == {"mayShow": False, "up": "4", "asked": False} and opened == {"mayShow": True, "up": "4", "asked": False},
                 f"{renderer}: locked, it may not be shown and nobody asked for it; open again, it may: {shut} {opened} (T1734)")

        def key(code, state=None):
            hc.ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

        # Command held over Tab: an app is being chosen.
        key(125, "press")
        key(15)
        choosing = becomes({"mayShow": False, "up": "4", "asked": False}, question)
        key(125, "release")
        chosen = becomes({"mayShow": True, "up": "4", "asked": False}, question)
        hc.check(choosing == {"mayShow": False, "up": "4", "asked": False} and chosen == {"mayShow": True, "up": "4", "asked": False},
                 f"{renderer}: none may be shown over a choice in the switcher: {choosing} {chosen} (T1734)")

        desk("feed-write 780a")
        hc.check(becomes({"mayShow": True}, question) == {"mayShow": True},
                 f"{renderer}: a piece that says what is none of the words is heard no more, and what it said is dropped: {question()} (T1734)")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
