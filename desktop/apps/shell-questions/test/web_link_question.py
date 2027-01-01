#!/usr/bin/env python3
"""The question whether a web page's link may open an app, in the desktop's one program under our compositor
(T2813; desktop/portal/docs/app-links.md, "What the question card has to do"), over a stand-in for the
portal's socket (the portal's own part is desktop/portal/test/links.py):

- the person's press in the browser brings the dialog with the keyboard; without one it takes none, and
  the key to what waits goes to it;
- a press or a Return made before it was up, or right as it came, answers nothing;
- Return never answers, with one app or several; of several none is chosen beforehand, and an app that
  cannot be opened cannot be chosen;
- the yes carries the app's id and a token of the answering press; Cancel and Escape say no;
- the portal is told of a lock and of each asking, a lock ends the question, and one that the portal takes
  back goes;
- long names, ids and kinds push no button off the screen;
- with a full store nothing is promised, and the apps being unknown for a moment changes nothing;
- one question at a time: the one about an environment (link_question.py) waits while this one stands;
- a screen reader is told the question, each app, its id and its source.

The desktop is the launcher's check's (../desktop/apps/shell-launcher/test/launcher.py).

    python3 ../desktop/apps/shell-questions/test/web_link_question.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, signal, socket, subprocess, sys, threading, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
import launcher  # noqa: E402
from launcher import BUNDLE, Desktop, ask_ok  # noqa: E402
from link_question import Environments  # noqa: E402
from switcher import Window  # noqa: E402

WIDTH, HEIGHT = 1200, 800
ESC, TAB, ENTER, SPACE = 1, 15, 28, 57
NAME = "com.rougeos.LinkQuestions"
BROWSER, CHAT, POST = "org.example.Browser", "org.example.Chat", "org.example.Post"


def app(id, name, source="flathub", can_open=True):
    return {"id": id, "name": name, "source": source, "can_open": can_open}


class Portal:
    """In the place of rouge-portal: its socket, the question it tells, and each call."""

    def __init__(self, path):
        os.makedirs(os.path.dirname(path), mode=0o700)
        self.calls, self.followers, self.question, self.check = [], [], None, None
        self.lock = threading.Lock()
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
        with self.lock:
            if method == "Watch":
                self.followers.append(caller)
                self.tell_one(caller)
                return
            self.calls.append((method, parameters))
        if method in ("Answer", "Close"):
            self.ask(None)
        caller.sendall(json.dumps({"parameters": {}}).encode() + b"\0")
        caller.close()

    def tell_one(self, caller):
        try:
            caller.sendall(json.dumps({"parameters": {"question": self.question, "check": self.check}, "continues": True}).encode() + b"\0")
        except OSError:
            pass

    def tell(self):
        for caller in self.followers:
            self.tell_one(caller)

    def ask(self, question):
        with self.lock:
            self.question = question
            self.tell()

    def asks_the_screen(self, number):
        with self.lock:
            self.check = number
            self.tell()

    def of(self, method):
        return [p for m, p in self.calls if m == method]

    def ends(self):
        """The yeses and noes."""
        return [(m, p) for m, p in self.calls if m in ("Answer", "Close")]


class Links:
    def __init__(self):
        self.windows, self.asked = [], 0

        def prepare(desktop):
            desktop.install(BROWSER, "Browser")
            for id, name in ((CHAT, "Chat"), (POST, "Post")):
                desktop.install(id, name)
            self.portal = Portal(desktop.at("rouge-portal", "links"))

        self.d = Desktop(BUNDLE, {}, prepare=prepare)
        self.up = bool(wait_for(lambda: self.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: self.portal.followers, 15))

    def window(self):
        ask_ok(self.d.ctl, {"cmd": "test_units", "entries": self.d.apps, "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{BROWSER}@1.service"})
        opened = Window(self.d, BROWSER)
        self.windows.append(opened)
        return opened

    def token(self):
        """A token for a press of the person's, on the bare bar."""
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": 200, "y": 14})
        return ask(self.d.ctl, {"cmd": "test_token"})["token"]

    def ask(self, apps, token=None, scheme="example", number=None, is_kept=True):
        self.asked += 1
        self.portal.calls.clear()
        self.portal.ask({"number": number or f"weblink-t-{self.asked}", "browser": BROWSER, "scheme": scheme, "token": token or "no-press", "apps": apps, "kept": is_kept})
        return self.comes()

    def surface(self):
        # The surface by its name, while it is shown. (This dialog is all of its surface, and the surface's
        # testID is then in no node of the tree.)
        node = self.d.node("question")
        return node if node and "shown" in node.get("states", []) else None

    def comes(self):
        return bool(wait_for(self.surface, 8, 0.02))

    def goes(self):
        return bool(wait_for(lambda: self.surface() is None, 5, 0.02))

    def click(self, id):
        node = wait_for(lambda: self.d.node(id), 5)
        if not node:
            raise LookupError(f"no {id} to press")
        x, y, w, h = node["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def ended(self):
        wait_for(lambda: self.portal.ends(), 4, 0.02)
        return self.portal.ends()

    def focused(self):
        return self.d.focused()

    def states(self, id):
        return (self.d.node(id) or {}).get("states", [])

    def height(self, id):
        return ((self.d.node(id) or {}).get("bounds") or [0, 0, 0, 0])[3]

    def helpers(self):
        """The desktop's system helpers, which read what is installed (kit-system): every process of that
        name under this compositor."""
        parent, found = {}, []
        for pid in filter(str.isdigit, os.listdir("/proc")):
            try:
                with open(f"/proc/{pid}/stat") as f:
                    parent[int(pid)] = int(f.read().rsplit(")", 1)[1].split()[1])
                with open(f"/proc/{pid}/cmdline", "rb") as f:
                    if os.path.basename(f.read().split(b"\0")[0]) == b"kit-system":
                        found.append(int(pid))
            except (OSError, IndexError, ValueError):
                pass

        def is_under(pid):
            while pid > 1:
                if pid == self.d.p.pid:
                    return True
                pid = parent.get(pid, 0)
            return False

        return [pid for pid in found if is_under(pid)]

    def stop(self, name):
        for w in self.windows:
            w.close()
        self.d.stop(name)


def answers():
    q = Links()
    try:
        q.window()
        mine = wait_for(q.focused, 10)
        time.sleep(1)
        check("web-link.no-question-shows-nothing", q.up and bool(mine) and q.surface() is None, {"up": q.up, "focused": mine})

        # Without a press it takes no keyboard; the key to what waits goes to it.
        came = q.ask([app(CHAT, "Chat")])
        time.sleep(0.8)
        q.d.key(ESC)
        time.sleep(0.5)
        check("web-link.takes-no-keyboard-by-itself", came and q.focused() == mine and not q.portal.ends() and q.surface() is not None, {"came": came, "focused": q.focused(), "calls": q.portal.calls})
        q.d.to_what_waits()
        time.sleep(0.5)
        q.d.key(ESC)
        ends = q.ended()
        check("web-link.the-key-goes-to-it-and-escape-is-no", ends == [("Close", {"number": "weblink-t-1"})] and q.goes(), ends)

        # One app: Return never answers; a press at once does nothing; Return held from before nothing.
        q.d.key(ENTER, "press")
        given = q.token()
        came = q.ask([app(CHAT, "Chat")], given)
        q.d.key(ENTER, "release")
        q.click("open-with-confirm")
        q.d.key(ENTER)
        time.sleep(1.2)
        q.d.key(ENTER)
        time.sleep(0.5)
        check("web-link.one-app-takes-no-return-and-no-early-press", came and not q.portal.ends() and q.surface() is not None, {"came": came, "calls": q.portal.calls, "focused": q.focused()})
        q.click("open-with-confirm")
        ends = q.ended()
        said = ends and ends[0][1]
        check("web-link.a-yes-names-the-app-and-carries-a-token", len(ends) == 1 and ends[0][0] == "Answer" and said["app"] == CHAT and said["number"] == "weblink-t-2" and len(said.get("token", "")) > 8 and said["token"] != given and q.goes(),
              {"ends": [(m, p.get("app")) for m, p in ends]})

        came = q.ask([app(CHAT, "Chat")], q.token())
        time.sleep(1)
        q.click("open-with-cancel")
        check("web-link.cancel-is-no", came and [m for m, _ in q.ended()] == ["Close"] and q.goes(), q.portal.calls)

        # Several: nothing chosen, so no Return and no Open; an app that cannot open is not chosen.
        came = q.ask([app(CHAT, "Chat"), app(POST, "Post"), app("org.example.Refused", "Refused", can_open=False)], q.token())
        time.sleep(1.2)
        q.d.key(ENTER)
        q.click("open-with-confirm")
        q.click("open-with-org.example.Refused")
        time.sleep(0.5)
        q.d.key(ENTER)
        q.click("open-with-confirm")
        time.sleep(0.8)
        check("web-link.several-take-nothing-before-a-choice", came and not q.portal.ends(), {"came": came, "calls": q.portal.calls})
        q.click(f"open-with-{POST}")
        time.sleep(0.5)
        check("web-link.choosing-is-not-answering", not q.portal.ends(), q.portal.calls)
        q.d.key(ENTER)
        time.sleep(0.8)
        check("web-link.return-answers-no-link", not q.portal.ends() and q.surface() is not None, q.portal.calls)
        q.click("open-with-confirm")
        ends = q.ended()
        check("web-link.open-answers-the-chosen-one", [(m, p.get("app")) for m, p in ends] == [("Answer", POST)] and q.goes(), [(m, p.get("app")) for m, p in ends])

        # The request ended.
        came = q.ask([app(CHAT, "Chat")], q.token())
        q.portal.ask(None)
        check("web-link.a-request-that-ends-takes-it-away", came and q.goes() and not q.portal.ends(), {"came": came, "calls": q.portal.calls})

        # The screen.
        came = q.ask([app(CHAT, "Chat")], q.token())
        q.portal.asks_the_screen(7)
        told = bool(wait_for(lambda: {"locked": False, "check": 7} in q.portal.of("Screen"), 4))
        check("web-link.says-how-the-screen-is-when-asked", came and told, q.portal.of("Screen"))
        ask_ok(q.d.ctl, {"cmd": "lock"})
        closed = [m for m, _ in q.ended()]
        said_locked = bool(wait_for(lambda: any(p["locked"] for p in q.portal.of("Screen")), 4))
        check("web-link.a-lock-ends-it", closed == ["Close"] and said_locked and q.goes(), {"ends": closed, "screen": q.portal.of("Screen")})
        q.portal.asks_the_screen(None)
        came = q.ask([app(CHAT, "Chat")], number="weblink-behind")
        time.sleep(1)
        behind = q.surface()
        ask_ok(q.d.ctl, {"cmd": "unlock"})
        time.sleep(1.5)
        check("web-link.none-behind-the-lock-and-none-after", behind is None and q.surface() is None and [m for m, _ in q.portal.ends()] == ["Close"], {"behind": bool(behind), "calls": q.portal.calls})

        # Long words.
        kind = ("org.example." + "averylongkind." * 18)[:255]
        long = app(("org.example." + "averylongpartofanid." * 12 + "App")[:255], "The Extraordinarily Long Name of an Example Application for All"[:64], "A Very Long Source Name That Goes On for Sixty Four Characters.")
        came = q.ask([long], q.token(), scheme=kind)
        time.sleep(1)
        boxes = {id: (q.d.node(id) or {}).get("bounds") for id in ("open-with", "open-with-confirm", "open-with-cancel")}
        inside = all(b and b[0] >= 0 and b[1] >= 0 and b[0] + b[2] <= WIDTH and b[1] + b[3] <= HEIGHT and b[2] > 0 and b[3] > 0 for b in boxes.values())
        check("web-link.long-words-push-nothing-off", came and inside, boxes)
        q.portal.ask(None)
        q.goes()

        # The store is full: the dialog is shorter by what it would have promised.
        came = q.ask([app(CHAT, "Chat")], q.token())
        time.sleep(1)
        promising = q.height("open-with")
        q.portal.ask(None)
        q.goes()
        came = q.ask([app(CHAT, "Chat")], q.token(), is_kept=False) and came
        time.sleep(1)
        silent = q.height("open-with")
        check("web-link.a-full-store-promises-nothing", came and 0 < silent < promising, {"came": came, "promising": promising, "silent": silent})
        q.portal.ask(None)
        q.goes()

        # What is installed is unknown for a moment: the dialog stays the one it was, with its choice.
        came = q.ask([app(CHAT, "Chat"), app(POST, "Post")], q.token())
        time.sleep(1.2)
        q.click(f"open-with-{POST}")
        chosen = bool(wait_for(lambda: "selected" in q.states(f"open-with-{POST}"), 4, 0.05))
        ended = q.helpers()
        for pid in ended:
            os.kill(pid, signal.SIGKILL)
        # (It is started again after a second.)
        time.sleep(3)
        states = q.states(f"open-with-{POST}")
        check("web-link.unknown-names-keep-the-dialog", came and chosen and bool(ended) and q.surface() is not None and bool(q.d.node("open-with-confirm")) and "selected" in states and not q.portal.ends(),
              {"came": came, "chosen": chosen, "helpers": len(ended), "states": states})
        q.portal.ask(None)
        q.goes()

        # The environment's question arrives while this one stands: it is not there before this one ends.
        service = Environments(q.d.at("rouge-environments"))
        came = q.ask([app(CHAT, "Chat")], q.token())
        service.ask(CHAT)
        read = bool(wait_for(lambda: service.asked > 0, 8, 0.02))
        time.sleep(1.5)
        both = q.d.node("link-card") is not None
        q.portal.ask(None)
        after = bool(wait_for(lambda: q.d.node("link-card"), 8, 0.05))
        check("web-link.one-question-at-a-time", came and read and not both and after and q.d.node("open-with") is None,
              {"came": came, "read": read, "both": both, "after": after})
    finally:
        q.stop("web-link-question")


def assistive(is_on):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)


def heard():
    """What an assistive client finds of the dialog."""
    assistive(True)
    q = Links()
    try:
        reader = Client(q.d.pid())
        came = q.ask([app(CHAT, "Chat"), app(POST, None, "beta")], q.token())
        time.sleep(1.5)
        # All that a reader is told of: in it, what was asked and each app, not the card's own words.
        name = " ".join(n["name"] for n in reader.walk())
        for mark in ("\u2068", "\u2069", "\\u2068", "\\u2069"):
            name = name.replace(mark, "")
        wanted = ["Browser", "example", "Chat", "flathub", CHAT, POST, "beta"]
        check("web-link.heard.the-question-and-every-app", q.up and came and all(word in name for word in wanted), {"missing": [w for w in wanted if w not in name], "name": name[:600]})
        q.portal.ask(None)
        q.goes()
    finally:
        q.stop("web-link-question-heard")
        assistive(False)


def main():
    if not os.path.exists(BUNDLE):
        check("web-link.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("web-link.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED web-link-question: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    else:
        for part in (answers, heard):
            try:
                part()
            except Exception as e:  # noqa: BLE001
                lines = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename == __file__]
                check(f"web-link.{part.__name__}.ran-to-its-end", False, {"error": repr(e), "lines": lines})
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
