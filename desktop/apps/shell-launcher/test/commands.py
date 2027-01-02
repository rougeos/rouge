#!/usr/bin/env python3
"""The commands of the app in front, in the launcher (T741; docs/proposals/app-commands-on-the-desktop.md): the
desktop's one program under our compositor, `rouge-menus` as it ships, a bus of the check's own, and an app of ours
(packages/components/test/app/exportedMenus.tsx) whose windows say what has run in them.

- `commands.piece-file`: the program asks to be told where the menus are.
- `.found`: what is typed finds a command by its name, after the apps, with whose it is, its place, its keys and its
  check. One that cannot run now is not there.
- `.runs`: Return runs it once, in the window that has the keyboard again, and the panel is away. `.a-press`: so does the
  pointer.
- `.apps-first`: an app that the same letters find is before the commands, and is the one selected. `.return-opens-the-app`:
  so Return opens it, and runs no command.
- `.of-the-window-in-front`: with two windows, the commands are of the one in front and run in it.
- `.changed-in-front`: the window went while its commands were shown, and another is in front: they go at once, the apps
  over them stay as they are, and nothing is selected if one of them was. Return does nothing then.
  `.another-app-in-front`: so too where that is another app's, whose items have the same numbers.
  `.another-comes-forward`: nor does one run in another app's window that comes over it meanwhile.
- `.as-it-opens`: what the app changed since is there at the next opening. `.held`: and not before.
- `.the-field`: what is done in the field with the focus is found, and works, while the panel has the keyboard.
- `.none`: a window with no menus has none, and nothing of the one before.
- `.silent`: while the app in front does not answer, the apps are found as quickly. `.late`: once it answers, its
  commands are there from the next letter on, and what is on the screen stays until then.
- `.many`: with 2,000 commands a letter's results take no longer than a person sees.
- `.reader-gone`: the reader ends: the launcher goes on without commands, and has them again soon.

The desktop is the one of kit/tests/lib/desktop.py, and what is needed for it
is what the launcher's check needs (launcher.py). Linux:

    python3 ../desktop/apps/shell-launcher/test/commands.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, signal, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (HERE, os.path.join(KIT, "tests", "lib"), os.path.join(KIT, "packages", "components", "test")):
    sys.path.insert(0, folder)
from kitapp import App, line_call  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from desktop import BUNDLE, DOWN, ENTER, ESC, HELPER, SCREEN, Desktop  # noqa: E402
from compositor import ask, wait_for  # noqa: E402

APP = os.path.join(KIT, "packages", "components", "test", "app", "dist", "exportedMenus.mjs")
READER = next((p for p in (os.path.join(KIT, "target", "addon", "rouge-menus"), os.path.join(KIT, "..", "desktop", "system", "target", "release", "rouge-menus")) if os.access(p, os.X_OK)), None)
WRITER, ONCE = "org.example.Writer", "org.example.Once"
APPS = ["org.example.Files", "org.example.Settings", "org.example.TaskManager", ONCE, WRITER]
END = 107
# How long something that must not come is waited for.
QUIET_S = 0.5


class Writer:
    """The app, with these windows at its start."""

    def __init__(self, d, address, *windows, n=0, app=WRITER):
        self.sock = d.at(f"writer-{n}.sock")
        self.a = App(bundle=APP, size=None, painter="cpu", n=n, cwd=os.path.dirname(APP), args=("--title-bar", "hidden"),
                     env={"MENUS_SOCK": self.sock, "MENUS_START": json.dumps(windows), "KIT_APP_ID": app, "XDG_CURRENT_DESKTOP": "Rouge",
                          "DBUS_SESSION_BUS_ADDRESS": address, **d.ours})
        self.a.wait_first_frame(30)
        self.a.wait_sockets()

    def set(self, *windows):
        return line_call(self.sock, windows, 10)["ran"]

    def ran(self):
        return line_call(self.sock, None, 10)["ran"]


class Commands(Desktop):
    """The desktop with the reader of the menus, on a bus of its own."""

    compositor = {"XDG_CURRENT_DESKTOP": "Rouge"}

    def __init__(self):
        self.stand = tempfile.mkdtemp(prefix="t741-", dir="/tmp")
        # (The program looks for the reader beside the helper.)
        for program in (HELPER, READER):
            os.symlink(os.path.realpath(program), os.path.join(self.stand, os.path.basename(program)))
        self.address = f"unix:path={self.stand}/bus"
        self.bus = int(subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={self.address}"],
                                      capture_output=True, text=True, check=True).stdout.split()[0])
        super().__init__(BUNDLE, {"DBUS_SESSION_BUS_ADDRESS": self.address, "KIT_SYSTEM_HELPER": os.path.join(self.stand, "kit-system")},
                         prepare=lambda d: (d.install(WRITER, "Writer"), d.install(ONCE, "Once", d.marks(ONCE)[0])), compositor_env=self.compositor)

    def stop(self, name):
        super().stop(name)
        os.kill(self.bus, signal.SIGTERM)

    def rows(self):
        """What is listed, in order: the apps by their ids, and each command by its name, with its place, its keys and
        its state."""
        out = []

        def walk(node):
            id = node.get("id") or ""
            if id.startswith(("launcher-command-", "launcher-org.")):
                name = node.get("label") if id.startswith("launcher-command-") else id[len("launcher-"):]
                out.append((name, id, node.get("description"), node.get("states") or []))
            for child in node.get("children") or []:
                walk(child)
        walk(self.tree())
        return out

    def names(self):
        return [name for name, *_ in self.rows()]

    def lists(self, *names, timeout=5):
        """Whether exactly these come to be listed."""
        return bool(wait_for(lambda: self.names() == list(names), timeout, 0.02))

    def opens(self, text):
        """The panel, with this typed once it is there. The app has been asked by then, as a person's first letter is later."""
        self.is_ready()
        self.chord()
        wait_for(lambda: self.now()["open"], 5, 0.01)
        time.sleep(0.2)
        self.type(text)

    def clears(self):
        """Escape has taken the text away: a letter in that very moment comes to the old ones (launcherPanel.tsx)."""
        self.key(ESC)
        return bool(wait_for(lambda: self.field() == "", 5, 0.01))

    def closes(self):
        """It is away, and starts afresh."""
        if self.now()["open"]:
            self.chord()
        return self.is_closed() and bool(wait_for(lambda: self.field() == "", 5, 0.01))

    def front(self, title):
        """Puts the window with this title in front, as a person's press does."""
        window = next(w for w in ask(self.ctl, {"cmd": "windows"})["windows"] if w["title"] == title)
        ask(self.ctl, {"cmd": "test_focus", "id": window["id"]})
        return bool(wait_for(lambda: self.in_front() == title, 5, 0.02))

    def in_front(self):
        return next((w["title"] for w in ask(self.ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)

    def opened(self, count):
        """So many windows are on the screen: one takes the keyboard as it comes, also from a window put in front before."""
        return bool(wait_for(lambda: sum(w.get("mapped", False) for w in ask(self.ctl, {"cmd": "windows"})["windows"]) == count, 10, 0.05))

    def readers(self):
        """The processes that read the menus."""
        found = []
        for pid in filter(str.isdigit, os.listdir("/proc")):
            with contextlib.suppress(OSError):
                if os.readlink(f"/proc/{pid}/exe") == os.path.realpath(READER):
                    found.append(int(pid))
        return found


def settled(d):
    """The reader has the menus of the window in front: a moment, as nobody says when."""
    time.sleep(QUIET_S)


def from_the_menus(d):
    check("commands.piece-file", "app_menus = yes" in d.piece, {"piece": d.piece[1:]})
    w = Writer(d, d.address, {"key": "a", "isBold": True, "canErase": False}, {"key": "b"})
    try:
        d.opened(2)
        d.front("Window a")
        settled(d)
        d.opens("bo")
        found = d.lists("Bold")
        rows = d.rows()
        d.clears()
        d.type("erase")
        without = wait_for(lambda: d.node("launcher-none"), 3, 0.02)
        check("commands.found", found and rows[0][2] == "On, In Writer, Text, ⌘B" and "selected" in rows[0][3] and bool(without),
              {"rows": rows, "cannot run": d.names() if not without else "not there"})
        d.clears()
        d.type("on")
        both = d.lists(ONCE, "One")
        check("commands.apps-first", both and [r[0] for r in d.rows() if "selected" in r[3]] == [ONCE], {"rows": d.rows()})
        d.clears()
        d.type("bold")
        d.lists("Bold")
        d.key(ENTER)
        closed = d.is_closed()
        ran = wait_for(w.ran, 5, 0.02)
        time.sleep(QUIET_S)
        check("commands.runs", closed and w.ran() == ["a bold"] and d.in_front() == "Window a", {"closed": closed, "ran": w.ran(), "first": ran, "in front": d.in_front()})

        d.opens("one")
        d.lists("One")
        node, panel = d.node(d.rows()[0][1]), d.node("launcher")
        (x, y, width, height), size = node["bounds"], panel["bounds"]
        at = {"x": (SCREEN[0] - size[2]) / 2 + x + width / 2, "y": (SCREEN[1] - size[3]) / 2 + y + height / 2}
        ask(d.ctl, {"cmd": "test_motion", **at})
        for state in ("press", "release"):
            ask(d.ctl, {"cmd": "test_button", **at, "state": state})
            time.sleep(0.1)
        closed = d.is_closed()
        wait_for(lambda: len(w.ran()) == 2, 5, 0.02)
        time.sleep(QUIET_S)
        check("commands.a-press", closed and w.ran() == ["a bold", "a one"], {"closed": closed, "ran": w.ran()})

        d.front("Window b")
        settled(d)
        d.opens("erase")
        found = d.lists("Erase_All")
        d.key(ENTER)
        d.is_closed()
        wait_for(lambda: len(w.ran()) == 3, 5, 0.02)
        time.sleep(QUIET_S)
        check("commands.of-the-window-in-front", found and w.ran()[2:] == ["b erase"] and d.in_front() == "Window b", {"ran": w.ran(), "in front": d.in_front()})

        # What changes while the panel is there.
        d.opens("bold")
        d.lists("Bold")
        before = d.rows()
        w.set({"key": "a"}, {"key": "b", "canErase": False, "isBold": True})
        time.sleep(QUIET_S)
        held = d.rows()
        d.clears()
        d.type("erase")
        still = d.lists("Erase_All")
        d.closes()
        d.opens("erase")
        gone = wait_for(lambda: d.node("launcher-none"), 3, 0.02)
        d.closes()
        check("commands.held", before == held and still, {"before": before, "after": held, "erase": still})
        check("commands.as-it-opens", bool(gone), {"listed": d.names()})

        # The window in front goes, with one of its commands selected.
        since = len(w.ran())
        d.opens("on")
        d.lists(ONCE, "One")
        d.key(DOWN)
        chosen = wait_for(lambda: any("selected" in row[3] for row in d.rows()[1:]), 3, 0.02)
        w.set({"key": "a"})
        left = d.lists(ONCE)
        rows = d.rows()
        d.key(ENTER)
        time.sleep(1.5)
        stays, started = d.now()["open"], os.path.exists(d.at(f"{ONCE}.told"))
        check("commands.changed-in-front", bool(chosen) and left and "selected" not in rows[0][3] and stays and not started and w.ran()[since:] == [],
              {"chosen": bool(chosen), "after": rows, "open": stays, "app started": started, "ran": w.ran()[since:]})
        d.closes()

        # The field with the focus.
        w.set({"key": "f", "hasField": True})
        wait_for(lambda: d.in_front() == "Window f", 5, 0.02) or d.front("Window f")
        settled(d)
        since = len(w.ran())
        listed = []
        for text, title in (("select", "Select All"), ("copy", "Copy")):
            d.opens(text)
            listed.append(d.lists(title))
            d.key(ENTER)
            d.is_closed()
            time.sleep(QUIET_S)
        d.key(END)
        d.opens("paste")
        listed.append(d.lists("Paste"))
        d.key(ENTER)
        d.is_closed()
        wait_for(lambda: len(w.ran()) > since, 5, 0.02)
        check("commands.the-field", all(listed) and w.ran()[since:] == ["f says wordword"], {"listed": listed, "names": d.names(), "ran": w.ran()[since:]})

        # (The app says that it was started, and opens no window.)
        since = len(w.ran())
        d.opens("on")
        both = d.lists(ONCE, "One")
        d.key(ENTER)
        closed = d.is_closed()
        started = wait_for(lambda: os.path.exists(d.at(f"{ONCE}.told")), 10, 0.05)
        time.sleep(QUIET_S)
        check("commands.return-opens-the-app", both and closed and bool(started) and w.ran()[since:] == [], {"listed": both, "started": bool(started), "ran": w.ran()[since:]})

        w.set({"key": "none", "hasMenus": False})
        wait_for(lambda: d.in_front() == "Window none", 5, 0.02) or d.front("Window none")
        settled(d)
        d.opens("bold")
        none = wait_for(lambda: d.node("launcher-none"), 3, 0.02)
        check("commands.none", bool(none) and d.names() == [], {"listed": d.names()})
        d.closes()
    finally:
        w.a.stop()


def another_app(d):
    """Two processes with the same menus, so that an item has the same number in both."""
    other = Writer(d, d.address, {"key": "z"}, n=2)
    w = None
    try:
        wait_for(lambda: d.in_front() == "Window z", 10, 0.05)
        w = Writer(d, d.address, {"key": "a"}, n=3)
        # (It opens behind: nobody asked for it.)
        d.opened(2)
        is_first = d.front("Window a")
        settled(d)
        # Another comes forward over it while the panel is there: the item is for the window that was named, or for none.
        d.opens("bold")
        d.lists("Bold")
        z = next(o["id"] for o in ask(d.ctl, {"cmd": "windows"})["windows"] if o["title"] == "Window z")
        ask(d.ctl, {"cmd": "test_focus", "id": z})
        time.sleep(QUIET_S)
        d.key(ENTER)
        d.is_closed()
        time.sleep(1.5)
        check("commands.another-comes-forward", is_first and other.ran() == [] and w.ran() in ([], ["a bold"]), {"ran": [w.ran(), other.ran()], "in front": d.in_front()})
        d.front("Window a")
        settled(d)
        d.opens("bold")
        first = d.lists("Bold") and d.rows()[0][1]
        w.a.stop()
        # (No window has the keyboard while the panel is there.)
        gone = wait_for(lambda: len(ask(d.ctl, {"cmd": "windows"})["windows"]) == 1, 5, 0.02) and d.lists()
        time.sleep(QUIET_S)
        d.key(ENTER)
        d.closes()
        moved = is_first and gone and wait_for(lambda: d.in_front() == "Window z", 5, 0.02)
        time.sleep(1.5)
        none = other.ran() == []
        # Its own, by the same number.
        settled(d)
        d.opens("bold")
        second = d.lists("Bold") and d.rows()[0][1]
        d.key(ENTER)
        ran = wait_for(other.ran, 5, 0.02)
        check("commands.another-app-in-front", bool(first) and bool(moved) and none and first == second and ran == ["z bold"],
              {"numbers": [first, second], "in front": d.in_front(), "nothing ran": none, "then": ran})
        d.closes()
    finally:
        other.a.stop()


def time_to(d, letters, *names):
    """From the first letter to these being listed, in ms: 5,000 if they never are."""
    start = time.monotonic()
    d.type(letters)
    is_there = d.lists(*names)
    return round((time.monotonic() - start) * 1000) if is_there else 5000


def that_do_not_answer(d):
    w = Writer(d, d.address, {"key": "a"}, n=1)
    try:
        wait_for(lambda: d.in_front() == "Window a", 10, 0.05)
        settled(d)
        took = {"answers": [], "is silent": []}
        for state, end in (("answers", None), ("is silent", signal.SIGSTOP)):
            for _ in range(5):
                if end:
                    os.kill(w.a.p.pid, signal.SIGSTOP)
                try:
                    d.is_ready()
                    d.chord()
                    wait_for(lambda: d.now()["open"], 5, 0.01)
                    took[state].append(time_to(d, "tas", "org.example.TaskManager"))
                    d.closes()
                finally:
                    os.kill(w.a.p.pid, signal.SIGCONT)
        medians = {state: statistics.median(all_) for state, all_ in took.items()}
        check("commands.silent", medians["is silent"] < medians["answers"] + 50 and max(took["is silent"]) < 500, {"ms": took, "field": d.field(), "listed": d.names()})

        settled(d)
        d.is_ready()
        os.kill(w.a.p.pid, signal.SIGSTOP)
        d.chord()
        wait_for(lambda: d.now()["open"], 5, 0.01)
        d.type("bo")
        nothing = wait_for(lambda: d.node("launcher-none"), 3, 0.02)
        os.kill(w.a.p.pid, signal.SIGCONT)
        time.sleep(QUIET_S)
        still = d.node("launcher-none")
        d.type("l")
        check("commands.late", bool(nothing and still) and d.lists("Bold"), {"at first": bool(nothing), "once it answered": bool(still), "with the next letter": d.names()})
        d.closes()

        w.set({"key": "m", "count": 1990})
        wait_for(lambda: d.in_front() == "Window m", 10, 0.02) or d.front("Window m")
        settled(d)
        # (Every one of them is found by its first letter, and four are shown.)
        d.is_ready()
        d.chord()
        wait_for(lambda: d.now()["open"], 5, 0.01)
        time.sleep(0.5)
        many = []
        for _ in range(5):
            many.append(time_to(d, "eras", *["Erase_All"] * 4))
            d.clears()
            d.lists(*APPS)
        check("commands.many", statistics.median(many) < medians["answers"] + 100, {"ms": many, "with few": took["answers"], "listed": d.names()})
        d.closes()

        [reader] = d.readers()
        with open(f"/proc/{reader}/status") as f:
            memory = {k: v.strip() for k, v in (line.split(":", 1) for line in f) if k in ("VmHWM", "VmRSS", "RssAnon", "Threads")}
        print(f"MEASURE commands: the reader, after 2,000 items were read whole: {memory}", flush=True)
        os.kill(reader, signal.SIGKILL)
        d.opens("tas")
        without = d.lists("org.example.TaskManager")
        d.closes()
        again = wait_for(lambda: d.readers() not in ([], [reader]), 10, 0.05)
        settled(d)
        d.opens("bo")
        back = d.lists("Bold")
        d.key(ENTER)
        d.is_closed()
        ran = wait_for(w.ran, 5, 0.02)
        check("commands.reader-gone", without and bool(again) and back and ran == ["m bold"], {"apps": without, "started again": bool(again), "found": back, "ran": ran})
        d.closes()
    finally:
        w.a.stop()


def missing_for_commands(name):
    """What is not there to run these checks with: said, and whether that is the end of them."""
    missing = [what for what, there in (("bundle", os.path.exists(BUNDLE) and os.path.exists(APP)), ("system helper", HELPER), ("rouge-menus", READER)) if not there]
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check(f"{name}.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one")
        else:
            print(f"UNJUDGED {name}: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return True
    if missing:
        check(f"{name}.stand", False, "missing: " + ", ".join(missing) + " (behaviour.sh builds them)")
    return bool(missing)


def main():
    if missing_for_commands("commands"):
        return len(failures)
    d = Commands()
    try:
        d.is_ready()
        d.shows(APPS)
        from_the_menus(d)
        another_app(d)
        that_do_not_answer(d)
        private = [word for word in ("Bold", "Erase", "Window a", "wordword") if word in d.text()]
        check("commands.nothing-private-in-the-log", not private, {"found": private, "log": [line for line in d.text().splitlines() if "menus" in line][-12:]})
    finally:
        d.stop("commands")
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
