"""T1734: the system's question (questions.rs). The piece whose file says `questions = NAMESPACE` is
told on its feed whether it may show one, says which is up, and the person's press on that surface
makes the waiting start's token good again."""
import json
import os
import socket
import time

SECONDS = (48, 48)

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
        """Without the count of how often none could be shown (`hidden`) and the last word on a
        press (`judged`)."""
        q = (told() or {}).get("question")
        return None if q is None else {k: v for k, v in q.items() if k not in ("hidden", "judged")}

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

    presses = [0]

    def counts(number):
        """Whether the compositor says that the person's press counts for that question; None with no
        word."""
        presses[0] += 1
        say(question="answered", number=number, press=presses[0])

        def judged():
            return ((told() or {}).get("question") or {}).get("judged") or {}

        hc.wait_for(lambda: judged().get("press") == presses[0], 5)
        return judged().get("counts") if judged().get("press") == presses[0] else None

    def click(x, y):
        hc.check(hc.ask(ctl, {"cmd": "test_click", "x": x, "y": y}).get("ok"), f"{renderer}: a click at {x},{y} (set-up) (T1734)")

    def logged(words, times):
        """What the compositor refuses it says in its log: the line was read."""
        def count():
            with open(os.path.join(rt, "questions.log"), errors="replace") as f:
                return sum(words in line for line in f)
        return bool(hc.wait_for(lambda: count() >= times, 5))

    def press_on_bar():
        """Until the probe has the button: a token it asks for before names an older press."""
        def buttons():
            return int(desk("pointer").split()[3])

        before = buttons()
        click(10, 10)
        hc.check(bool(hc.wait_for(lambda: buttons() > before, 5)), f"{renderer}: the bar has the press (set-up) (T1734)")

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

        first_refused = counts("1") is False
        unpressed = question()
        press_on_bar()
        bar_refused = counts("1") is False
        hc.check(first_refused and bar_refused and unpressed == up and becomes({"mayShow": True, "up": "1", "asked": False}, question) == {"mayShow": True, "up": "1", "asked": False},
                 f"{renderer}: a press counts neither before one on the question's surface nor after one on the piece's bar: {unpressed} {question()} (T1734)")

        press_on_question()
        press_on_bar()
        hc.check(counts("1") is False, f"{renderer}: a press on the question counts no more once another went elsewhere: {question()} (T1734)")
        press_on_question()
        counted = counts("1")
        unsaved = opening()
        hc.check(counted is True and unsaved == [] and (question() or {}).get("up") == "1",
                 f"{renderer}: a press on the question's surface counts, and nothing opens before the yes is said to be saved: {counted} {unsaved} {question()} (T1734)")
        say(question="down", number="1", saved=True)
        after = becomes({"mayShow": True}, question)
        renewed = becomes([APP], opening)
        stranger = opens_with(token)
        sandbox = hc.Sandbox(rt, "mail", os.path.join(rt, "questions"), engine="org.example.Sandbox", app=APP)
        boxes.append(sandbox)
        w = opens_with(token, dict(cenv, WAYLAND_DISPLAY=sandbox.path))
        hc.check(after == {"mayShow": True} and renewed == [APP] and stranger and stranger["attention"] and not stranger["focused"],
                 f"{renderer}: the yes saved: down, the app opens again, and a window of another with the start's token takes no keyboard: {after} {renewed} {stranger} (T1734)")
        hc.check(bool(w and w["focused"] and not w["attention"]),
                 f"{renderer}: a window of the app that was asked about takes it, with the start's token: {w} (T1734)")
        # Gone again: an app with a window is never told as opening.
        probes.pop().close()
        hc.check(bool(hc.wait_for(lambda: w and w["id"] not in [x["id"] for x in windows()], 5)), f"{renderer}: that window is gone (set-up) (T1734)")

        stale = start_token()
        click(700, 500)
        say(question="up", number="3", app=APP, token=stale)
        hc.check(becomes({"mayShow": True, "up": "3", "asked": False}, question) == {"mayShow": True, "up": "3", "asked": False},
                 f"{renderer}: up after the person pressed elsewhere: not asked: {question()} (T1734)")
        say(question="down", number="3")
        hc.check(becomes({"mayShow": True}, question) == {"mayShow": True}, f"{renderer}: down takes it: {question()} (T1734)")
        press_on_question()
        read = counts("3") is False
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
            return counts("11") is False and logged("began too soon", times) and (question() or {}).get("up") == "11"

        say(question="up", number="11", app=APP)
        becomes({"mayShow": True, "up": "11", "asked": False}, question)
        hc.check(too_soon(1), f"{renderer}: a press at once after up is no yes: {question()} (T1734)")
        # A press before the question has settled starts its half second again.
        say(question="up", number="11", app=APP)
        time.sleep(0.3)
        press_on_question(after=0)
        time.sleep(0.25)
        hc.check(too_soon(2), f"{renderer}: half a second after up, but not after a press on it: no yes: {question()} (T1734)")
        time.sleep(0.6)
        desk("layer question overlay 200 100 993366")
        hc.check(too_soon(3), f"{renderer}: a press at once after a new surface of the question is drawn is no yes: {question()} (T1734)")
        time.sleep(0.6)
        hc.ask(ctl, {"cmd": "lock"})
        becomes({"mayShow": False, "up": "11", "asked": False}, question)
        hc.ask(ctl, {"cmd": "unlock"})
        becomes({"mayShow": True, "up": "11", "asked": False}, question)
        hc.check(too_soon(4), f"{renderer}: a press at once after the lock opens is no yes: {question()} (T1734)")
        time.sleep(0.6)
        say(question="up", number="11", app=APP)
        hc.check(too_soon(5), f"{renderer}: a press at once after the same question is said again is no yes: {question()} (T1734)")
        # Another surface above everything lies over it, and takes the pointer in its corner alone.
        desk("layer over overlay 800 600 000000")
        desk("layer-input over 0 0 1 1")
        press_on_question()
        through = counts("11")
        desk("layer-destroy over")
        hc.check(through is True, f"{renderer}: a press on it through a surface that lets the pointer through is one on it: {through} (T2487)")
        # Beside its card it lets the pointer through itself: to a surface that lies under it, as to a window.
        desk("layer under overlay 800 600 000000")
        desk("layer question overlay 200 100 993366")
        desk("layer-input question 0 0 100 100")
        before = int(desk("pointer").split()[3])
        time.sleep(0.6)
        click(450, 300)
        got = bool(hc.wait_for(lambda: int(desk("pointer").split()[3]) > before, 5))
        beside = counts("11")
        desk("layer-destroy under")
        desk("layer question overlay 200 100 993366")
        hc.check(got and beside is False, f"{renderer}: a press beside its card is of what lies under it, and no answer: {got} {beside} (T2487)")
        press_on_question()
        yes = counts("11")
        say(question="down", number="11", saved=True)
        hc.check(yes is True and becomes({"mayShow": True}, question) == {"mayShow": True}, f"{renderer}: a press half a second on is: {question()} (T1734)")

        # Keys on it: what is typed is no answer; a Space on purpose, after a Tab or by itself, and Return are.
        say(question="up", number="12", app=APP, token=start_token())
        becomes({"mayShow": True, "up": "12", "asked": True}, question)
        desk("layer question overlay 200 100 993366 keyboard=exclusive")
        hc.wait_for(lambda: focused() == [], 5)

        def keys(*codes):
            """`codes` one right after another, more than a second after what was last pressed; whether the last counts."""
            time.sleep(1.2)
            for code in codes:
                key(code)
            return counts("12")

        letter, space, tab, enter, escape = 30, 57, 15, 28, 1
        typed = [keys(letter, space), keys(letter, letter)]
        meant = [keys(space), keys(letter, tab, space), keys(letter, enter), keys(letter, escape)]
        hc.check(typed == [False, False] and meant == [True, True, True, True] and logged("the key was typing", 2),
                 f"{renderer}: a key of typing is no answer; a Space by itself or after Tab, Return and Escape are: {typed} {meant} (T1734)")
        desk("layer question overlay 200 100 993366")
        say(question="down", number="12")
        becomes({"mayShow": True}, question)

        say(question="up", number="13", app=APP, token=start_token())
        becomes({"mayShow": True, "up": "13", "asked": True}, question)
        press_on_bar()
        say(question="down", number="13", saved=True)
        over = becomes({"mayShow": True}, question)
        hc.check(over == {"mayShow": True} and APP not in opening(),
                 f"{renderer}: saved with no press that counted opens no app: {over} {opening()} (T1734)")

        # Behind the lock no press counts, and a yes said to be saved then opens nothing.
        say(question="up", number="10", app=APP, token=start_token())
        becomes({"mayShow": True, "up": "10", "asked": True}, question)
        press_on_question()
        hc.ask(ctl, {"cmd": "lock"})
        behind = counts("10")
        stands = (question() or {}).get("up")
        say(question="down", number="10", saved=True)
        over = becomes({"mayShow": False}, question)
        hc.ask(ctl, {"cmd": "unlock"})
        hc.check(behind is False and stands == "10" and over == {"mayShow": False} and APP not in opening(),
                 f"{renderer}: behind the lock no press counts, and a yes with no press that counted opens no app: {behind} {stands} {over} {opening()} (T1734)")

        # T2572: a start that nobody pressed for (a command, another program) has no token. The yes to its
        # question is a press for that app: the first window of its sandbox takes it, once.
        def sandbox_of(name, app):
            box = hc.Sandbox(rt, name, os.path.join(rt, "questions"), engine="org.flatpak", app=app)
            boxes.append(box)
            return dict(cenv, WAYLAND_DISPLAY=box.path)

        mail, stranger = sandbox_of("started", APP), sandbox_of("started-other", OTHER)

        def opens(env):
            """A program with a window, which shows no token: the window, and it is closed again."""
            before = {w["id"] for w in windows()}
            app = hc.Probe(target, env)
            app("asked off")
            app("toplevel 200 150 aa5533")
            hc.wait_for(lambda: {w["id"] for w in windows()} - before, 5)
            hc.wait_for(lambda: any(w["focused"] or w["attention"] for w in windows() if w["id"] not in before), 2)
            w = next((w for w in windows() if w["id"] not in before), None)
            app.close()
            hc.check(bool(hc.wait_for(lambda: not {x["id"] for x in windows()} - before, 5)), f"{renderer}: that window is gone (set-up) (T2572)")
            return w

        def in_front(w):
            return bool(w and w["focused"] and not w["attention"])

        def behind(w):
            return bool(w and w["attention"] and not w["focused"])

        def question_of_a_command(number, saved):
            """The person is in a window, the question comes by itself, and they press on it."""
            click(400, 390)
            hc.check(bool(hc.wait_for(lambda: focused(), 5)), f"{renderer}: the person is in a window (set-up) (T2572)")
            say(question="up", number=number, app=APP)
            becomes({"mayShow": True, "up": number, "asked": False}, question)
            press_on_question()
            hc.check(counts(number) is True, f"{renderer}: the press on the question counts (set-up) (T2572)")
            say(question="down", number=number, **({"saved": True} if saved else {}))
            becomes({"mayShow": True}, question)

        click(400, 390)
        w = opens(mail)
        hc.check(behind(w), f"{renderer}: a start with no question opens behind: {w} (T2572)")

        question_of_a_command("30", saved=True)
        other_one = opens(stranger)
        first_one = opens(mail)
        click(400, 390)
        second_one = opens(mail)
        hc.check(behind(other_one), f"{renderer}: after a yes, a window of another app stays behind: {other_one} (T2572)")
        hc.check(in_front(first_one), f"{renderer}: after a yes to the question of a start with no token, the app's window comes to the front: {first_one} (T2572)")
        hc.check(behind(second_one), f"{renderer}: the press counts once: {second_one} (T2572)")

        question_of_a_command("31", saved=False)
        w = opens(mail)
        hc.check(behind(w), f"{renderer}: a question that goes with no yes kept brings nothing forward: {w} (T2572)")

        question_of_a_command("32", saved=True)
        click(400, 390)
        w = opens(mail)
        hc.check(behind(w), f"{renderer}: the person pressed elsewhere since the yes: the app's window stays behind: {w} (T2572)")

        question_of_a_command("33", saved=True)
        time.sleep(10.5)
        w = opens(mail)
        hc.check(behind(w), f"{renderer}: a window long after the yes stays behind: {w} (T2572)")

        # T2540: the card can be moved. As the shell's: a surface over the whole screen that takes
        # the pointer on its card alone, which is in the middle here.
        desk("layer-destroy question")
        # A bar that keeps its room, as the menu bar does.
        desk("layer menu top 800 28 112233 anchor=tlr exclusive=28")
        desk("layer question overlay 0 0 993366 anchor=tblr exclusive=-1")
        desk("layer-input question 300 250 200 100")

        def button(x, y, state):
            hc.check(hc.ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": state}).get("ok"), f"{renderer}: a {state} at {x},{y} (set-up) (T2540)")

        def motion(x, y):
            hc.check(hc.ask(ctl, {"cmd": "test_motion", "x": x, "y": y}).get("ok"), f"{renderer}: the pointer to {x},{y} (set-up) (T2540)")

        def origin(x, y):
            """Where the question's surface begins, read by the pointer at that point of the screen, which
            is to be on its card. None where it is not: what the pointer had before is then read."""
            seen = []
            for by in (0, 3):
                motion(x - by, y - by)
                at = desk("pointer").split()
                seen.append([x - by - int(at[5]), y - by - int(at[6])])
            return seen[0] if seen[0] == seen[1] else None

        def drag(number, start, to):
            """A press on the card, the piece's word that it was on an empty part, and the pointer to `to`."""
            motion(*start)
            before, left = int(desk("pointer").split()[3]), desk("leaves")
            button(*start, "press")
            hc.check(bool(hc.wait_for(lambda: int(desk("pointer").split()[3]) > before, 5)), f"{renderer}: the card has the press (set-up) (T2540)")
            say(question="move", number=number)
            hc.check(bool(hc.wait_for(lambda: desk("leaves") != left, 5)), f"{renderer}: the compositor takes the pointer for the move: {left} {desk('leaves')} (T2540)")
            motion(*to)

        say(question="up", number="20", app=APP)
        becomes({"mayShow": True, "up": "20", "asked": False}, question)
        time.sleep(0.6)
        drag("20", (400, 300), (500, 340))
        button(500, 340, "release")
        went = origin(450, 340)
        hc.check(went == [100, 40], f"{renderer}: a press that the piece calls a move takes the card along: {went} (T2540)")
        dragged = counts("20")
        hc.check(dragged is False, f"{renderer}: the press of a move answers nothing: {dragged} (T2540)")
        click(500, 340)
        yes = counts("20")
        hc.check(yes is True, f"{renderer}: a press on the card where it is now counts, as soon as before: {yes} (T2540)")
        desk("layer-input question 300 250 200 100")
        kept = origin(450, 340)
        hc.check(kept == [100, 40], f"{renderer}: a commit of the surface leaves it where the person put it: {kept} (T2540)")

        drag("20", (500, 340), (0, 0))
        button(0, 0, "release")
        first = origin(100, 78)
        drag("20", (100, 78), (799, 599))
        button(799, 599, "release")
        second = origin(700, 550)
        hc.check(first == [-300, -222] and second == [300, 250],
                 f"{renderer}: past each edge the card stays whole on the screen, under the bar: {first} {second} (T2540)")

        say(question="up", number="21", app=APP)
        becomes({"mayShow": True, "up": "21", "asked": False}, question)
        middle = origin(400, 300)
        hc.check(middle == [0, 0], f"{renderer}: the next question is in the middle again: {middle} (T2540)")
        # A word that comes when the button is up again, and one of another question, move nothing.
        click(400, 300)
        say(question="move", number="21")
        motion(450, 320)
        button(400, 300, "press")
        say(question="move", number="20")
        time.sleep(0.3)
        motion(450, 320)
        button(450, 320, "release")
        stayed = origin(400, 300)
        hc.check(stayed == [0, 0], f"{renderer}: no move without the button held on this question's card: {stayed} (T2540)")
        say(question="down", number="21")
        becomes({"mayShow": True}, question)
        desk("layer-destroy menu")

        say(question="up", number="12", app=APP)
        stands = becomes({"mayShow": True, "up": "12", "asked": False}, question)
        desk("feed-write 780a")
        hc.check(stands.get("up") == "12" and becomes({"mayShow": True}, question) == {"mayShow": True},
                 f"{renderer}: a piece that says what is none of the words is heard no more, and what it said is dropped: {question()} (T1734)")
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
