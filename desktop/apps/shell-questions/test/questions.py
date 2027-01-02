#!/usr/bin/env python3
"""The system's question in the desktop's one program, under our compositor (T1734), over a stand-in
for com.rougeos.Permissions:

- in an image whose ceiling asks nothing, nothing connects and there is no surface;
- a question is one card in the middle of the screen; the service is told Shown once; a press that
  comes at once does nothing, and one half a second on is the answer, with the switches as set;
- after the person's yes the compositor is told: the app opens again, and nobody has the keyboard (that
  the start's token then opens that app's window is the compositor's check, test/steps/questions.py);
- a start the person did not press for leaves the keyboard where it was;
- Return answers only where nothing is warned of; Escape closes and keeps nothing;
- nothing is shown, and the service is told nothing, while the screen is locked;
- what assistive technology asks of the card or the notice, a press or the focus, leaves all as it is, and
  a sentence says which key does it, or that a click does where no key leads; the next key goes where the
  person's own focus was;
- a question that comes by itself is said once, a second after it came, with no word of the app's: not one
  that takes the keyboard, nor one that goes sooner; and a reader that starts later is told nothing by itself;
- a screen reader is told whose question it is, what the card says with the app's own words last, and of
  each control as it gets the keyboard;
- one thing asked alone takes no keyboard, and Don't Allow is a no that is sent; the desktop shows blurred
  behind its card, and with the compositor's blur off the card is opaque;
- the card goes when the service takes the question back, also while an answer is under way;
- a Shown that is refused leaves the card to the next word of the watch; an answer with no reply says
  that nothing was saved;
- when the desktop's program ends while a question stands, the next one draws it and takes the answer;
- the card is dragged by a part that is no control, stays whole on the screen under the menu bar, and a drag
  is no answer; the desktop shows blurred behind it;
- with long texts on a screen of 360 x 480, the card, its warnings and both buttons are in sight;
- where the service says that it takes each folder, each folder asked for has a row and a switch of its
  own and the answer names them all (T2891); else several folders are one row that names them all, with
  one switch, and the answer names none. A cut row says its whole name to assistive technology and in a
  tooltip under the pointer; from the seventh row the list scrolls, with the wheel and with Tab. Tab
  reaches every switch in order, brings it into sight and ends on the buttons.

The desktop is the one of kit/tests/lib/desktop.py.

    python3 ../desktop/apps/shell-questions/test/questions.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, signal, socket, struct, subprocess, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from atspi import Announced, Client, said  # noqa: E402
from checks import check, failures, not_judged  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import pixel  # noqa: E402
from sway import window  # noqa: E402
import desktop as fixture  # noqa: E402
from desktop import BUNDLE, Desktop, ask_ok, Window  # noqa: E402

WIDTH, HEIGHT = 1200, 800
ENTER, ESC, TAB, SPACE = 28, 1, 15, 57
MAIL = "org.example.Mail"
NAME = "com.rougeos.Permissions"


class Service:
    """In the place of rouge-permissions: asks what the check puts in and notes each call."""

    def __init__(self, path):
        os.makedirs(os.path.dirname(path), mode=0o700)
        self.question, self.calls, self.connections, self.watcher, self.lock = None, [], 0, None, threading.Lock()
        # The calls of who records (`Uses`, the bar's sign, T110): the same program's, on the same socket, whether
        # or not it asks anything. Counted apart, so that `calls` holds those about questions.
        self.uses = 0
        # Per method, what the next call of it gets instead of done: an error's reply, the end of the
        # call with none, or no answer until the check gives one (`held`).
        self.next, self.held = {}, []
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(path)
        self.listener.listen(8)
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        while True:
            try:
                caller, _ = self.listener.accept()
            except OSError:
                return
            self.connections += 1
            threading.Thread(target=self.answer, args=(caller,), daemon=True).start()

    def answer(self, caller):
        said = b""
        while not said.endswith(b"\0"):
            piece = caller.recv(4096)
            if not piece:
                return
            said += piece
        call = json.loads(said[:-1])
        method, parameters = call["method"].rsplit(".", 1)[1], call.get("parameters") or {}
        if method == "Watch":
            with self.lock:
                self.watcher = caller
                self.tell()
            return
        if method == "Uses":
            self.uses += 1
        else:
            self.calls.append((method, parameters, time.monotonic()))
        how = self.next.pop(method, None)
        if how == "hold":
            self.held.append(caller)
            return
        if how == "no-reply":
            caller.close()
            return
        if how == "refuse":
            reply(caller, {"error": NAME + ".Failed", "parameters": {}})
            caller.close()
            return
        reply(caller, {"parameters": {}})
        caller.close()
        if method in ("Answer", "Close"):
            self.ask(None)

    def tell(self):
        reply(self.watcher, {"parameters": {} if self.question is None else {"question": self.question}, "continues": True})

    def ask(self, question):
        with self.lock:
            self.question = question
            if self.watcher:
                self.tell()

    def watched_by(self):
        """The process that has the watch."""
        return struct.unpack("3i", self.watcher.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))[0]

    def of(self, method, number):
        return [(p, at) for m, p, at in self.calls if m == method and p.get("number") == number]


def reply(caller, message):
    try:
        caller.sendall(json.dumps(message).encode() + b"\0")
    except OSError:
        pass


def question(number, token=None, **partial):
    return {"number": number, "kind": "first", "id": MAIL, "name": "Mail", "name_from": "source", "source": "Flathub",
            "maker": "confirmed", "publisher": "mail.example", "risks": [], "running": False,
            **({"token": token} if token else {}),
            "permissions": [{"word": "files", "on": True}, {"word": "notifications", "on": False}], **partial}


class Questions:
    def __init__(self, ceiling):
        self.opened = []
        env = {}

        def prepare(desktop):
            desktop.install(MAIL, "Mail")
            with open(desktop.at("ceiling"), "w") as f:
                f.write(ceiling)
            env["ROUGE_PERMISSIONS_CEILING"] = desktop.at("ceiling")
            self.service = Service(desktop.at("rouge-permissions", "questions"))

        self.d = Desktop(BUNDLE, env, prepare=prepare)

    def surface(self):
        return self.d.node("question-surface")

    def comes(self):
        return bool(wait_for(self.surface, 8, 0.02))

    def goes(self):
        return bool(wait_for(lambda: self.surface() is None, 5, 0.02))

    def program(self):
        """The processes under the check's compositor: the desktop's, and no one else's."""
        rows = [line.split() for line in subprocess.run(["ps", "-eo", "pid=,ppid="], capture_output=True, text=True, check=True).stdout.splitlines()]
        found = [self.d.p.pid]
        for parent in found:
            found += [int(pid) for pid, ppid in rows if int(ppid) == parent]
        return found[1:]

    def click(self, x, y):
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": x, "y": y})

    def press(self, id):
        """A real press in the middle of the card's element `id`. The card's surface is the whole
        screen (`in_the_middle` says so), so an element's place in it is its place on the screen."""
        x, y, w, h = self.d.node(id)["bounds"]
        self.click(round(x + w / 2), round(y + h / 2))

    def in_the_middle(self):
        surface, card = self.surface(), self.d.node("question-card")
        if not surface or not card:
            return False, {"surface": surface, "card": card}
        x, y, w, h = card["bounds"]
        seen = {"surface": surface["bounds"], "card": card["bounds"]}
        return surface["bounds"] == [0, 0, WIDTH, HEIGHT] and w < WIDTH and abs(x + w / 2 - WIDTH / 2) <= 1 and abs(y + h / 2 - HEIGHT / 2) <= 1, seen

    def states(self, id):
        return (self.d.node(id) or {}).get("states") or []

    def token(self):
        """A token for a press of the person's, on the bare bar."""
        self.click(200, 14)
        return ask(self.d.ctl, {"cmd": "test_token"})["token"]

    def focused(self):
        return self.d.focused()

    def windows(self):
        return ask(self.d.ctl, {"cmd": "windows"})["windows"]

    def shown(self, number):
        return bool(wait_for(lambda: self.service.of("Shown", number), 8, 0.02))

    def stop(self, name):
        for w in self.opened:
            w.stop()
        self.d.stop(name)


def switched_off():
    q = Questions("rouge-flatpak-ceiling 1\nshared network\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(q.d.is_ready())
        q.service.ask(question("1"))
        # What should not come has no end to wait for: the time a connection and a card take, many times over.
        time.sleep(3)
        # (A connection that is not one of those for who records.)
        others = q.service.connections - q.service.uses
        check("questions.off-nothing-connects-and-no-surface", up and others == 0 and q.surface() is None and not q.service.calls,
              {"up": up, "connections but who records'": others, "calls": q.service.calls, "surface": q.surface()})
    finally:
        q.stop("questions-off")


def switched_on():
    q = Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        q.opened.append(window(q.d.ours))
        mine = wait_for(q.focused, 10)
        check("questions.watches-and-shows-nothing-unasked", up and bool(mine) and q.surface() is None and not q.service.calls,
              {"up": up, "focused": mine, "calls": q.service.calls})

        # A start the person pressed for: the card, Shown, and a press that comes at once.
        token = q.token()
        q.service.ask(question("1", token))
        came, shown = q.comes(), q.shown("1")
        middle = q.in_the_middle()
        q.press("question-answer")
        early = time.monotonic()
        time.sleep(0.8)
        at_shown = q.service.of("Shown", "1")[0][1] if shown else 0
        check("questions.a-press-at-once-does-nothing", came and shown and early - at_shown < 0.4 and not q.service.of("Answer", "1") and q.surface() is not None,
              {"came": came, "shown": shown, "ms_after_shown": round((early - at_shown) * 1000), "calls": [c[:2] for c in q.service.calls]})
        check("questions.in-the-middle-of-the-screen", *middle)
        q.press("question-notifications-switch")
        on = bool(wait_for(lambda: "checked" in q.states("question-notifications-switch"), 3))
        q.press("question-answer")
        gone = q.goes()
        answers = [p["answers"] for p, _ in q.service.of("Answer", "1")]
        check("questions.a-press-half-a-second-on-is-the-answer",
              on and gone and answers == [[{"word": "files", "yes": True}, {"word": "notifications", "yes": True}]] and len(q.service.of("Shown", "1")) == 1,
              {"switch": on, "gone": gone, "answers": answers, "states": q.states("question-notifications-switch")})

        # The compositor was told: the app opens again, and the keyboard goes to nobody until it has.
        time.sleep(0.5)
        check("questions.the-yes-is-told-to-the-compositor", q.focused() == [], {"focused": q.focused(), "was": mine})

        # A start nobody pressed for: the person is elsewhere by now.
        stale = q.token()
        ask_ok(q.d.ctl, {"cmd": "test_focus", "id": mine[0]})
        at = next(w for w in q.windows() if w["id"] == mine[0])
        q.click(at["x"] + at["width"] // 2, at["y"] + at["height"] - 20)
        had = q.focused()
        q.service.ask(question("2", stale))
        came, shown = q.comes(), q.shown("2")
        time.sleep(0.8)
        # A card with the keyboard would close at this.
        q.d.key(ESC)
        time.sleep(0.5)
        check("questions.unasked-leaves-the-keyboard", came and shown and bool(had) and not q.service.of("Close", "2") and q.surface() is not None,
              {"came": came, "shown": shown, "had": had, "focused": q.focused(), "calls": [c[:2] for c in q.service.calls[-3:]]})
        # A press beside the card goes to what is under it: the bar's clock opens the column.
        x, y, w, h = q.d.node("menu-bar-clock")["bounds"]
        q.click(round(x + w / 2), round(y + h / 2))
        opened = bool(wait_for(lambda: q.d.node("control-center"), 5, 0.05))
        check("questions.a-press-beside-the-card-goes-under-it", opened and q.surface() is not None and not q.service.of("Answer", "2"), {"column": opened})
        time.sleep(0.6)
        q.d.key(ESC)
        wait_for(lambda: q.d.node("control-center") is None, 5, 0.05)
        q.service.ask(None)
        check("questions.goes-when-taken-back", q.goes() and not q.service.of("Answer", "2") and not q.service.of("Close", "2"), {"calls": [c[:2] for c in q.service.calls]})

        # Something to warn of, at a confirmed maker: Return is not an answer; Escape closes.
        q.service.ask(question("3", q.token(), publisher=None, risks=["unknown-source"]))
        came, shown = q.comes(), q.shown("3")
        time.sleep(0.8)
        q.d.key(ENTER)
        time.sleep(0.5)
        check("questions.return-is-no-answer-with-a-risk", came and shown and not q.service.of("Answer", "3") and q.surface() is not None,
              {"came": came, "calls": [c[:2] for c in q.service.calls]})
        # Nothing was pressed on this card yet, which would give it the keyboard. It gives its first control
        # the focus, with the keyboard or without: a Tab moves that on only if the surface has the keyboard.
        stops = ("question-files-switch", "question-notifications-switch", "question-close", "question-answer")
        at = lambda: next((s for s in stops if "focused" in q.states(s)), None)
        first = wait_for(at, 3)
        q.d.key(TAB)
        reached = wait_for(lambda: at() not in (None, first), 3)
        check("questions.asked-takes-the-keyboard", bool(first) and bool(reached), {"first": first, "after a Tab": at()})
        q.d.key(ESC)
        check("questions.escape-closes", q.goes() and len(q.service.of("Close", "3")) == 1 and not q.service.of("Answer", "3"), {"calls": [c[:2] for c in q.service.calls]})

        # Nothing to warn of: Return answers.
        # Held from before the half second, a button and then Return (which the keyboard repeats), answer nothing.
        def key(state):
            ask_ok(q.d.ctl, {"cmd": "test_key", "code": ENTER, "state": state})

        q.service.ask(question("8", q.token()))
        came, shown = q.comes(), q.shown("8")
        x, y, w, h = q.d.node("question-answer")["bounds"]
        at = {"cmd": "test_button", "x": round(x + w / 2), "y": round(y + h / 2)}
        ask_ok(q.d.ctl, {**at, "state": "press"})
        time.sleep(1.0)
        ask_ok(q.d.ctl, {**at, "state": "release"})
        time.sleep(0.3)
        check("questions.a-button-held-from-before-answers-nothing", came and shown and not q.service.of("Answer", "8"), {"came": came, "shown": shown, "answers": len(q.service.of("Answer", "8"))})
        q.service.ask(None)
        q.goes()
        q.service.ask(None)
        q.goes()
        # A press at once on a program that then stands still, so that it reads it late and takes it
        # for a late one: the compositor knows when it began.
        q.service.ask(question("10", q.token()))
        came, shown = q.comes(), q.shown("10")
        x, y, w, h = q.d.node("question-answer")["bounds"]
        pids = q.program()
        for pid in pids:
            os.kill(pid, signal.SIGSTOP)
        try:
            q.click(round(x + w / 2), round(y + h / 2))
            time.sleep(0.7)
        finally:
            for pid in pids:
                os.kill(pid, signal.SIGCONT)
        time.sleep(1.0)
        check("questions.a-press-read-late-saves-nothing", came and shown and bool(pids) and not q.service.of("Answer", "10") and q.surface() is not None,
              {"came": came, "shown": shown, "processes": len(pids), "answers": len(q.service.of("Answer", "10"))})
        q.service.ask(None)
        q.goes()
        q.service.ask(question("9", q.token()))
        came, shown = q.comes(), q.shown("9")
        key("press")
        time.sleep(1.5)
        key("release")
        time.sleep(0.3)
        check("questions.return-held-from-before-answers-nothing", came and shown and not q.service.of("Answer", "9"), {"came": came, "shown": shown, "answers": len(q.service.of("Answer", "9"))})
        # Space, with when its press is told: as it goes down or as it is let go.
        for _ in range(6):
            if "focused" in q.states("question-answer"):
                break
            q.d.key(TAB)
            time.sleep(0.1)
        ask_ok(q.d.ctl, {"cmd": "test_key", "code": SPACE, "state": "press"})
        time.sleep(0.3)
        while_down = len(q.service.of("Answer", "9"))
        ask_ok(q.d.ctl, {"cmd": "test_key", "code": SPACE, "state": "release"})
        answered = bool(wait_for(lambda: len(q.service.of("Answer", "9")) == 1, 5))
        check("questions.space-answers", answered, {"answered_while_held": while_down})

        q.service.ask(question("4", q.token()))
        came, shown = q.comes(), q.shown("4")
        time.sleep(0.8)
        q.d.key(ENTER)
        check("questions.return-answers-without-a-risk", came and shown and q.goes() and len(q.service.of("Answer", "4")) == 1, {"calls": [c[:2] for c in q.service.calls]})

        # Behind the lock.
        ask_ok(q.d.ctl, {"cmd": "lock"})
        q.service.ask(question("5"))
        time.sleep(2)
        unseen = q.surface() is None and not q.service.of("Shown", "5")
        ask_ok(q.d.ctl, {"cmd": "unlock"})
        came, shown = q.comes(), q.shown("5")
        check("questions.not-over-the-lock", unseen and came and shown, {"unseen_while_locked": unseen, "came": came, "shown": shown})

        # One thing the app wants now: it takes no keyboard, also at a press's token, and Don't Allow is a no.
        q.service.ask(None)
        q.goes()
        had = q.focused()
        q.service.ask(question("6", q.token(), kind="alone", permissions=[{"word": "microphone", "on": False}]))
        came, shown = q.comes(), q.shown("6")
        time.sleep(0.8)
        # Escape would be a no if the notice had the keyboard.
        q.d.key(ESC)
        time.sleep(0.5)
        kept = not q.service.of("Close", "6")
        x, y, w, h = (q.d.node("question-card") or {"bounds": [0, 0, 0, 0]})["bounds"]
        check("questions.one-thing-alone-is-in-the-corner", w > 0 and x + w == WIDTH - 12 and y == 40, {"card": [x, y, w, h]})
        # The desktop shows blurred behind it (T2491), here a window of blocks of color. Under its buttons is room.
        client = Window(q.d, "behind", (WIDTH, 700), "02000000")
        behind = wait_for(lambda: next((w for w in q.windows() if w["app_id"] == "behind" and w["mapped"]), None), 10)
        is_behind = behind["x"] <= x and behind["x"] + behind["width"] >= x + w and behind["y"] + 8 <= y + h
        is_blurred, how = fixture.blur_behind(q.d, "question", [x, y, w, h, 14], (x, y), round(h) - 6)
        check("questions.desktop-blurred-behind", is_behind and is_blurred, {"window": behind, **how})
        client.close()
        q.press("question-close")
        answers = bool(wait_for(lambda: q.service.of("Answer", "6"), 5))
        check("questions.one-thing-alone", came and shown and bool(had) and kept and answers and q.service.of("Answer", "6")[0][0]["answers"] == [{"word": "microphone", "yes": False}],
              {"came": came, "had": had, "kept": kept, "calls": [c[:2] for c in q.service.calls[-3:]]})

        # Shown refused: no card until the watch speaks again.
        q.service.ask(None)
        q.goes()
        q.service.next["Shown"] = "refuse"
        q.service.ask(question("7", q.token()))
        told, gone = q.shown("7"), q.goes()
        q.service.tell()
        back = q.comes() and bool(wait_for(lambda: len(q.service.of("Shown", "7")) == 2, 5))
        check("questions.a-refused-shown-is-told-again-by-the-watch", told and gone and back, {"told": told, "gone": gone, "back": back})

        # No reply to the answer: it says that nothing was saved, and stands.
        time.sleep(0.8)
        q.service.next["Answer"] = "no-reply"
        q.press("question-answer")
        said = bool(wait_for(lambda: q.d.node("question-failed"), 5))
        check("questions.no-reply-says-not-saved", said and q.surface() is not None, {"said": said, "calls": [c[:2] for c in q.service.calls[-3:]]})

        # Taken back while the answer is under way: the card goes at once.
        q.service.next["Answer"] = "hold"
        q.press("question-answer")
        under_way = bool(wait_for(lambda: len(q.service.of("Answer", "7")) == 2, 5))
        q.service.ask(None)
        gone = q.goes()
        check("questions.goes-while-an-answer-is-under-way", under_way and gone, {"under_way": under_way, "gone": gone})

        # The desktop's program ends while a question stands: the start goes on waiting, and the next
        # program draws the question and takes the answer (T2422).
        q.service.ask(question("11", q.token()))
        came, shown, first = q.comes(), q.shown("11"), q.service.watched_by()
        os.kill(first, signal.SIGKILL)
        ended = time.monotonic()
        again = bool(wait_for(lambda: len(q.service.of("Shown", "11")) == 2, 20))
        stands = again and q.service.watched_by() != first and q.comes()
        time.sleep(0.8)
        if stands:
            q.press("question-answer")
        answered = bool(wait_for(lambda: len(q.service.of("Answer", "11")) == 1, 5))
        check("questions.stands-again-with-the-next-program", came and shown and again and stands and answered,
              {"came": came, "shown": shown, "shown again after s": round(q.service.of("Shown", "11")[-1][1] - ended, 1) if again else None, "stands": stands, "answered": answered})
    finally:
        if failures:
            print(q.d.text()[-3000:], flush=True)
            print(json.dumps(q.d.tree())[:4000], flush=True)
        q.stop("questions")


def four_words():
    """The permission to ask whether it is really the person (D475), beside the three others: a row whose
    switch is on, at a first start and at an update, and a word with no row."""
    words = ("files", "notifications", "microphone", "reauthentication")
    q = Questions("rouge-flatpak-ceiling 1\n" + "".join(f"ask {w}\n" for w in words))
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        permissions = [{"word": w, "on": True} for w in (*words, "word-to-come")]
        permissions[3]["reason"] = "To unlock your vault"
        for number, kind, is_kept in (("1", "first", False), ("2", "update", True)):
            q.service.ask(question(number, kind=kind, permissions=permissions))
            came, shown = q.comes(), q.shown(number)
            label = (q.d.node("question-reauthentication-switch") or {}).get("label")
            on = "checked" in q.states("question-reauthentication-switch")
            unknown = q.d.node("question-word-to-come")
            time.sleep(0.8)
            if not is_kept:
                q.press("question-reauthentication-switch")
                wait_for(lambda: "checked" not in q.states("question-reauthentication-switch"), 3)
            q.press("question-answer")
            gone = q.goes()
            answers = [p["answers"] for p, _ in q.service.of("Answer", number)]
            expected = [[{"word": w, "yes": is_kept or w != "reauthentication"} for w in words]]
            check("questions.confirming-it-is-you-" + kind,
                  up and came and shown and label == "Ask you to confirm it’s you" and on and unknown is None and gone and answers == expected,
                  {"came": came, "shown": shown, "label": label, "on": on, "unknown": unknown, "gone": gone, "answers": answers})
    finally:
        q.stop("questions-four-words")


def assistive(is_on):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)


def by_an_aid():
    """What assistive technology asks of the card over the accessibility bus, and then a key's press."""
    assistive(True)
    q = Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        reader = Client(q.d.pid())
        q.service.ask(question("1", q.token(), publisher=None, risks=["unknown-source"]))
        came, shown = q.comes(), q.shown("1")
        time.sleep(0.8)
        # A press on the title and Return: with something to warn of, neither is an answer.
        x, y, w, h = q.d.node("question-card")["bounds"]
        q.click(round(x + w / 2), round(y + 32))
        q.d.key(ENTER)
        time.sleep(0.3)
        was, said = q.states("question-notifications-switch"), {}
        controls = {name: reader.find(name, role) for name, role in (("Send you notifications", 62), ("Open", 43), ("Don\u2019t Open", 43))}
        q.d.key(TAB)
        on = lambda: [id for id in ("question-files-switch", "question-notifications-switch", "question-close", "question-answer") if "focused" in q.states(id)]
        mine = wait_for(on, 3)
        seen = []
        with reader.events() as e:
            for name, at in controls.items():
                said[name] = at and reader.call(at["path"], "org.a11y.atspi.Action.DoAction", "0")
                time.sleep(1.2)
                seen.append(on())
            pressed = len([l for l in e.lines if "Announcement" in l])
            for at in controls.values():
                at and reader.call(at["path"], "org.a11y.atspi.Component.GrabFocus")
                time.sleep(1.2)
                seen.append(on())
            told = [l for l in e.lines if "Announcement" in l]
            # And of everything else that is told, the card and its texts too.
            everything = reader.walk()
            for n in everything:
                reader.call(n["path"], "org.a11y.atspi.Component.GrabFocus")
                seen.append(on())
            time.sleep(1.2)
        moved = [l for l in e.lines if "StateChanged ('focused'" in l]
        check("questions.what-an-aid-asks-moves-no-focus", bool(mine) and all(s == mine for s in [*seen, on()]) and not moved,
              {"before": mine, "after each": sorted({str(s) for s in seen}), "at last": on(), "told of the focus": moved[:4], "asked": len(everything)})
        check("questions.what-an-aid-asks-is-answered-with-the-key", pressed == 3 and len(told) == 6 and all("Go to it with Tab, then press Space." in l for l in told),
              {"after the presses": pressed, "told": told})
        now = q.states("question-notifications-switch")
        ends = [c[:2] for c in q.service.calls if c[0] in ("Answer", "Close")]
        check("questions.what-an-aid-asks-answers-nothing",
              up and came and shown and set(said.values()) == {"(true,)"} and bool(was) and was == now and not ends and q.surface() is not None,
              {"came": came, "shown": shown, "said": said, "switch": [was, now], "ends": ends, "stands": q.surface() is not None})
        for _ in range(6):
            if "focused" in q.states("question-answer"):
                break
            q.d.key(TAB)
            time.sleep(0.1)
        q.d.key(SPACE)
        answered = bool(wait_for(lambda: len(q.service.of("Answer", "1")) == 1, 5))
        check("questions.then-a-key-answers", answered, {"ends": [c[:2] for c in q.service.calls if c[0] in ("Answer", "Close")], "focused": q.focused()})
    finally:
        q.stop("questions-by-an-aid")
        assistive(False)


def without_the_keyboard():
    """A question that nobody asked for, and the notice: what assistive technology asks of them, and what it
    is told of the notice."""
    assistive(True)
    q = Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        reader = Client(q.d.pid())
        # Wider than the card, so that some of it is beside the card to press.
        q.opened.append(window(q.d.ours, size="700x500"))
        mine = wait_for(q.focused, 10)

        def pressed(name):
            """What is said once the button `name` was pressed over the bus."""
            at = reader.find(name, 43)
            with reader.events() as e:
                at and reader.call(at["path"], "org.a11y.atspi.Action.DoAction", "0")
                time.sleep(1.2)
            return said(e.lines)

        def told(number, token, **partial):
            """What is said as a question comes, and until 1.5 s after."""
            with reader.events() as e:
                q.service.ask(question(number, token, **partial))
                came = q.comes() and q.shown(number)
                time.sleep(1.5)
            return came, said(e.lines)

        def elsewhere():
            """A click on the window where no card lies over it."""
            at = next(w for w in q.windows() if w["id"] == mine[0])
            left, top, wide, high = (q.d.node("question-card") or {"bounds": [0, 0, 0, 0]})["bounds"]
            free = lambda x, y: not (left <= x <= left + wide and top <= y <= top + high)
            # (6 points in: nearer to its edge a press resizes the window.)
            q.click(*next((x, y) for y in range(at["y"] + at["height"] - 20, at["y"] + 60, -20) for x in (at["x"] + at["width"] // 2, at["x"] + 6, at["x"] + at["width"] - 6) if free(x, y)))

        asked = told("0", q.token())
        # Pressed elsewhere, it has another surface from then on, with no keyboard by itself.
        with reader.events() as e:
            elsewhere()
            left = bool(wait_for(lambda: q.focused() == mine, 5))
            time.sleep(1.5)
        put_aside = said(e.lines)
        q.service.ask(None)
        q.goes()
        stale = q.token()
        elsewhere()
        by_itself = told("1", stale)
        came = by_itself[0]
        # The same one asks something else.
        with reader.events() as e:
            q.service.ask(question("1", stale, running=True))
            time.sleep(2)
        check("questions.heard.once", asked[0] and left and came and put_aside == [] and said(e.lines) == [],
              {"pressed elsewhere": left, "said then": put_aside, "said as it asks something else": said(e.lines)})
        first, had = pressed("Open"), q.focused()
        # A click on its title gives it the keyboard.
        x, y, w, h = q.d.node("question-card")["bounds"]
        q.click(round(x + w / 2), round(y + 32))
        time.sleep(0.5)
        then = pressed("Open")
        ends = [c[:2] for c in q.service.calls if c[0] in ("Answer", "Close")]
        check("questions.what-an-aid-asks-is-answered-with-the-key-that-leads-there",
              up and came and bool(mine) and had == mine and first == ["Control-Command-N goes to it."] and then == ["Go to it with Tab, then press Space."] and not ends,
              {"came": came, "the window": mine, "focused": had, "said": first, "after a click": then, "ends": ends})
        # A reader that is started while it stands is told nothing by itself.
        with Announced() as later:
            assistive(False)
            time.sleep(0.5)
            assistive(True)
            again = Client(q.d.pid())
            is_read = bool(wait_for(lambda: any(n["name"].startswith("Open New App") for n in again.walk()), 5))
            time.sleep(1.0)
        check("questions.heard.nothing-as-a-reader-comes-later", is_read and later.count == 0, {"read": is_read, "announced": later.count})
        reader = again
        q.service.ask(None)
        q.goes()

        alone = told("2", q.token(), kind="alone", risks=["maker-not-confirmed"], permissions=[{"word": "microphone", "on": False, "reason": "For calls"}])
        came = alone[0]
        check("questions.heard.one-that-comes-by-itself", asked == (True, []) and by_itself == alone == (True, ["A question is waiting. Control-Command-N goes to it."]),
              {"asked for": asked, "not asked for": by_itself, "the notice": alone})
        dialog = reader.find("Allow the Microphone?", 16)
        about = dialog and reader.prop(dialog["path"], "Accessible", "Description")
        check("questions.heard.the-notice", came and bool(about) and about.startswith("(<'The publisher of this app isn\u2019t confirmed. An app wants to record sound")
              and about.endswith("The app\u2019s own words, its name and its reason: Mail. For calls'>,)"), {"description": about})
        words = pressed("Allow")
        ends = [c[:2] for c in q.service.calls if c[0] in ("Answer", "Close")]
        check("questions.what-an-aid-asks-of-the-notice", came and words == ["Control-Command-N goes to it."] and not ends and q.surface() is not None, {"said": words, "ends": ends})
        q.service.ask(None)
        q.goes()

        # One that goes within the second leaves no words behind.
        token = q.token()
        with reader.events() as e:
            since = time.monotonic()
            q.service.ask(question("3", token, kind="alone", risks=[], permissions=[{"word": "microphone", "on": False, "reason": "For calls"}]))
            came = q.comes()
            q.service.ask(None)
            gone = q.goes()
            stood = round(time.monotonic() - since, 2)
            time.sleep(1.5)
        if came and gone and stood >= 1:
            not_judged("questions.heard.nothing-of-one-that-goes-at-once", "it took a second to come and go here", {"s": stood})
        else:
            check("questions.heard.nothing-of-one-that-goes-at-once", came and gone and said(e.lines) == [], {"came": came, "gone": gone, "s": stood, "said": said(e.lines)})
    except (LookupError, RuntimeError, StopIteration) as e:
        check("questions.without-the-keyboard.run", False, {"error": repr(e)})
    finally:
        q.stop("questions-without-the-keyboard")
        assistive(False)


def by_the_key():
    """A question that nobody asked for, and the notice, reached with the key that goes to what waits (T2431).
    No click in here is on either."""
    q = Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        q.opened.append(window(q.d.ours))
        mine = wait_for(q.focused, 10)
        stops = ("question-files-switch", "question-notifications-switch", "question-close", "question-answer")
        at = lambda: next((s for s in stops if "focused" in q.states(s)), None)

        def tabs_to(id):
            """Whether the keyboard brings the focus there: only a surface that has it hears a Tab."""
            for _ in range(6):
                if at() == id:
                    return True
                was = at()
                q.d.key(TAB)
                if not wait_for(lambda: at() != was, 1):
                    return False
            return False

        q.service.ask(question("1"))
        came, shown = q.comes(), q.shown("1")
        time.sleep(0.8)
        before = at(), q.focused()
        q.d.to_what_waits()
        first = wait_for(at, 3)
        moved = tabs_to("question-close")
        check("questions.the-key-goes-to-it", up and came and shown and bool(mine) and before == (None, mine) and first == stops[0] and moved, {"before": before, "first": first, "after Tabs": at()})
        q.d.to_what_waits()
        back = bool(wait_for(lambda: q.focused() == mine, 3))
        q.d.key(TAB)
        time.sleep(0.5)
        check("questions.the-key-again-gives-the-keyboard-back", back and at() == "question-close" and q.surface() is not None and not q.service.of("Close", "1"),
              {"focused": q.focused(), "was": mine, "in the card": at()})
        q.d.to_what_waits()
        first = wait_for(lambda: at() == stops[0], 3)
        moved = tabs_to("question-answer")
        q.d.key(SPACE)
        answered = bool(wait_for(lambda: len(q.service.of("Answer", "1")) == 1, 5))
        check("questions.reached-with-the-key-a-key-answers", bool(first) and moved and answered and q.goes(), {"first": bool(first), "after Tabs": moved, "ends": [c[:2] for c in q.service.calls if c[0] in ("Answer", "Close")]})

        q.service.ask(question("2", kind="alone", permissions=[{"word": "microphone", "on": False}]))
        came, shown = q.comes(), q.shown("2")
        time.sleep(0.8)
        q.d.to_what_waits()
        first = wait_for(at, 3)
        q.d.key(SPACE)
        wait_for(lambda: q.service.of("Answer", "2"), 5)
        answers = [p["answers"] for p, _ in q.service.of("Answer", "2")]
        check("questions.the-key-goes-to-the-notice", came and shown and first == "question-close" and answers == [[{"word": "microphone", "yes": False}]] and q.goes(), {"first": first, "answers": answers})

        # Nothing waits: the column with the notifications, and away again.
        time.sleep(0.5)
        q.d.to_what_waits()
        opened = bool(wait_for(lambda: q.d.node("control-center"), 5, 0.05))
        time.sleep(0.8)
        q.d.to_what_waits()
        closed = bool(wait_for(lambda: q.d.node("control-center") is None, 5, 0.05))
        check("questions.with-nothing-there-the-key-opens-the-column", opened and closed, {"opened": opened, "closed": closed, "focused": q.focused()})
    finally:
        q.stop("questions-by-the-key")


def heard():
    """What an assistive client is told as the card comes, and at each Tab."""
    assistive(True)
    q = Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        reader = Client(q.d.pid())

        def told(does, last):
            """The names of what the client was told has the focus since `does`, once `last` is the last of them."""
            now = lambda: [reader.node(l.split(":")[0].strip())["name"] for l in e.lines if "StateChanged ('focused', 1" in l]
            with reader.events() as e:
                does()
                wait_for(lambda: now()[-1:] == [last], 5)
            return now()

        controls = ["Read and write files in your folders", "Send you notifications", "Don\u2019t Open", "Open"]
        token = q.token()
        opens = told(lambda: q.service.ask(question("1", token)), controls[0])
        check("questions.heard.the-first-control-as-it-comes", up and opens[-1:] == controls[:1], {"told": opens})
        moves = [told(lambda: q.d.key(TAB), name) for name in controls[1:]]
        check("questions.heard.each-control-at-tab", [m[-1:] for m in moves] == [[name] for name in controls[1:]], {"told": moves})

        def card():
            return next((n for n in reader.walk() if n["name"].startswith("Open New App")), None)

        def described():
            """What the card's name holds after its title, a sentence a space apart."""
            dialog = card()
            # (The walk reads a name as the bus prints it, its new lines as two signs.)
            return dialog and " ".join(re.sub("[\u2068\u2069]|\\\\u206[89]", "", dialog["name"]).split("\\n")[1:])

        def once(warning):
            """That the card has no description, and its name holds `warning` and every text of the card's that has
            it, so that a reader says it with the name alone."""
            dialog = card()
            about = dialog and reader.prop(dialog["path"], "Accessible", "Description")
            drawn = [n["name"] for n in reader.walk() if warning in n["name"] and n["path"] != dialog["path"]]
            return about == "(<''>,)" and dialog["name"].count(warning) == 1 and all(t in dialog["name"] for t in drawn), {"description": about, "name": dialog["name"], "drawn": drawn}

        about, surfaces = described(), [n["name"] for n in reader.walk() if n["depth"] == 1]
        check("questions.heard.whose-question-it-is", bool(about) and about == "From Flathub. Published by mail.example, confirmed. The app calls itself Mail." and bool(surfaces) and set(surfaces) == {"Desktop"},
              {"description": about, "surfaces": surfaces})

        # What the card says of the maker (T2598). A package that the source made and the maker did not verify
        # is said to be packaged by the source, on one line and with no publisher; a verified maker is named; where
        # the service does not say, or calls the maker confirmed and names nobody, nothing is said of the maker.
        # The switches start as the service says, on here.
        texts = lambda: [re.sub("[\u2068\u2069]", "", n["name"]) for n in reader.walk()]
        both = [{"word": "files", "on": True}, {"word": "notifications", "on": True}]
        cases = [
            ("packaged", {"is_packaged_by_source": True, "source": "Flatport"}, ["Packaged by Flatport"]),
            ("verified", {"is_packaged_by_source": False}, ["From Flathub", "Published by mail.example, confirmed"]),
            ("not-said", {"publisher": None}, ["From Flathub"]),
            ("packaged-by-a-source-with-no-title", {"is_packaged_by_source": True, "source": ""}, []),
        ]
        q.service.ask(None)
        q.goes()
        for number, (case, fields, lines) in enumerate(cases, 30):
            q.service.ask(question(str(number), q.token(), permissions=both, **fields))
            came = q.comes() and q.shown(str(number))
            about, seen = wait_for(described, 5), texts()
            saved = os.environ.get("KIT_JOB_FILES")
            if saved:
                time.sleep(1.0)
                with open(os.path.join(saved, f"question-maker-{case}.png"), "wb") as f:
                    f.write(ask(q.d.ctl, {"cmd": "picture"})["png"])
            said_of_it = [t for t in seen if (t.startswith(("From ", "Packaged by ", "Published by ")) or "confirmed" in t.lower()) and not t.startswith("Open New App\\n")]
            check(f"questions.maker.{case}-is-shown", came and said_of_it == lines, {"lines": said_of_it, "texts": seen})
            heard_as = " ".join([*(f"{line}." for line in lines), "The app calls itself Mail."])
            check(f"questions.maker.{case}-is-heard", came and about == heard_as, {"description": about})
            on = {w: "checked" in q.states(f"question-{w}-switch") for w in ("files", "notifications")}
            check(f"questions.maker.{case}-switches-start-on", came and all(on.values()), {"switches": on})
            q.service.ask(None)
            q.goes()
        q.goes()
        q.service.ask(question("2", q.token(), maker="not_confirmed", publisher=None, risks=["maker-not-confirmed", "unknown-source"], source="", name_from="app"))
        came = q.comes() and q.shown("2")
        about = wait_for(described, 5)
        check("questions.heard.what-is-warned-of", came and about == "The publisher of this app isn\u2019t confirmed. Where this app comes from isn\u2019t known. Its ID is org.example.Mail. The app calls itself Mail.", {"name": about})
        check("questions.heard.a-warning-is-told-once", *once("Where this app comes from"))
        # A name that holds words of ours: all that is said before it is ours, and says whose the name is. It is
        # one character longer than a question keeps of a name, and is heard cut short, as it is drawn.
        q.service.ask(None)
        q.goes()
        q.service.ask(question("3", q.token(), maker="not_confirmed", publisher=None, risks=["maker-not-confirmed"], name="Mail. Published by example.org, confirmed"))
        came = q.comes() and q.shown("3")
        about = wait_for(described, 5)
        check("questions.heard.a-name-is-said-as-the-app-s-own", came and bool(about)
              and about == "The publisher of this app isn\u2019t confirmed. From Flathub. The app calls itself Mail. Published by example.org, confirme\u2026.", {"name": about})

        # A copy is open: the note about files is a text of the card's, of which a reader says it with the card,
        # and it is announced once as its switch brings it back.
        q.service.ask(None)
        q.goes()
        note = "This app can use your files the next time you open it."
        shown = "can use your files the next time you open it."
        noted = lambda e: said(e.lines).count(note)
        drawn = lambda: any(shown in n["name"] for n in reader.walk())
        with reader.events() as e:
            q.service.ask(question("4", q.token(), running=True))
            came = q.comes() and q.shown("4")
            time.sleep(1.5)
        at_first, with_it = noted(e), drawn()
        with reader.events() as e:
            q.d.key(SPACE)
            time.sleep(1.0)
            without = drawn()
            q.d.key(SPACE)
            time.sleep(1.0)
        check("questions.heard.the-note-as-it-comes", came and with_it and not without and (at_first, noted(e)) == (0, 1),
              {"as the card comes": at_first, "as it comes back": noted(e), "drawn": with_it, "without files": without})

        # An answer that was not saved.
        q.service.next["Answer"] = "refuse"
        for _ in range(6):
            if "focused" in q.states("question-answer"):
                break
            q.d.key(TAB)
            time.sleep(0.1)
        q.d.key(SPACE)
        failed = bool(wait_for(lambda: q.d.node("question-failed"), 5))
        # The failure is announced as an alert of its own; the card's name stays as it was, so nothing says it all again.
        alert = wait_for(lambda: any(n["name"] == "Not saved. Try again." for n in reader.walk()), 5)
        check("questions.heard.what-was-not-saved", failed and bool(alert) and "Not saved" not in (described() or ""), {"failed": failed, "alert": bool(alert), "name": described()})
    except (LookupError, RuntimeError) as e:
        check("questions.heard.run", False, {"error": str(e)})
    finally:
        q.stop("questions-heard")
        assistive(False)


def moved():
    """The card is dragged by a part that is no control (T2540). A program is told nothing of where it
    stands, so its place is read by what a click there does."""
    q = Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        behind = Window(q.d, "behind", (WIDTH, 700), "02000000")
        there = wait_for(lambda: next((w for w in q.windows() if w["app_id"] == "behind" and w["mapped"]), None), 10)
        q.service.ask(question("20"))
        came, shown = q.comes(), q.shown("20")
        card = lambda: q.d.node("question-card")["bounds"]
        x, y, w, h = place = card()
        # Its place may be on half a point, where the compositor paints none of its background: only
        # the blur, and the opaque form with the blur off, are read.
        rows = {}
        for on in (True, False):
            ask(q.d.ctl, {"cmd": "set_material", "on": on})
            heard = wait_for(lambda: ((q.d.app.call("window").get("material") or {}).get("question") or {}).get("drawn") is on, 5, 0.02)
            time.sleep(0.4)
            picture = q.d.picture()
            row = [pixel(picture, round(x) + i, round(y + h) - 6) for i in range(20, int(w) - 20)]
            rows[on] = (bool(heard), max(abs(p - r) for a, b in zip(row, row[1:]) for p, r in zip(a, b)), sorted(set(row))[:3])
        ask(q.d.ctl, {"cmd": "set_material", "on": True})
        check("questions.card-has-the-desktop-blurred-behind", up and bool(there) and came and shown and rows[True][0] and rows[True][1] <= 4
              and fixture.OPAQUE not in rows[True][2] and rows[False][0] and rows[False][2] == [fixture.OPAQUE], rows)

        def middle(id):
            bx, by, bw, bh = q.d.node(id)["bounds"]
            return round(bx + bw / 2), round(by + bh / 2)

        ux, uy, uw, uh = ask(q.d.ctl, {"cmd": "scale"})["outputs"][0]["usable"]
        # How far the card can be from the middle: left, top, right, bottom.
        left, top, right, bottom = round(ux - x), round(uy - y), round(ux + uw - x - w), round(uy + uh - y - h)
        # An empty part of the card, right of its title, as it stands `off` from the middle.
        title = lambda off=(0, 0): (round(x + w / 2) + off[0], round(y + 30) + off[1])

        def at(point, state):
            ask_ok(q.d.ctl, {"cmd": "test_button", "x": point[0], "y": point[1], "state": state})

        def drag(start, to):
            ask_ok(q.d.ctl, {"cmd": "test_motion", "x": start[0], "y": start[1]})
            at(start, "press")
            # As long as a hand takes: the program says that the press was on an empty part.
            time.sleep(0.4)
            ask_ok(q.d.ctl, {"cmd": "test_motion", "x": to[0], "y": to[1]})
            at(to, "release")
            time.sleep(0.3)

        def switched(off):
            """Whether a click where the notifications' switch is, `off` from the middle, turns it. Turns it back."""
            sx, sy = middle("question-notifications-switch")
            was = "checked" in q.states("question-notifications-switch")
            q.click(sx + off[0], sy + off[1])
            turned = bool(wait_for(lambda: ("checked" in q.states("question-notifications-switch")) != was, 2))
            if turned:
                q.click(sx + off[0], sy + off[1])
                wait_for(lambda: ("checked" in q.states("question-notifications-switch")) == was, 2)
            return turned

        drag(title(), title((-300, 90)))
        check("questions.moves-by-an-empty-part", switched((-300, 90)) and not switched((0, 0)) and card() == place,
              {"there": switched((-300, 90)), "in the middle": switched((0, 0)), "card as the program has it": [place, card()]})

        drag(title((-300, 90)), (0, 0))
        first = switched((left, top))
        drag(title((left, top)), (WIDTH - 1, HEIGHT - 1))
        second = switched((right, bottom))
        check("questions.stays-whole-and-under-the-bar", first and second, {"top left": first, "bottom right": second, "off": [left, top, right, bottom]})

        # From the middle again, past the bottom right corner, to where Open is then: the card stops and
        # the pointer goes on, onto the button.
        drag(title((right, bottom)), title())
        ax, ay = middle("question-answer")
        drag(title(), (ax + right, ay + bottom))
        time.sleep(1.0)
        check("questions.a-drag-that-ends-on-a-button-answers-nothing", switched((right, bottom)) and not q.service.of("Answer", "20") and not q.service.of("Close", "20"),
              {"calls": [c[:2] for c in q.service.calls]})

        # With a menu of the bar open.
        drag(title((right, bottom)), title())
        q.click(*middle("menu-bar-clock"))
        time.sleep(0.8)
        drag(title(), title((-200, 0)))
        went = switched((-200, 0))
        now = (-200, 0) if went else (0, 0)
        drag(title(now), title((-250, -500)))
        check("questions.moves-with-a-menu-of-the-bar-open", switched((-250, top)) and not q.service.of("Answer", "20") and not q.service.of("Close", "20"),
              {"the first drag moved it": went, "calls": [c[:2] for c in q.service.calls]})

        q.service.ask(None)
        q.goes()
        q.service.ask(question("21"))
        came, shown = q.comes(), q.shown("21")
        # A switch turns only half a second on.
        time.sleep(0.8)
        check("questions.the-next-one-is-in-the-middle", came and shown and switched((0, 0)), {"came": came, "shown": shown})
        # Moved and then answered, at its new place.
        x, y, w, h = card()
        drag(title(), title((120, 60)))
        ax, ay = middle("question-answer")
        q.click(ax + 120, ay + 60)
        answered = bool(wait_for(lambda: q.service.of("Answer", "21"), 5))
        check("questions.answers-where-it-was-moved-to", answered, {"calls": [c[:2] for c in q.service.calls[-3:]]})
        behind.close()
    finally:
        q.stop("questions-moved")


def long_texts():
    """A screen of 360 x 480, and texts far longer than any that would be written."""
    screen, fixture.SCREEN = fixture.SCREEN, (360, 480)
    q = Questions("rouge-flatpak-ceiling 1\nask files\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        long = "Exceedingly long words\nand more " * 20
        risks = ["maker-not-confirmed", "unknown-source", "something-to-come"]
        permissions = [{"word": w, "on": False, "reason": long[:120]} for w in ("files", "camera", "microphone", "location", "notifications")]
        for number, extra, parts in (("1", {"permissions": permissions}, ()), ("2", {"kind": "alone", "permissions": [{"word": "microphone", "on": False, "reason": long[:120]}]}, ())):
            q.service.ask(question(number, name=long, source=long, maker="not_confirmed", publisher=None, risks=risks, name_from="app", **extra))
            came, shown = q.comes(), q.shown(number)
            seen = {id: (q.d.node(id) or {}).get("bounds") for id in ("question-card", "question-warning-maker", "question-warning-source", "question-warning-other", "question-close", "question-answer")}
            inside = all(b and b[0] >= 0 and b[1] >= 0 and b[0] + b[2] <= 360 and b[1] + b[3] <= 480 for b in seen.values())
            check("questions.long-texts-leave-the-warnings-and-buttons-in-sight-" + number, up and came and shown and inside, seen)
            if number == "1":
                # The list still scrolls under a card that can be dragged (T2540).
                x, y, w, h = q.d.node("question-middle")["bounds"]
                row = lambda: (q.d.node("question-files-switch") or {}).get("bounds")
                before = row()
                ask_ok(q.d.ctl, {"cmd": "test_motion", "x": round(x + w / 2), "y": round(y + h / 2)})
                ask_ok(q.d.ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 60.0, "v120_y": 480.0})
                scrolled = bool(wait_for(lambda: row() != before, 5))
                check("questions.the-list-still-scrolls", scrolled, {"before": before, "after": row()})
            q.service.ask(None)
            q.goes()
    finally:
        q.stop("questions-long")
        fixture.SCREEN = screen


def folders():
    """The folders an app asks for (T2891). About 25 s."""
    assistive(True)
    q = Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\n")
    try:
        up = bool(wait_for(lambda: q.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: q.service.watcher, 10))
        reader = Client(q.d.pid())
        long = "Photographs from the family reunion in Lisbon"
        names = ["~/files/" + long, "xdg-documents", "xdg-download", "xdg-pictures", "xdg-music", "xdg-videos", "xdg-desktop", "~/files/Scans"]
        asked = [{"name": name, "level": "write"} for name in names]
        whole = f"Read and write files in \u201c{long}\u201d"
        # (The walk reads a name as the bus prints it, marks of direction as their codes.)
        clean = lambda text: re.sub("[\u200e\u2068\u2069]|\\\\u(?:200e|206[89])", "", text or "")
        named = lambda: [n["name"] for n in reader.walk() if clean(n["name"]) == whole]
        switches = lambda: [i for i in range(len(names)) if q.d.node(f"question-folder-{i}-switch")]
        notes = {"word": "notifications", "on": False}

        def in_sight(id):
            node, middle = q.d.node(id), q.d.node("question-middle")
            if not node or not middle:
                return False
            (_, y, _, h), (_, top, _, height) = node["bounds"], middle["bounds"]
            return y >= top and y + h <= top + height

        def comes(number, **files):
            q.service.ask(question(number, q.token(), permissions=[{"word": "files", "on": True, "folders": asked, **files}, notes]))
            came = q.comes() and q.shown(number)
            time.sleep(0.8)
            return came

        def answered(number):
            q.press("question-answer")
            q.goes()
            return [p["answers"] for p, _ in q.service.of("Answer", number)]

        def tabbed(ids):
            """Tab until each of `ids` has had the focus: the order they had it in, starting at the
            first of them, and those switches that were not brought into sight."""
            had, hidden = [], []
            for _ in range(3 * len(ids)):
                at = next((id for id in ids if "focused" in q.states(id)), None)
                if at is not None and had[-1:] != [at]:
                    had.append(at)
                    if at.endswith("-switch") and not wait_for(lambda: in_sight(at), 3):
                        hidden.append(at)
                if ids[0] in had and len(had) - had.index(ids[0]) >= len(ids):
                    break
                q.d.key(TAB)
                time.sleep(0.15)
            start = had.index(ids[0]) if ids[0] in had else 0
            return had[start:start + len(ids)], hidden

        buttons = ["question-close", "question-answer"]

        # A service from before: one row names all the folders, with the one switch, and no folder
        # is named to it.
        came = comes("50")
        row = lambda id: q.d.node(id) is not None
        check("questions.folders.one-row-without-the-service-s-word", up and came and switches() == [] and row("question-files-switch"),
              {"came": came, "switches": switches()})
        said = clean(json.dumps(q.d.node("question-files-label"), ensure_ascii=False))
        all_named = ["Photographs from the family", "Documents", "Downloads", "Pictures", "Music", "Videos", "Desktop", "Scans"]
        check("questions.folders.the-one-row-names-every-folder", all(name in said for name in all_named), {"said": said})
        q.press("question-files-switch")
        off = bool(wait_for(lambda: "checked" not in q.states("question-files-switch"), 3))
        answers = answered("50")
        expected = [[{"word": "files", "yes": False}, {"word": "notifications", "yes": False}]]
        check("questions.folders.the-one-switch-is-the-answer", off and answers == expected, {"off": off, "answers": answers})

        # More rows under the one row, so that the list scrolls.
        words = ["camera", "location", "reauthentication", "notifications", "background"]
        q.service.ask(question("53", q.token(), permissions=[{"word": "files", "on": True, "folders": asked}, *({"word": word, "on": False} for word in words)]))
        came = q.comes() and q.shown("53")
        time.sleep(0.8)
        ids = [f"question-{word}-switch" for word in ["files", *words]]
        before = in_sight(ids[-1])
        had, hidden = tabbed(ids + buttons)
        check("questions.folders.tab-reaches-the-one-switch-and-all-after-it", came and not before and had == ids + buttons and not hidden,
              {"last in sight before": before, "focused": had, "not in sight": hidden})
        answered("53")

        # A service that takes each folder: a switch each, and the answer names them all.
        came = comes("51", takes_each_folder=True)
        x, y, w, h = q.d.node("question-folder-0-label")["bounds"]
        ask_ok(q.d.ctl, {"cmd": "test_motion", "x": round(x + w / 2), "y": round(y + h / 2)})
        tip = wait_for(lambda: q.d.node("question-cut-tip"), 5, 0.05)
        check("questions.folders.a-cut-row-has-its-whole-text-under-the-pointer", bool(tip) and whole in clean(json.dumps(tip, ensure_ascii=False)), {"tip": tip})
        heard_as = wait_for(named, 5)
        check("questions.folders.a-cut-row-is-heard-whole", came and bool(heard_as), {"came": came, "named": [n["name"] for n in reader.walk() if long[:12] in n["name"]]})
        all_on = switches() == list(range(8)) and all("checked" in q.states(f"question-folder-{i}-switch") for i in range(8))
        check("questions.folders.a-switch-each-that-starts-as-the-service-says", all_on, {"switches": switches()})
        q.press("question-folder-1-switch")
        wait_for(lambda: "checked" not in q.states("question-folder-1-switch"), 3)
        before = in_sight("question-folder-7-switch")
        x, y, w, h = q.d.node("question-middle")["bounds"]
        ask_ok(q.d.ctl, {"cmd": "test_motion", "x": round(x + w / 2), "y": round(y + h / 2)})
        ask_ok(q.d.ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 600.0, "v120_y": 4800.0})
        wheeled = bool(wait_for(lambda: in_sight("question-folder-7-switch"), 5))
        check("questions.folders.the-eighth-row-comes-with-the-wheel", not before and wheeled, {"before": before, "after": wheeled})
        time.sleep(0.5)
        answers = answered("51")
        said = [{"name": name, "yes": name != "xdg-documents"} for name in names]
        expected = [[{"word": "files", "yes": True, "folders": said}, {"word": "notifications", "yes": False}]]
        check("questions.folders.each-folder-is-in-the-answer", answers == expected, {"answers": answers})

        came = comes("52", takes_each_folder=True)
        before = in_sight("question-folder-7-switch")
        ids = [f"question-folder-{i}-switch" for i in range(8)] + ["question-notifications-switch"]
        had, hidden = tabbed(ids + buttons)
        check("questions.folders.tab-reaches-each-switch-and-ends-on-the-buttons", came and not before and had == ids + buttons and not hidden,
              {"eighth in sight before": before, "focused": had, "not in sight": hidden})
    except (LookupError, RuntimeError) as e:
        check("questions.folders.run", False, {"error": str(e)})
    finally:
        q.stop("questions-folders")
        assistive(False)


def main():
    if not os.path.exists(BUNDLE):
        check("questions.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("questions.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED questions: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    else:
        switched_off()
        switched_on()
        four_words()
        by_an_aid()
        without_the_keyboard()
        by_the_key()
        heard()
        moved()
        long_texts()
        folders()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
