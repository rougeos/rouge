#!/usr/bin/env python3
"""The question whether an app may be linked to a development environment, in the desktop's one program
under our compositor (T2357), over a stand-in for com.rougeos.Environments:

- with no service there is nothing, and a request brings the dialog by itself: in the middle, with the
  sentence of D457, and the keyboard stays where it was;
- a press that comes at once does nothing, and one half a second on is the answer;
- one press on Link is enough after another question's press was judged (T3023);
- "Don't Link" is a no; Escape and the close button are no answer, and the service is told that the
  dialog was closed;
- with several environments the first is chosen, and what is chosen is named and linked;
- nothing of it is there behind the lock, and it comes once the screen is open;
- it goes when the service takes the request back, and names a renamed environment anew; a change of the
  file with nothing asking shows nothing; two apps are asked about one after the other;
- with the service gone in the middle the dialog stands and says that nothing was saved, and works once
  the service is back; a refusal that the person can do nothing about closes it;
- after a link it says what to do, and an app that is open is offered a new start: its window is asked to
  close, and it is started once it is gone.

The desktop is the launcher's check's (../desktop/apps/shell-launcher/test/launcher.py).

    python3 ../desktop/apps/shell-questions/test/link_question.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, signal, socket, sys, threading, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402
import launcher  # noqa: E402
from launcher import BUNDLE, Desktop, ask_ok  # noqa: E402
from switcher import Window  # noqa: E402

WIDTH, HEIGHT = 1200, 800
ESC = 1
NAME = "com.rougeos.Environments"
EDITOR, IDE = "org.example.Editor", "org.example.Ide"
# Its name is two characters of which nothing is seen.
UNSEEN = "org.example.Unseen"
WORK, HOME = {"id": "0123456789ab", "name": "work"}, {"id": "ba9876543210", "name": "home-server"}
SENTENCE = "{app} can read and change everything in {environment}, including what you type in its terminals."


class Environments:
    """In the place of rouge-env: what asks, what there is, and each call that changes something."""

    def __init__(self, folder):
        self.folder, self.path = folder, os.path.join(folder, "sessions.sock")
        os.makedirs(folder, mode=0o700)
        self.asking, self.environments, self.calls, self.written, self.listener = [], [WORK], [], 0, None
        # How often Requests was called.
        self.asked = 0
        # What the next Answer gets instead of done: a reason of Refused.
        self.refusal = None
        self.lock = threading.Lock()
        self.listen()

    def listen(self):
        if os.path.exists(self.path):
            os.unlink(self.path)
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(self.path)
        self.listener.listen(8)
        threading.Thread(target=self.accept, args=(self.listener,), daemon=True).start()

    def dies(self):
        self.listener.shutdown(socket.SHUT_RDWR)
        self.listener.close()
        os.unlink(self.path)

    def accept(self, listener):
        while True:
            try:
                caller, _ = listener.accept()
            except OSError:
                return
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
        reply, after = {"parameters": {}}, None
        with self.lock:
            if method == "Requests":
                self.asked += 1
                reply = {"parameters": {"requests": [{"app": a, "instance": "1", "reason": "host_command"} for a in self.asking]}}
            elif method == "List":
                reply = {"parameters": {"environments": [dict(e, folders=[], state="stopped", apps=[], sessions=[], ended=[]) for e in self.environments]}}
            else:
                self.calls.append((method, parameters))
                if method == "Answer" and self.refusal:
                    reply = {"error": NAME + ".Refused", "parameters": {"reason": self.refusal}}
                    self.refusal = None
                else:
                    self.asking = [a for a in self.asking if a != parameters["app"]]
                    after = self.changed
        try:
            caller.sendall(json.dumps(reply).encode() + b"\0")
        except OSError:
            pass
        caller.close()
        if after:
            after()

    def changed(self):
        self.written += 1
        path = os.path.join(self.folder, "requests")
        with open(path + ".new", "w") as f:
            f.write(str(self.written))
        os.rename(path + ".new", path)

    def ask(self, *apps):
        with self.lock:
            self.asking = list(apps)
        self.changed()

    def anew(self, *apps):
        """Asks again, once the desktop has read that nothing asks: a request that is back before it
        looked is the same one to it, which it is done with."""
        read = self.asked
        self.ask()
        wait_for(lambda: self.asked > read, 5, 0.02)
        time.sleep(0.5)
        self.ask(*apps)

    def of(self, method):
        return [p for m, p in self.calls if m == method]


class Links:
    def __init__(self):
        self.windows = []

        def prepare(desktop):
            command, self.told = desktop.marks(EDITOR)
            desktop.install(EDITOR, "Editor", command)
            desktop.install(IDE, "Workbench")
            desktop.install(UNSEEN, "\u200b\u2060")
            self.service = None
            self.folder = desktop.at("rouge-environments")

        self.d = Desktop(BUNDLE, {}, prepare=prepare, compositor_env={"ROUGE_COMPOSITOR_TEST_PING_MS": "600"})
        self.up = bool(wait_for(lambda: self.d.node("menu-bar-clock"), 30)) and bool(self.d.is_ready())

    def serve(self):
        self.service = Environments(self.folder)
        return self.service

    def window(self, app):
        ask_ok(self.d.ctl, {"cmd": "test_units", "entries": self.d.apps, "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{app}@1.service"})
        opened = Window(self.d, app)
        self.windows.append(opened)
        return opened

    def another_question(self):
        """The card for a window that does not answer (T2857), and its Force Quit: a press that the
        compositor is asked about, by a question that is not the link's. Whether the card went."""
        window = self.window("org.example.Notes")
        listed = lambda: next((w for w in ask(self.d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == "org.example.Notes"), None)
        w = wait_for(listed, 10, 0.05)
        x, y = w["x"] + w["width"] // 2, w["y"] + w["height"] // 2
        time.sleep(1.5)
        os.kill(window.p.pid, signal.SIGSTOP)
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": x, "y": y})
        came = bool(wait_for(lambda: self.d.node("stuck-question"), 10, 0.05))
        if came:
            time.sleep(1.5)
            # Its place in the tree is in the surface, which the compositor has moved over the window.
            cx, cy, cw, ch = self.d.node("stuck-question")["bounds"]
            bx, by, bw, bh = self.d.node("stuck-question-confirm")["bounds"]
            ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(x - cx - cw / 2 + bx + bw / 2), "y": round(y - cy - ch / 2 + by + bh / 2)})
        gone = came and bool(wait_for(lambda: self.d.node("stuck-question") is None, 5, 0.05))
        window.close()
        self.windows.remove(window)
        time.sleep(1)
        return gone

    def surface(self):
        return self.d.node("question-surface")

    def comes(self):
        return bool(wait_for(self.surface, 8, 0.02))

    def goes(self):
        return bool(wait_for(lambda: self.surface() is None, 5, 0.02))

    def settled(self):
        """The dialog, in sight long enough to be answered."""
        came = self.comes()
        time.sleep(0.8)
        return came

    def card(self):
        return json.dumps(self.d.node("link-card"), ensure_ascii=False).replace("\u2068", "").replace("\u2069", "")

    def says(self, words, timeout=5):
        return bool(wait_for(lambda: words in self.card(), timeout, 0.05))

    def press(self, id):
        node = wait_for(lambda: self.d.node(id), 5)
        if not node:
            raise LookupError(f"no {id} to press; the card: {self.card()[:300]}")
        x, y, w, h = node["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def focused(self):
        return self.d.focused()

    def stop(self, name):
        for w in self.windows:
            w.close()
        self.d.stop(name)


def the_dialog():
    q = Links()
    try:
        editor = q.window(EDITOR)
        mine = wait_for(q.focused, 10)
        time.sleep(2)
        check("link.no-service-shows-nothing", q.up and bool(mine) and q.surface() is None, {"up": q.up, "focused": mine})

        service = q.serve()
        # The file is replaced at every change of the links too: with nothing asking, nothing comes.
        service.changed()
        time.sleep(1.5)
        service.changed()
        time.sleep(1.5)
        check("link.a-change-with-nothing-asking-shows-nothing", q.surface() is None and service.asked > 0 and not service.calls, {"asked": service.asked, "calls": service.calls})
        # The first press on Link of the whole run, after another question's: one is enough.
        answered = q.another_question()
        service.ask(EDITOR)
        came = q.settled()
        q.press("link-confirm")
        linked = q.says("Run the command again.")
        check("link.one-press-after-another-question", answered and came and linked and service.calls == [("Answer", {"app": EDITOR, "environment": WORK["id"]})],
              {"the other was answered": answered, "came": came, "calls": service.calls, "card": q.card()})
        time.sleep(0.8)
        q.press("link-later" if q.d.node("link-later") else "link-done")
        q.goes()
        service.calls.clear()
        wait_for(lambda: q.focused() == mine, 5)

        service.anew(EDITOR)
        came = q.settled()
        sentence = SENTENCE.format(app="Editor", environment="work")
        card = q.d.node("link-card") or {"bounds": [0, 0, 0, 0]}
        x, y, w, h = card["bounds"]
        check("link.in-the-middle-with-the-words", q.says(sentence) and 0 < w < WIDTH and abs(x + w / 2 - WIDTH / 2) <= 1 and abs(y + h / 2 - HEIGHT / 2) <= 1,
              {"card": q.card()})
        # Before any press: one gives the card the keyboard, as it does any surface's.
        had = q.focused()
        q.d.key(ESC)
        time.sleep(0.5)
        check("link.takes-no-keyboard", came and had == mine and q.focused() == mine and not service.calls and q.surface() is not None, {"was": mine, "focused": q.focused(), "calls": service.calls})

        service.anew(EDITOR)
        came = q.comes()
        q.press("link-confirm")
        time.sleep(0.8)
        check("link.a-press-at-once-does-nothing", came and not service.calls and q.surface() is not None, {"came": came, "calls": service.calls})
        q.press("link-refuse")
        gone = q.goes()
        check("link.dont-link-is-a-no", gone and service.calls == [("Answer", {"app": EDITOR})], {"gone": gone, "calls": service.calls})

        service.calls.clear()
        service.anew(EDITOR)
        came = q.settled()
        q.press("link-close")
        gone = q.goes()
        wait_for(lambda: service.calls, 3)
        check("link.the-close-button-is-no-answer", came and gone and service.calls == [("Dismiss", {"app": EDITOR})], {"gone": gone, "calls": service.calls})

        service.calls.clear()
        service.anew(EDITOR)
        came = q.settled()
        q.d.to_what_waits()
        time.sleep(0.5)
        q.d.key(ESC)
        gone = q.goes()
        wait_for(lambda: service.calls, 3)
        check("link.the-key-goes-to-it-and-escape-is-no-answer", came and gone and service.calls == [("Dismiss", {"app": EDITOR})], {"came": came, "gone": gone, "calls": service.calls})

        # Behind the lock.
        service.calls.clear()
        ask_ok(q.d.ctl, {"cmd": "lock"})
        service.anew(EDITOR)
        time.sleep(2)
        unseen = q.surface() is None
        ask_ok(q.d.ctl, {"cmd": "unlock"})
        came = q.comes()
        check("link.not-over-the-lock", unseen and came and not service.calls, {"unseen": unseen, "came": came})

        # Renamed while it stands, and the request stays.
        service.environments = [dict(WORK, name="office")]
        service.changed()
        renamed = q.says(SENTENCE.format(app="Editor", environment="office"))
        service.environments = [WORK]
        service.changed()
        back = q.says(SENTENCE.format(app="Editor", environment="work"))
        check("link.a-renamed-environment-has-its-new-name", renamed and back and not service.calls, {"renamed": renamed, "card": q.card()})

        # Taken back while it stands.
        service.ask()
        gone = q.goes()
        check("link.goes-when-taken-back", came and gone and not service.calls, {"gone": gone, "calls": service.calls})

        # Two apps at once.
        service.anew(EDITOR, IDE)
        came = q.settled()
        first = q.says(SENTENCE.format(app="Editor", environment="work")) and "Workbench" not in q.card()
        q.press("link-refuse")
        second = q.says(SENTENCE.format(app="Workbench", environment="work"))
        time.sleep(0.8)
        q.press("link-refuse")
        gone = q.goes()
        check("link.two-apps-one-after-the-other", came and first and second and gone and service.of("Answer") == [{"app": EDITOR}, {"app": IDE}],
              {"first": first, "second": second, "calls": service.calls})

        # Several environments.
        service.calls.clear()
        service.environments = [WORK, HOME]
        service.anew(EDITOR)
        came = q.settled()
        states = lambda e: (q.d.node(f"link-environments-{e['id']}") or {}).get("states") or []
        first = "checked" in states(WORK) and "checked" not in states(HOME) and q.says(SENTENCE.format(app="Editor", environment="work"))
        q.press(f"link-environments-{HOME['id']}")
        named = q.says(SENTENCE.format(app="Editor", environment="home-server"))
        check("link.several-the-first-chosen", came and first and named, {"first": first, "named": named, "card": q.card()})
        time.sleep(0.3)
        q.press("link-confirm")
        linked = q.says("Run the command again.")
        offered = q.says("Editor gets the folders of home-server when it starts again.")
        check("link.the-chosen-one-is-linked", service.calls == [("Answer", {"app": EDITOR, "environment": HOME["id"]})] and linked, {"calls": service.calls, "card": q.card()})
        time.sleep(0.8)
        asked = lambda: int(editor.say("pings").split()[3])
        before = asked()
        q.press("link-start-again")
        closes = bool(wait_for(lambda: asked() == before + 1, 5, 0.05))
        gone = q.goes()
        early = os.path.exists(q.told)
        editor.close()
        started = bool(wait_for(lambda: os.path.exists(q.told), 8, 0.05))
        check("link.an-open-app-is-started-again", offered and closes and gone and not early and started, {"offered": offered, "asked": closes, "early": early, "started": started})

        # The app is closed: nothing to start again.
        service.calls.clear()
        service.environments = [WORK]
        service.anew(IDE)
        came = q.settled()
        q.press("link-confirm")
        linked = q.says("Run the command again.")
        check("link.a-closed-app-has-no-offer", came and linked and q.d.node("link-done") is not None and q.d.node("link-start-again") is None, {"card": q.card()})
        time.sleep(0.8)
        q.press("link-done")
        check("link.done-closes", q.goes() and len(service.calls) == 1, {"calls": service.calls})

        # The service dies in the middle.
        service.calls.clear()
        service.anew(EDITOR)
        came = q.settled()
        service.dies()
        q.press("link-confirm")
        failed = bool(wait_for(lambda: q.d.node("link-failed"), 5, 0.05))
        stands = q.surface() is not None and "Run the command again." not in q.card()
        check("link.a-service-that-dies-keeps-the-dialog", came and failed and stands and not service.calls, {"failed": failed, "card": q.card()})
        service.listen()
        time.sleep(0.8)
        q.press("link-confirm")
        linked = q.says("Run the command again.")
        check("link.and-works-once-it-is-back", linked and service.calls == [("Answer", {"app": EDITOR, "environment": WORK["id"]})], {"calls": service.calls, "card": q.card()})
        time.sleep(0.8)
        q.press("link-later" if q.d.node("link-later") else "link-done")
        q.goes()

        # A word of the service's that the desktop does not know.
        service.calls.clear()
        service.anew(EDITOR)
        came = q.settled()
        service.refusal = "a_word_to_come"
        q.press("link-confirm")
        said = q.says("It could not be linked.")
        check("link.an-unknown-word-reads-as-not-linked", came and said and "Run the command again." not in q.card() and len(service.calls) == 1, {"card": q.card()})
        q.press("link-close")
        q.goes()

        # An app with a name of which nothing is seen is asked about by its id.
        service.calls.clear()
        service.anew(UNSEEN)
        came = q.settled()
        named = q.says(SENTENCE.format(app=UNSEEN, environment="work"))
        check("link.a-name-that-is-not-seen-gives-the-id", came and named, {"card": q.card()})
        q.press("link-close")
        q.goes()

        # A refusal that the person can do nothing about.
        service.calls.clear()
        service.anew(EDITOR)
        came = q.settled()
        service.refusal = "not_installed"
        q.press("link-confirm")
        gone = q.goes()
        time.sleep(1)
        check("link.a-refusal-with-nothing-to-do-closes-it", came and gone and q.surface() is None and len(service.calls) == 1, {"gone": gone, "calls": service.calls})
    finally:
        q.stop("link-question")


def main():
    if not os.path.exists(BUNDLE):
        check("link.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("link.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED link-question: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    else:
        try:
            the_dialog()
        except Exception as e:  # noqa: BLE001
            lines = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename == __file__]
            check("link.ran-to-its-end", False, {"error": repr(e), "lines": lines})
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
