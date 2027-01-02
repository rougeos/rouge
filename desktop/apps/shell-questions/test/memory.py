#!/usr/bin/env python3
"""The question when memory runs out, in the desktop's one program under our compositor (T2487), over a
stand-in for the compositor's lines about it (desktop/compositor/docs/memory-line.md): a relay on the
program's feed puts the key `memory` in the state lines, and keeps the program's orders for the check.

- its surface is there before anything is paused, with nothing in it, as large as it ever is, and takes
  neither a press nor the keyboard;
- the question has the keyboard and starts at Resume: Space, Return and Escape go on, and none of them
  ends an app;
- by the keyboard alone an app is reached and ended; the units of one app are one row and one order;
- an app that ends says so, and its button takes no second press; after it the question says whether that
  was enough;
- an order that is not taken is told, and the question stands; also one that is refused after its app was said
  to be quitting, and then nothing is said of what came of it;
- it says that its picture is there for each number that a state has, also where nothing else changed;
- with twelve apps, another person's and a long name, the title and Resume are in sight;
- nothing of it is there behind the lock; it goes when nothing is paused, and the keyboard is where it was;
- when the program ends while the question stands, the next one draws it as it is and orders nothing;
- a screen reader finds a dialog with its name, and each button with its app's name, windows and memory;
  what assistive technology itself asks of a button orders nothing, and a sentence says which key does it;
- it hears which app is quitting and what came of it, the second time too, and the focus goes to Resume from
  the button of an app that quits.

Which press counts is the compositor's to judge, and its own check. The desktop is the one of kit/tests/lib/desktop.py.

    python3 ../desktop/apps/shell-questions/test/memory.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, signal, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from assistive import assistive  # noqa: E402
from atspi import Client, said  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from sway import window  # noqa: E402
from desktop import BUNDLE, HELPER, HELPERS, SCREEN, Desktop, ask_ok  # noqa: E402

ENTER, ESC, TAB, SPACE = 28, 1, 15, 57
SIZE = [672, 640]
# Where the surface is: in the middle along the top edge, 56 below the menu bar's 28 (memoryQuestion.tsx).
LEFT, TOP = (SCREEN[0] - SIZE[0]) // 2, 28 + 56
MB = 1_000_000
DRAW, MAIL = "org.example.Draw", "org.example.Mail"
DIALOG, BUTTON = 16, 43

# Between the compositor and the program. `memory` is what the state lines have under that key; `say` is a
# line of its own, once; the program's orders go into `orders`, and not to a compositor that knows none.
RELAY = """import json, os, select, socket, sys
folder, command, fd = sys.argv[1], sys.argv[2:], int(os.environ["ROUGE_SHELL_FEED"])
at = lambda name: os.path.join(folder, name)
theirs, (ours, program) = socket.socket(fileno=os.dup(fd)), socket.socketpair()
if os.fork():
    os.dup2(program.fileno(), fd)
    os.set_inheritable(fd, True)
    os.execvp(command[0], command)
kept = {theirs.fileno(), ours.fileno()}
for other in range(3, 256):
    if other not in kept:
        try:
            os.close(other)
        except OSError:
            pass
pending, state, given = {theirs: b"", ours: b""}, None, None


def read(name):
    try:
        with open(at(name)) as f:
            return f.read()
    except OSError:
        return ""


def tell():
    line = {k: v for k, v in state.items() if k != "memory"}
    ours.sendall((json.dumps({**line, **({"memory": json.loads(given)} if given else {})}) + "\\n").encode())


while True:
    for ready in select.select(list(pending), [], [], 0.02)[0]:
        said = ready.recv(65536)
        if not said:
            os._exit(0)
        *lines, pending[ready] = (pending[ready] + said).split(b"\\n")
        for line in lines:
            message = json.loads(line) if line.strip() else {}
            if ready is theirs and "focus" in message:
                state = message
                tell()
            elif ready is ours and "memory" in message:
                with open(at("orders"), "a") as f:
                    f.write(line.decode() + "\\n")
            else:
                (ours if ready is theirs else theirs).sendall(line + b"\\n")
    now = read("memory")
    if state is not None and now != (given or ""):
        given = now
        tell()
    say = read("say")
    if say:
        os.unlink(at("say"))
        ours.sendall(say.encode() + b"\\n")
"""


def unit(id, app, megabytes, windows=1, **more):
    return {"id": id, "app": app, "name": f"app-{app}-{id}.scope", "kind": "app", "windows": windows, "bytes": megabytes * MB, **more}


class Memory:
    def __init__(self):
        through = []

        def prepare(desktop):
            desktop.install(DRAW, "Draw")
            desktop.install(MAIL, "Mail")
            with open(desktop.at("relay.py"), "w") as f:
                f.write(RELAY)
            through[:] = [sys.executable, desktop.at("relay.py"), desktop.work]

        # (A compositor that knew of the question would keep its surface off the screen: the guard says nothing here.)
        self.d = Desktop(BUNDLE, prepare=prepare, through=through, without=("memory",))
        self.opened = []

    def write(self, name, text):
        with open(self.d.at(name + ".new"), "w") as f:
            f.write(text)
        os.rename(self.d.at(name + ".new"), self.d.at(name))

    def tell(self, units=None, enough=False, **more):
        """What is paused; with nothing given, nothing is."""
        memory = more if units is None else {"enough": enough, "units": units, **more}
        self.write("memory", json.dumps(memory) if memory else "")

    def lines(self):
        try:
            with open(self.d.at("orders")) as f:
                return [json.loads(line) for line in f]
        except OSError:
            return []

    def orders(self):
        return [line for line in self.lines() if line["memory"] != "drawn"]

    def drawn(self):
        """The numbers of the states whose picture it said is there."""
        return [line["n"] for line in self.lines() if line["memory"] == "drawn"]

    def ordered(self, since):
        """The orders after the first `since`, once there is one."""
        wait_for(lambda: len(self.orders()) > since, 3, 0.02)
        time.sleep(0.2)
        return self.orders()[since:]

    def question(self):
        return self.d.node("memory-question")

    def comes(self):
        return bool(wait_for(self.question, 8, 0.02))

    def goes(self):
        return bool(wait_for(lambda: self.question() is None, 5, 0.02))

    def states(self, id):
        return (self.d.node(id) or {}).get("states") or []

    def said(self, id):
        """Every text in the element."""
        def texts(node):
            own = [str(node.get(k)) for k in ("label", "value", "text") if node.get(k)]
            return own + [t for child in node.get("children") or [] for t in texts(child)]
        return " ".join(texts(self.d.node(id) or {})).replace("\u2068", "").replace("\u2069", "")

    def row(self, id):
        """The words of a row of the list: its name, its line below and its value (sectionRow.tsx)."""
        return " ".join(self.said(f"{id}-{part}") for part in ("label", "detail", "value"))

    def rows(self):
        found = []

        def walk(node):
            id = node.get("id") or ""
            if id.startswith("memory-app-") and id.endswith("-label"):
                found.append(id[len("memory-app-"):-len("-label")])
            for child in node.get("children") or []:
                walk(child)
        walk(self.d.tree())
        return found

    def press(self, id):
        x, y, w, h = self.d.node(id)["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(LEFT + x + w / 2), "y": round(TOP + y + h / 2)})

    def focus(self):
        ids = ["memory-question-confirm", *(f"memory-end-{row}" for row in self.rows())]
        return next((id for id in ids if "focused" in self.states(id)), None)

    def stop(self, name):
        for w in self.opened:
            w.stop()
        self.d.stop(name)


def started():
    m = Memory()
    up = bool(wait_for(lambda: m.d.node("menu-bar-clock"), 30)) and bool(m.d.is_ready())
    m.opened.append(window(m.d.ours))
    return m, up and wait_for(m.d.focused, 10)


def answers():
    m, mine = started()
    try:
        surface = wait_for(lambda: m.d.node("memory-surface"), 5) or {}
        ask_ok(m.d.ctl, {"cmd": "test_click", "x": SCREEN[0] // 2, "y": SCREEN[1] // 2})
        time.sleep(0.3)
        check("memory.there-before-it-is-needed", bool(mine) and (surface.get("bounds") or [])[2:] == SIZE and m.question() is None and m.d.focused() == mine and not m.orders(),
              {"surface": surface.get("bounds"), "window": mine, "focused": m.d.focused()})

        # Two units of one app, which together have more than the other app.
        two = [unit("1", MAIL, 900, 3), unit("2", DRAW, 700, 1), unit("3", DRAW, 500, 1)]
        m.tell(two)
        came = m.comes()
        first = wait_for(m.focus, 3)
        rows = m.rows()
        check("memory.lists-what-is-paused", came and rows == [f"app {DRAW}", f"app {MAIL}"] and all(w in m.row(f"memory-app-app {DRAW}") for w in ("Draw", "2 windows", "1.2 GB")),
              {"rows": rows, "said": m.row(f"memory-app-app {DRAW}")})
        check("memory.starts-at-resume", first == "memory-question-confirm", {"focus": first})
        for name, key in (("space", SPACE), ("return", ENTER), ("escape", ESC)):
            before = len(m.orders())
            m.d.key(key)
            got = m.ordered(before)
            check(f"memory.{name}-goes-on", got == [{"memory": "goOn"}] and m.question() is not None, {"orders": got})

        # By the keyboard alone, to the second app.
        for _ in range(6):
            if m.focus() == f"memory-end-app {MAIL}":
                break
            m.d.key(TAB)
            time.sleep(0.1)
        at, before = m.focus(), len(m.orders())
        m.d.key(SPACE)
        got = m.ordered(before)
        check("memory.ends-one-by-the-keyboard", at == f"memory-end-app {MAIL}" and got == [{"memory": "end", "ids": ["1"]}], {"focus": at, "orders": got})
        before = len(m.orders())
        m.press(f"memory-end-app {DRAW}")
        got = m.ordered(before)
        check("memory.ends-every-unit-of-an-app-at-once", got == [{"memory": "end", "ids": ["2", "3"]}], {"orders": got})

        # It ends, and takes no second press; then how that left things.
        m.tell([two[0], {**two[1], "ending": True}, {**two[2], "ending": True}])
        ending = bool(wait_for(lambda: "Quitting" in m.row(f"memory-app-app {DRAW}"), 3))
        before = len(m.orders())
        m.press(f"memory-end-app {DRAW}")
        time.sleep(0.5)
        check("memory.one-that-ends-takes-no-second-press", ending and len(m.orders()) == before, {"ending": ending, "orders": m.orders()[before:]})
        said = {}
        for enough, words in ((False, "That was not enough."), (True, "There is room again.")):
            m.tell(two[:1], enough=enough)
            said[words] = bool(wait_for(lambda: words in m.said("memory-question"), 3))
        check("memory.says-whether-that-was-enough", all(said.values()), said)
        m.write("say", '{"memory":"refused"}')
        failed = bool(wait_for(lambda: m.d.node("memory-failed"), 3))
        check("memory.an-order-not-taken-is-told", failed and m.question() is not None, {"told": failed})

        unasked = m.drawn()
        for n in (4, 5):
            m.tell(two[:1], enough=True, n=n)
            wait_for(lambda: n in m.drawn(), 3, 0.02)
        check("memory.says-that-each-picture-is-there", not unasked and m.drawn() == [4, 5] and bool(m.d.node("memory-failed")),
              {"with no number": unasked, "drawn": m.drawn(), "still told that an order was not taken": bool(m.d.node("memory-failed"))})

        # Behind the lock it has nothing to show, and the next question starts afresh.
        m.tell(locked=True)
        gone = m.goes()
        m.tell(two)
        again = m.comes() and "Everything is paused" in m.said("memory-question")
        check("memory.nothing-behind-the-lock", gone and again, {"gone": gone, "afresh": again})
        m.tell()
        gone = m.goes()
        back = bool(wait_for(lambda: m.d.focused() == mine, 3))
        check("memory.goes-and-gives-the-keyboard-back", gone and back, {"gone": gone, "focused": m.d.focused(), "was": mine})

        # The program ends while the question stands.
        m.tell(two)
        came, before, first = m.comes(), len(m.orders()), m.d.pid()
        os.kill(first, signal.SIGKILL)
        other = bool(wait_for(lambda: m.d.pid() != first, 20))
        stands = other and bool(wait_for(lambda: m.question() and m.rows() == rows, 30))
        check("memory.comes-back-with-the-next-program", came and stands and len(m.orders()) == before, {"another": other, "rows": m.rows(), "orders": m.orders()[before:]})
    finally:
        m.stop("memory")


def many():
    m, mine = started()
    try:
        long = "org.example.AdventuresInTheKingdomOfTheSevenPaintedMountainsDefinitiveAnniversaryEdition"
        units = [unit("0", long, 5000), *(unit(str(n), f"org.example.App{n}", 1000 - n) for n in range(1, 12)), {**unit("12", None, 40, 0), "kind": "container"}]
        m.tell(units, others=3200 * MB)
        came = m.comes()
        x, y, w, h = (m.question() or {"bounds": [0, 0, 0, 0]})["bounds"]
        _, top, _, tall = (m.d.node("memory-question-confirm") or {"bounds": [0, 0, 0, 0]})["bounds"]
        others = m.row("memory-others")
        check("memory.many-fit-the-surface", came and y >= 0 and x >= 0 and x + w <= SIZE[0] and y + h <= SIZE[1] and tall > 0 and top + tall <= y + h and len(m.rows()) == 13 and "3.2 GB" in others,
              {"dialog": [x, y, w, h], "resume": [top, tall], "rows": len(m.rows()), "others": others})
        m.tell([], others=9000 * MB)
        alone = bool(wait_for(lambda: "Only the other people" in m.said("memory-question"), 3)) and not m.rows()
        check("memory.only-another-person-s", alone, {"said": m.said("memory-question")[:200]})
    finally:
        m.stop("memory-many")


def heard():
    assistive(True)
    m, mine = started()
    try:
        m.tell([unit("1", MAIL, 900, 3), unit("2", DRAW, 700, 1)])
        came, reader = m.comes(), Client(m.d.pid())
        find = lambda name, role: wait_for(lambda: reader.find(name, role), 5, 0.2)
        found = {name: bool(find(name, role)) for name, role in
                 (("Your Computer Is Out of Memory", DIALOG), ("Resume", BUTTON), ("Force Quit Mail", BUTTON), ("Force Quit Draw", BUTTON))}
        button, before = reader.find("Force Quit Mail", BUTTON), len(m.orders())
        with reader.events() as e:
            button and reader.call(button["path"], "org.a11y.atspi.Action.DoAction", "0")
            time.sleep(1.2)
            told = [line for line in e.lines if "Announcement" in line]
        check("memory.what-an-aid-asks-orders-nothing", bool(button) and len(m.orders()) == before and any("Go to it with Tab, then press Space." in line for line in told),
              {"button": bool(button), "orders": m.orders()[before:], "told": told})
        check("memory.a-reader-finds-each-by-name", came and all(found.values()), found if all(found.values()) else {**found, "all": [(n["name"], n["role"]) for n in reader.walk()][:60]})
        about = {app: (reader.prop((find(f"Force Quit {app}", BUTTON) or {}).get("path", "/"), "Accessible", "Description") or "") for app in ("Mail", "Draw")}
        check("memory.a-reader-hears-what-each-holds", "3 windows, 900 MB" in about["Mail"] and "1 window, 700 MB" in about["Draw"], about)

        # Refused late: the compositor says so first, and then the list with nothing that is quitting (paused.rs).
        mail, draw = unit("1", MAIL, 900, 3), unit("2", DRAW, 700, 1)
        with reader.events() as e:
            m.tell([{**mail, "ending": True}, draw])
            quitting = bool(wait_for(lambda: "Quitting" in m.row(f"memory-app-app {MAIL}"), 3))
            m.write("say", '{"memory":"refused"}')
            failed = bool(wait_for(lambda: m.d.node("memory-failed"), 3))
            m.tell([mail, draw])
            back = bool(wait_for(lambda: "Quitting" not in m.row(f"memory-app-app {MAIL}"), 3))
            time.sleep(0.5)
        late = said(e.lines)
        check("memory.one-refused-late-says-that-alone", quitting and failed and back and bool(m.d.node("memory-failed")) and "Everything is paused" in m.said("memory-question") and late == ["Quitting Mail\u2026", "That did not work. Try again."],
              {"quitting": quitting, "told": failed, "back": back, "still told": bool(m.d.node("memory-failed")), "heard": late})

        # What follows a Force Quit by the keyboard, for two apps after each other.
        for _ in range(6):
            if m.focus() == f"memory-end-app {MAIL}":
                break
            m.d.key(TAB)
            time.sleep(0.1)
        at, heard, focus = m.focus(), [], []
        film = unit("3", "org.example.Film", 90, 1)
        for units in ([{**mail, "ending": True}, draw, film], [draw, film], [{**draw, "ending": True}, film], [film]):
            with reader.events() as e:
                m.tell(units)
                time.sleep(1.2)
            heard.append(said(e.lines))
            focus.append(m.focus())
        words = ("Quitting Mail\u2026", "That was not enough.", "Quitting Draw\u2026", "That was not enough.")
        check("memory.a-reader-hears-what-follows", all(len(lines) == 1 and lines[0].startswith(word) for lines, word in zip(heard, words)), {"heard": heard})
        check("memory.the-focus-goes-to-resume-from-one-that-quits", at == f"memory-end-app {MAIL}" and focus == ["memory-question-confirm"] * 4, {"first": at, "after each": focus})
    finally:
        m.stop("memory-heard")
        assistive(False)


def main():
    if not os.path.exists(BUNDLE):
        check("memory.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("memory.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED memory: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    elif HELPER is None:
        check("memory.system-helper", False, "no system helper, so no app has a name: none at " + ", ".join(HELPERS))
    else:
        answers()
        many()
        heard()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
