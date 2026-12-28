#!/usr/bin/env python3
"""The system's question in the desktop's one program, under our compositor (T1734), over a stand-in
for com.rougeos.Permissions:

- in an image whose ceiling asks nothing, nothing connects and there is no surface;
- a question is one card in the middle of the screen; the service is told Shown once; a press that
  comes at once does nothing, and one half a second on is the answer, with the switches as set;
- after the person's yes the window that the waiting start opens takes the keyboard;
- a start the person did not press for leaves the keyboard where it was;
- Return answers only where nothing is warned of; Escape closes and keeps nothing;
- nothing is shown, and the service is told nothing, while the screen is locked;
- one thing asked alone takes no keyboard, and Don't Allow is a no that is sent;
- the card goes when the service takes the question back.

The desktop is the launcher's check's (apps/shell-launcher/test/launcher.py).

    python3 apps/shell-questions/test/questions.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, socket, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("apps", "shell-launcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402
from shell import window  # noqa: E402
from launcher import BUNDLE, Desktop, ask_ok  # noqa: E402

WIDTH, HEIGHT = 1200, 800
ENTER, ESC = 28, 1
MAIL = "org.example.Mail"
NAME = "com.rougeos.Permissions"


class Service:
    """In the place of rouge-permissions: asks what the check puts in and notes each call."""

    def __init__(self, path):
        os.makedirs(os.path.dirname(path), mode=0o700)
        self.question, self.calls, self.connections, self.watcher, self.lock = None, [], 0, None, threading.Lock()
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
        self.calls.append((method, parameters, time.monotonic()))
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
        check("questions.off-nothing-connects-and-no-surface", up and q.service.connections == 0 and q.surface() is None and not q.service.calls,
              {"up": up, "connections": q.service.connections, "calls": q.service.calls, "surface": q.surface()})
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
        check("questions.asked-takes-the-keyboard", q.focused() == [], {"focused": q.focused(), "was": mine})
        q.press("question-notifications-switch")
        on = bool(wait_for(lambda: "checked" in q.states("question-notifications-switch"), 3))
        q.press("question-answer")
        gone = q.goes()
        answers = [p["answers"] for p, _ in q.service.of("Answer", "1")]
        check("questions.a-press-half-a-second-on-is-the-answer",
              on and gone and answers == [[{"word": "files", "yes": True}, {"word": "notifications", "yes": True}]] and len(q.service.of("Shown", "1")) == 1,
              {"switch": on, "gone": gone, "answers": answers, "states": q.states("question-notifications-switch")})

        # What the waiting start then opens, with its own token.
        before = {w["id"] for w in q.windows()}
        q.opened.append(window({**q.d.ours, "XDG_ACTIVATION_TOKEN": token}))
        new = wait_for(lambda: [w for w in q.windows() if w["id"] not in before and (w["focused"] or w["attention"])], 10)
        check("questions.the-starts-window-takes-the-keyboard", bool(new) and new[0]["focused"] and not new[0]["attention"], {"new": new and [(w["focused"], w["attention"]) for w in new]})

        # A start nobody pressed for: the person is elsewhere by now.
        stale = q.token()
        ask_ok(q.d.ctl, {"cmd": "test_focus", "id": mine[0]})
        at = next(w for w in q.windows() if w["id"] == mine[0])
        q.click(at["x"] + at["width"] // 2, at["y"] + at["height"] - 20)
        had = q.focused()
        q.service.ask(question("2", stale))
        came, shown = q.comes(), q.shown("2")
        time.sleep(0.8)
        check("questions.unasked-leaves-the-keyboard", came and shown and bool(had) and q.focused() == had, {"came": came, "shown": shown, "had": had, "focused": q.focused()})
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
        q.d.key(ESC)
        check("questions.escape-closes", q.goes() and len(q.service.of("Close", "3")) == 1 and not q.service.of("Answer", "3"), {"calls": [c[:2] for c in q.service.calls]})

        # Nothing to warn of: Return answers.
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
        q.service.ask(question("6", kind="alone", permissions=[{"word": "microphone", "on": False}]))
        came, shown = q.comes(), q.shown("6")
        time.sleep(0.8)
        kept = q.focused() == had
        x, y, w, h = (q.d.node("question-card") or {"bounds": [0, 0, 0, 0]})["bounds"]
        check("questions.one-thing-alone-is-in-the-corner", w > 0 and x + w == WIDTH - 12 and y == 40, {"card": [x, y, w, h]})
        q.press("question-close")
        answers = bool(wait_for(lambda: q.service.of("Answer", "6"), 5))
        check("questions.one-thing-alone", came and shown and bool(had) and kept and answers and q.service.of("Answer", "6")[0][0]["answers"] == [{"word": "microphone", "yes": False}],
              {"came": came, "had": had, "kept": kept, "calls": [c[:2] for c in q.service.calls[-3:]]})
    finally:
        if failures:
            print(q.d.text()[-3000:], flush=True)
            print(json.dumps(q.d.tree())[:4000], flush=True)
        q.stop("questions")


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
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
