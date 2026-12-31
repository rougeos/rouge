#!/usr/bin/env python3
"""A question for an administrator over the open desktop, as the program of the locked screen draws it, as it ships,
under our compositor (T2380). The compositor's own check (desktop/compositor/test/steps/question_stands.py) holds
what has the input, what counts and what is said to the account service; this one holds the program:

- it is drawn in time, on its own surface, with what it asks, who is signed in and whose password it wants;
- a dot for each character is drawn, and none is in what it says of itself to assistive technology;
- each word of the service has its sentence, and Return, Tab and a press on its buttons do what they say;
- another administrator is chosen from its menu, by the keys and by the pointer;
- it goes at once, and the next one starts afresh;
- the accessibility bus is told what there is to hear at the lock's field and at each key of the question, and
  a character typed after the first puts nothing on it (T2610);
- the question whether it is the person (T2530) says who asks, with the app's installed name, and that it needs a
  press where its app is not in front, which a press beside its card is not;
- a name of many marks and joiners draws nothing over the app's id or the line under them;
- the accessibility tree, read as a screen reader reads it, holds the locked screen while it is locked, nothing of
  it while the desktop is open, a question alone while one stands there, and nothing of a question once it locks.

The account service is a stand-in, with the words of desktop/compositor/test/administrator-lines.jsonl. Our
compositor's binary as for the locked screen's check (lock.py). Linux:

    python3 ../desktop/apps/lock/test/question.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, re, shutil, socket, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
APP = os.path.join(KIT, "..", "desktop", "apps", "lock")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from atspi import Client, bus_address  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, start, stop, wait_for  # noqa: E402
from kitapp import Inspect, InspectError, find, inspect_path  # noqa: E402
from pixels import png_rows  # noqa: E402
from signIn import child_that_draws  # noqa: E402

BUNDLE = os.path.join(APP, "dist", "app.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 1200, 800
KEYS = {"v": 47, "w": 17, "e": 18, "x": 45, "tab": 15, "return": 28, "escape": 1, "down": 108}
# A shared runner is slow: how long something may take that is not timed here.
SOON = 20
MARIE, ADA, TOM = ({"name": n, "user": n.split()[0].lower()} for n in ("Marie Costa", "Ada Brennan", "Tom Okafor"))


class Accounts:
    """The account service's socket: `heard` has what was said on it, a password as its own. The lock's is right."""

    def __init__(self, path):
        self.heard, self.passwords, self.number, self.line = [], [], 8123456789, None
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(4)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        with contextlib.suppress(OSError):
            while True:
                s, _ = self.listener.accept()
                threading.Thread(target=self.hear, args=(s,), daemon=True).start()

    def hear(self, s):
        with contextlib.suppress(OSError, ValueError), s, s.makefile("rb") as told:
            s.sendall(b'{"answer":"ready","people":2,"others":true}\n')
            self.line = s
            for line in iter(told.readline, b""):
                word = json.loads(line)
                if "length" in word:
                    self.passwords.append(told.read(word["length"]))
                    if "question" not in word:
                        s.sendall(b'{"answer":"right"}\n')
                self.heard.append(word)

    def say(self, **word):
        self.line.sendall(json.dumps(word).encode() + b"\n")

    def puts(self, **asked):
        self.number += 1
        self.say(say="ask", question=self.number, **asked)

    def ended(self, how):
        self.say(say="ended", question=self.number, how=how)

    def says(self, op, within=5, **more):
        """That this is the last word."""
        want = {"op": op, "question": self.number, **more}
        return bool(wait_for(lambda: self.heard and self.heard[-1] == want, within, 0.005))


class Bus:
    """Every signal on the accessibility bus from here on, as another program of the person can read them."""

    def __init__(self):
        self.lines = []
        self.p = subprocess.Popen(["dbus-monitor", "--address", bus_address(), "type='signal'"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        threading.Thread(target=lambda: [self.lines.append(line) for line in self.p.stdout], daemon=True).start()

    def mark(self):
        return len(self.lines)

    def since(self, mark):
        return "".join(self.lines[mark:])

    def events(self, mark):
        return re.findall(r"interface=org\.a11y\.atspi\.Event\.\w+; member=(\w+)", self.since(mark))

    def announced(self, mark):
        """The announcements since then, without the marks that nobody hears."""
        found = re.findall(r'member=Announcement\n(?:.*\n)*?\s+variant\s+string "([^"]*)"\n', self.since(mark))
        return [re.sub("[\u200b\u2068\u2069]", "", text) for text in found]

    def hears(self, mark, sentence):
        return bool(wait_for(lambda: any(sentence in said.split("\n") for said in self.announced(mark)), 5, 0.05))


def assistive(*value):
    """Whether programs are told that a reader listens; with a value, sets it."""
    method, more = ("Set", [f"<{value[0]}>"]) if value else ("Get", [])
    out = subprocess.run(["gdbus", "call", "--session", "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus", "--method",
                          f"org.freedesktop.DBus.Properties.{method}", "org.a11y.Status", "IsEnabled", *more], capture_output=True, text=True, check=True)
    return "true" if "true" in out.stdout else "false"


def main():
    if not os.path.exists(BUNDLE):
        check("question.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("question.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED question: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-question-", dir="/tmp")
    was = assistive()
    assistive("true")
    bus = Bus()
    try:
        run(work, bus)
    finally:
        bus.p.terminate()
        assistive(was)
        saved = os.path.join(KIT, "tests", "results", "question")
        os.makedirs(saved, exist_ok=True)
        for name in os.listdir(work):
            if name.endswith(".png"):
                shutil.copy(os.path.join(work, name), saved)
        shutil.rmtree(work, ignore_errors=True)


def run(work, bus):
    folder, script = (os.path.join(work, n) for n in ("shell.d", "start"))
    os.mkdir(folder, 0o700)
    inspect = Inspect(inspect_path(os.path.join(work, "inspect")))
    os.makedirs(os.path.join(work, "data", "applications"))
    with open(os.path.join(work, "data", "applications", "com.example.Vault.desktop"), "w") as f:
        f.write("[Desktop Entry]\nType=Application\nName=Vault Keeper\nExec=/bin/true\n")
    with open(script, "w") as f:
        f.write(f"rm -f {inspect.path} {inspect.path}.renderer\nexec env KIT_INSPECT={inspect.path} "
                f"XDG_DATA_DIRS={work}/data:/usr/local/share:/usr/share DBUS_SYSTEM_BUS_ADDRESS=unix:path={work}/no-bus {shutil.which('node')} {CLI} start --app {APP} --bundle {BUNDLE}\n")
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /bin/sh {script}\nlock = yes\n")
    accounts = Accounts(os.path.join(work, "accounts"))
    env = {"USER": "ada", "KIT_LANG": "en", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(work, "accounts")}
    comp, log, log_path, ctl = start(1, work, "question", "/bin/true", env, (W, H), more=("--shell-folders", folder, "--start", "locked"))

    def told(**order):
        answer = ask(ctl, order)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    program = lambda: told(cmd="lock_state")["program"]
    stands = lambda what="types": told(cmd="lock_state")["question"][what]

    def keys(*names):
        for name in names:
            told(cmd="test_key", code=KEYS[name])

    def picture(name):
        with open(os.path.join(work, f"{name}.png"), "wb") as f:
            f.write(told(cmd="picture")["png"])

    def is_drawn():
        p = program()
        return p["runs"] and p["told"] and p["drawn"] == p["told"] and not told(cmd="frames")["due"]

    def texts(node, inside, is_in=False):
        """Every text of the core's tree inside the element of that id."""
        if isinstance(node, list):
            return [t for n in node for t in texts(n, inside, is_in)]
        if not isinstance(node, dict):
            return []
        is_in = is_in or node.get("id") == inside
        own = [node["text"]] if is_in and isinstance(node.get("text"), str) and node["text"] else []
        return own + [t for v in node.values() if isinstance(v, (dict, list)) for t in texts(v, inside, is_in)]

    def look():
        """What it says: to assistive technology, and as it is drawn."""
        tree = inspect.tree()
        of = lambda name: find(tree, name) or {}
        nodes = inspect.call("nodes")
        drawn = "".join(texts(nodes, "question"))
        # A fault is in the field's bubble, which lets presses through and so is in no accessibility tree (its
        # words are the field's description, which the inspect tree does not have). What is none stands below.
        fault = "".join(texts(nodes, "question-field-error"))
        return {
            "title": of("question-panel").get("label"), "field": of("question-field").get("label"), "line": of("question-message").get("label") or fault,
            "can": bool(of("question-confirm")) and "disabled" not in (of("question-confirm").get("states") or []),
            "dots": drawn.count("•"), "spoken dots": json.dumps(tree, ensure_ascii=False).count("•"), "drawn": drawn,
        }

    def says(within=5, **want):
        """What it says once it says all of `want`, or in the end; and whether it does."""
        last = {}

        def look_again():
            nonlocal last
            with contextlib.suppress(OSError, InspectError):
                last = look() if is_drawn() else {"not drawn": program()}
                return all(k in last and last[k] == v for k, v in want.items())
        return bool(wait_for(look_again, within, 0.03)), last

    def middle(name):
        x, y, w, h = (find(inspect.tree(), name) or {"bounds": (0, 0, 0, 0)})["bounds"]
        assert w > 0 and h > 0 and x >= 0 and y >= 0 and x + w <= W and y + h <= H, f"{name} is not on the screen: {x, y, w, h}"
        return round(x + w / 2), round(y + h / 2)

    def click(x, y):
        for state in ("press", "release"):
            told(cmd="test_button", x=x, y=y, state=state)

    def counts():
        assert wait_for(stands, 5, 0.02), f"no key counts: {told(cmd='lock_state')}"

    reader = None

    def objects(is_right):
        """The program's objects on the accessibility bus, once `is_right` of them or in the end."""
        nonlocal reader
        reader = reader or Client(child_that_draws(comp.pid))
        found = []

        def look_again():
            nonlocal found
            found = reader.walk()
            return is_right(found)
        return bool(wait_for(look_again, 5, 0.1)), found

    # Under the application and its windows. (A mark that nobody hears is no name.)
    names_in = lambda found: [n["name"] for n in found if n["depth"] > 1 and n["name"].replace("\\u200b", "")]
    # (The role's number where the bus gives no name for it.)
    dialogs = lambda found: [n["name"] for n in found if n["role"] in ("dialog", "16")]

    def is_locked_screen(found):
        return "Power" in names_in(found) and any(name.startswith("Password for ") for name in names_in(found))

    def outside(found):
        """What has a name in a window that has no question."""
        windows = []
        for n in found:
            if n["depth"] == 1:
                windows.append([])
            if windows:
                windows[-1].append(n)
        return [name for window in windows if not dialogs(window) for name in names_in(window)]

    def is_question_alone(title):
        ok, found = objects(lambda found: dialogs(found) == [title] and not outside(found))
        return ok, {"outside the question's window": outside(found), "dialogs": dialogs(found)}

    def is_gone():
        return bool(wait_for(lambda: not stands("stands") and is_drawn() and find(inspect.tree(), "question-panel") is None, 5, 0.03))

    def tries(*typed):
        """A password is typed and sent: whether the service has it."""
        n = len(accounts.passwords)
        keys(*typed, "return")
        return bool(wait_for(lambda: len(accounts.passwords) > n, 5, 0.01)) and accounts.passwords[-1] == "".join(typed).encode()

    restart = {"what": "restart", "people": [MARIE], "by": [ADA]}
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15) or not wait_for(is_drawn, SOON) or not wait_for(lambda: accounts.line, SOON):
            check("question.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return
        # (One that starts open has no password, and is asked nothing.)
        hears = {"the lock's field": bool(wait_for(lambda: any("Password for " in said for said in bus.announced(0)), SOON, 0.05))}
        ok, found = objects(is_locked_screen)
        check("question.the-locked-screen-is-in-the-tree", ok, names_in(found))
        # The clock's own words go over the bus as its minute changes, which is not of the typing.
        if (second := time.localtime().tm_sec) > 50:
            time.sleep(61 - second)
        keys("v")
        time.sleep(1)
        second = bus.mark()
        keys("w")
        time.sleep(1)
        traces = {"at the lock": bus.events(second)}
        keys("return")
        if not wait_for(lambda: told(cmd="lock_state")["lock"]["stage"] == "open" and is_drawn(), SOON):
            check("question.opens", False, told(cmd="lock_state"))
            return
        accounts.passwords.clear()
        ok, found = objects(lambda found: not names_in(found))
        check("question.the-open-desktop-has-nothing-of-the-locked-screen", ok, names_in(found))

        first = bus.mark()
        began = time.monotonic()
        accounts.puts(**restart)
        asked = accounts.says("asked")
        took = time.monotonic() - began
        ok, saw = says(title="Restart the Computer?", field="Password for Ada Brennan", line="", can=False, dots=0)
        picture("restart")
        check("question.it-is-drawn-in-time", asked and took < 1.5, {"asked after": round(took, 3), "heard": accounts.heard[-2:]})
        check("question.it-says-what-it-asks", ok and "Marie Costa is signed in." in saw.get("drawn", ""), saw)
        if not asked:
            print("without it there is nothing to answer: the rest is not run", flush=True)
            return

        ok, saw = is_question_alone("Restart the Computer?")
        check("question.an-administrators-question-is-alone-in-the-tree", ok, saw)
        hears["what it asks"] = bus.hears(first, "Restart the Computer?")
        hears["whose password"] = bus.hears(first, "Password for Ada Brennan")
        counts()
        keys("v")
        says(dots=1, can=True)
        time.sleep(1)
        second = bus.mark()
        keys("w", "e")
        ok, saw = says(dots=3, can=True)
        time.sleep(1)
        traces["at the question"] = bus.events(second)
        picture("typed")
        check("question.a-dot-for-each-character-drawn-and-none-said", ok and saw["spoken dots"] == 0, saw)

        # What the service says of it.
        came = {}
        for name, answer, line in (
            ("wrong", {"answer": "wrong", "seconds": 0}, "Incorrect password. Try again."),
            ("busy", {"answer": "busy"}, "Another check is going on. Try again in a moment."),
            ("memory", {"answer": "unavailable", "reason": "memory"}, "There is not enough memory to check the password. Close something and try again."),
            ("not_administrator", {"answer": "unavailable", "reason": "not_administrator"}, "Ada Brennan is no longer an administrator."),
            ("moon", {"answer": "unavailable", "reason": "moon"}, "The password cannot be checked now."),
        ):
            mark = bus.mark()
            keys("return") if name == "wrong" else None
            sent = bool(wait_for(lambda: len(accounts.passwords) == 1, 5, 0.01)) if name == "wrong" else tries("x")
            checking, before = says(line="Checking…", can=False)
            accounts.say(**answer, question=accounts.number)
            ok, saw = says(line=line, dots=0)
            picture(f"answer-{name}")
            came[name] = (sent and checking and ok, before, saw)
            hears[f"why: {name}"] = bus.hears(mark, line)
        check("question.each-word-of-the-service-has-its-sentence", all(ok for ok, *_ in came.values()) and accounts.passwords[0] == b"vwe",
              {name: seen for name, (ok, *seen) in came.items() if not ok} or list(came))

        sent = tries("w", "e")
        accounts.say(answer="right", question=accounts.number)
        yes, gone = accounts.says("confirm"), is_gone()
        accounts.ended("answered")
        check("question.right-and-it-is-gone", sent and yes and gone, {"sent": sent, "confirmed": yes, "gone": gone})

        # By the keys: Tab to Cancel, and Return there.
        accounts.puts(**restart)
        ok, saw = says(title="Restart the Computer?", dots=0, line="")
        accounts.says("asked")
        counts()
        mark = bus.mark()
        keys("tab")
        says()
        hears["Cancel"] = bus.hears(mark, "Cancel, button")
        keys("return")
        no, gone = accounts.says("decline", why="person"), is_gone()
        accounts.ended("declined")
        check("question.tab-and-return-on-cancel", ok and no and gone, {"it was fresh": saw, "said": accounts.heard[-1], "gone": gone})

        # By the pointer, and another administrator.
        accounts.puts(what="shut_down", people=[MARIE], more_people=2, by=[ADA, TOM], more_by=1)
        ok, saw = says(title="Shut Down the Computer?", field="Password for Ada Brennan")
        accounts.says("asked")
        counts()
        picture("two-administrators")
        keys("v")
        typed, _ = says(dots=1)
        mark = bus.mark()
        keys("tab", "return")
        hears["the administrator's menu"] = bus.hears(mark, "Ada Brennan, selected")
        opened = bool(wait_for(lambda: "Tom Okafor" in "".join(texts(inspect.call("nodes"), "question")), 5, 0.03))
        picture("its-menu")
        keys("down")
        hears["another in the menu"] = bus.hears(mark, "Tom Okafor")
        keys("return")
        by_keys, then = says(field="Password for Tom Okafor", dots=0)
        check("question.another-administrator-by-the-keys", ok and typed and opened and by_keys, {"at first": saw, "opened": opened, "then": then})
        x, y = middle("question-administrator")
        click(x, y)
        wait_for(lambda: find(inspect.tree(), "question-administrator-item-0") or "Ada Brennan" in "".join(texts(inspect.call("nodes"), "question")), 5, 0.03)
        says()
        keys("down", "return")
        by_press, then = says(field="Password for Ada Brennan", dots=0)
        check("question.its-menu-opens-by-a-press", by_press, then)
        keys("v", "w")
        says(dots=2, can=True)
        n = len(accounts.passwords)
        click(*middle("question-confirm"))
        sent = bool(wait_for(lambda: len(accounts.passwords) > n, 5, 0.01))
        if sent:
            accounts.say(answer="wrong", seconds=0, question=accounts.number)
        ok, saw = says(line="Incorrect password. Try again.")
        click(*middle("question-cancel"))
        no, gone = accounts.says("decline", why="person"), is_gone()
        accounts.ended("declined")
        check("question.its-buttons-by-the-pointer", sent and accounts.passwords[-1:] == [b"vw"] and ok and no and gone,
              {"sent": sent, "after wrong": saw, "said": accounts.heard[-1], "gone": gone})
        picture("gone")
        check("question.a-reader-hears-each-thing", all(hears.values()), {what: heard for what, heard in hears.items() if not heard} or bus.announced(first)[:6])
        # (That events are seen at all is what the check above shows.)
        check("question.typing-puts-nothing-on-the-bus", not any(traces.values()) and "\u2022" not in bus.since(0), {"events": traces})

        # Whether it is them (T2530): no window of the asking app is in front, so a press comes first. First as it is
        # for now: the app's name is only its own word.
        own = {"what": "reauthenticate", "app": "com.example.Vault", "by": [{**ADA, "own": True}]}
        claim = "The app calls itself “Vault Keeper”. Only the app says so."
        mark = bus.mark()
        accounts.puts(**own, sure="app_says")
        accounts.says("asked")
        counts()
        ok, saw = says(title="Is It Really You?", field="Your password", line="Click here to type your password.", dots=0)
        picture("whether-it-is-you")
        check("question.a-name-that-is-only-the-apps-word-is-said-so", ok and "An app wants to check that it is you." in saw["drawn"] and claim in saw["drawn"] and "com.example.Vault" in saw["drawn"] and "It never sees your password." in saw["drawn"], saw)
        heard = {what: bus.hears(mark, sentence) for what, sentence in (("the title", "Is It Really You?"), ("what is wanted", "An app wants to check that it is you."), ("whose word", claim), ("the press", "Click here to type your password."))}
        click(20, H // 2)
        keys("v")
        time.sleep(0.5)
        ok, saw = says(line="Click here to type your password.", dots=0)
        check("question.a-press-beside-the-card-gives-it-no-keys", ok and not stands("keys"), {"keys": stands("keys"), "says": saw})
        click(*middle("question-asks"))
        took = bool(wait_for(lambda: stands("keys"), 5, 0.02))
        keys("v", "w")
        ok, saw = says(line="", dots=2, can=True)
        check("question.a-press-on-the-card-gives-it-the-keys", took and ok and saw["spoken dots"] == 0, saw)
        alone, saw = is_question_alone("Is It Really You?")
        check("question.the-persons-own-question-is-alone-in-the-tree", alone, saw)
        heard["the field"] = bus.hears(mark, "Your password")
        check("question.a-reader-hears-who-asks-and-what-is-wanted", all(heard.values()) and "\u2022" not in bus.since(0), {what: was for what, was in heard.items() if not was} or bus.announced(mark)[:4])
        n = len(accounts.passwords)
        click(*middle("question-confirm"))
        sent = bool(wait_for(lambda: len(accounts.passwords) > n, 5, 0.01)) and accounts.passwords[-1] == b"vw"
        accounts.say(answer="right", question=accounts.number)
        check("question.the-persons-own-password-is-sent", sent and accounts.says("confirm") and is_gone(), {"sent": sent, "said": accounts.heard[-1]})
        accounts.ended("answered")

        # One of the catalogue's whose line brings no name is as one that only the app names.
        accounts.puts(**{**own, "what": "unlock"}, sure="catalogue")
        accounts.says("asked")
        counts()
        ok, saw = says(title="Unlock with Your Password?", line="Click here to type your password.")
        check("question.a-catalogues-without-its-name-is-the-apps-word", ok and "An app asks for your password to unlock." in saw["drawn"] and claim in saw["drawn"], saw)
        click(*middle("question-cancel"))
        accounts.says("decline", why="person")
        is_gone()
        accounts.ended("declined")

        # Later, with the catalogue's own name in the line.
        accounts.puts(**{**own, "what": "unlock"}, sure="catalogue", app_name="Vault Keeper")
        accounts.says("asked")
        counts()
        ok, saw = says(title="Unlock with Your Password?", line="Click here to type your password.")
        picture("whether-it-is-you-catalogue")
        check("question.a-sure-name-is-in-the-sentence", ok and "“Vault Keeper” asks for your password to unlock." in saw["drawn"].replace("\u2068", "").replace("\u2069", "") and "calls itself" not in saw["drawn"], saw)
        click(*middle("question-cancel"))
        no, gone = accounts.says("decline", why="person"), is_gone()
        accounts.ended("declined")
        check("question.cancel-by-the-pointer-is-no", no and gone, {"said": accounts.heard[-1], "gone": gone})

        # A name of many marks and joiners, installed for the same app: what is above and under it stays as it was.
        def others():
            """The pixels of the card above the name's line, of the app's id and of the line under the field."""
            # (The pointer is off them: it is in the picture.)
            told(cmd="test_motion", x=20, y=20)
            wait_for(lambda: not told(cmd="frames")["due"], SOON, 0.05)
            rows = png_rows(told(cmd="picture")["png"])
            of = lambda name: [round(v) for v in find(inspect.tree(), name)["bounds"]]
            card, app, line = of("question"), of("question-app"), of("question-message")
            # (The name's line ends where the id begins, and is one line high.)
            above = [card[0], card[1], card[2], app[1] - card[1] - 32]
            return [[bytes(rows[j][x * 4:(x + w) * 4]) for j in range(y, y + h)] for x, y, w, h in (above, app, line)]

        def installed_as(name):
            with open(os.path.join(work, "data", "applications", "com.example.Vault.desktop"), "w", encoding="utf-8") as f:
                f.write(f"[Desktop Entry]\nType=Application\nName={name}\nExec=/bin/true\n")
            time.sleep(3)

        def asks_as(called):
            accounts.puts(**own, sure="app_says")
            accounts.says("asked")
            counts()
            ok, saw = says(line="Click here to type your password.")
            named = bool(wait_for(lambda: called in "".join(texts(inspect.call("nodes"), "question")) and is_drawn(), SOON, 0.05))
            return ok and named, saw

        def cancels():
            click(*middle("question-cancel"))
            accounts.says("decline", why="person")
            is_gone()
            accounts.ended("declined")

        installed_as("QzTz")
        ok, saw = asks_as("QzTz")
        plain = others()
        cancels()
        # (Three marks and a joiner, many times over: above the letters, and below them.)
        installed_as("Qz" + ("\u0301" * 3 + "\u200c") * 14 + "Tz" + ("\u0316" * 3 + "\u200c") * 14)
        named, saw = asks_as("Qz")
        piled = others()
        picture("a-name-of-marks")
        changed = [sum(a != b for a, b in zip(one, other)) + abs(len(one) - len(other)) for one, other in zip(plain, piled)]
        check("question.a-name-draws-over-no-other-line", ok and named and changed == [0, 0, 0], {"rows changed above, of the id and of the line": changed, "says": saw.get("drawn")})
        cancels()

        # Locked while a question stands.
        accounts.puts(**restart)
        accounts.says("asked")
        counts()
        told(cmd="lock")

        def has_no_question(found):
            return is_locked_screen(found) and not dialogs(found) and "Restart the Computer?" not in names_in(found)
        ok, found = objects(has_no_question)
        check("question.locked-again-the-tree-has-the-screen-and-no-question", ok, names_in(found))
    finally:
        stop(comp, log, log_path, "question.log")


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
