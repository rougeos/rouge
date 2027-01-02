#!/usr/bin/env python3
"""The dock (T780) as it ships, in the desktop's one program under our compositor:

- the piece's file names it among the surfaces that keep room, which it asks for with the menu bar's and
  not after the first frame (T2434), and the windows' area ends 81 points over the screen's bottom, 69
  at 40 points (the small size of an earlier dock), a point over the dock's drawn edge (T2892), also with a maximized window at the scales 1,
  1.75 and 2; its tiles, gaps and place are the settled ones, on whole points;
- another program sets the size, as a slider does (T3183): the dock follows each step, the windows' area
  once, after the last; 32 and 72 are the ends, and what is set is kept over a restart, from the first
  picture on; the settings are told with it;
- with more items than fit (T3183), all are on the screen, drawn smaller; the room kept is that of the
  size they are drawn at, changed once as an item comes or a window is minimized; the dock says that it
  is full; the names at both ends and a folder's card are on the screen, the card 8 from its sides;
- one that hides takes a size set meanwhile, keeps no room all through, and comes at it;
- the kept apps that are installed, in their order, then the others that run, each for as long;
- a press starts an app, which gets a token; its dot is there from then on, and after 0.3 s it is said to
  be opening; a press on one that opens, or on the app in front, starts nothing; a press on one behind
  brings the window of it that was used last, and starts no second copy, whether the app is reached on the
  bus, as ours are, or by its command line alone (T2390);
- the menu of one that runs has its windows by their titles, the one in front checked, and brings the one
  that is chosen; no title is in the program's log (T2390);
- a minimized window is after the apps, by its title, and a press there or on its app brings it back (T2390);
  its small picture is in its place, under its app's icon and darker while it is pressed (T2393);
- one whose window waits is said to take long, one that does not answer to be so, once it was pressed on;
  their menus offer Force Quit in place of Open, and Force Quit ends the start that runs;
- Quit is the last line of the menu of one that runs (T2501): it asks each of its windows to close, once, and
  ends nothing. A dialog that holds a window comes forward and the window is asked after it, a minimized
  window comes back, and of two apps quit one after the other the first is still asked. One
  with no window is ended, but for a part of the system, which has no Quit then. A window with no title bar
  is moved and closed so by the pointer alone (T1680);
- Move Window in the menu moves the window of one that does not answer, by the keys, and Escape puts it back;
  meanwhile a status for a screen reader says so, and which keys end it (T2456);
- while Option is held, Quit is Force Quit (T2541): as it goes down and up with the menu open, and as the menu
  opens with it down; a screen reader is told of it on the row with the keys. Force Quit ends every unit of the
  app and asks no window, also of one that has its question of unsaved work open, or no window;
- one that quit by a fault, kept or not, or could not open, is marked and says so, until it is started again
  or Dismiss is picked in its menu; so is one whose start is refused, which never gets a unit;
- one that the question of its first start kept closed says why, and nothing where the person closed that;
- the name is over an icon at once, and away while the menu is there, which opens over the icon, also while
  an app opens;
- the name, press and secondary press start at the dock's top edge and take in the padding under the
  tile too, without taking the gap between two items (T2790);
- the strip between the dock and the screen's edge is the item's above it, for its name, a press and a
  secondary press, and between two items and beside the row's ends it is the window's under it, for a dock
  that is always there and for one that hides (T2469); as that one comes to a pointer that rests at the
  edge, the item over it shows its name once and keeps it;
- Keep in Dock is there after a restart, from the first picture of the dock on;
- the button opens the launcher, and a press on it while the launcher is there closes it;
- one that hides, chosen in the menu of that button, keeps no room, from the first start after it too: a
  zoomed window has the whole height; it is away until the pointer is at the screen's edge over it, stays for
  its menu, comes at once after the screen's scale changed too, and is shown for a few seconds as an app could
  not open, once; and while it is away a screen reader reaches an item and presses it, over the accessibility
  bus;
- with the compositor's feed cut, the kept apps stay and no dot does; at rest nothing is drawn.

Which app a window is of is said to the compositor by the check (`test_units`), as there is no service
manager here; for Force Quit a stand-in for one is on a bus of its own (desktop/system/fake-units). An app may
take 1.2 s to open before it takes long, and has 500 ms to answer.

The desktop is the one of kit/tests/lib/desktop.py, so the compositor's binary as
there: without one all of it is UNJUDGED, except where the workflow requires one. Linux:

    python3 ../desktop/apps/shell-dock/test/dock.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import glob, json, math, os, re, shutil, signal, sqlite3, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from kitapp import NODE, App, find  # noqa: E402
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import near, pixel  # noqa: E402
from desktop import BUNDLE, SCREEN, Desktop, Window  # noqa: E402
from sway import BUNDLE as WINDOW  # noqa: E402

FILES, MAIL, NOTES, SETTINGS = (f"com.rougeos.{name}" for name in ("Files", "Mail", "Notes", "Settings"))
OTHER = "org.example.Settings"
KEPT = [FILES, MAIL, NOTES, SETTINGS]
RIGHT = 0x111
# In the title of a window here: no log may have it.
PRIVATE = "Quarterly"
ASK = os.path.join(KIT, "..", "desktop", "apps", "shell-dock", "test", "askDock.mjs")
# What the dock keeps at 48, and how tall its surface is at every size: that of 72, with the room for a name.
KEEPS, TALL = 81, 152
# AT-SPI's states, and a role, by number.
SHOWING, VISIBLE = 25, 30
TOOL_BAR = "63"
STARTED = "5" * 32

# Between the compositor and the program: carries the feed both ways until the file is there, then drops it.
RELAY = """import os, select, socket, sys
cut, command, fd = sys.argv[1], sys.argv[2:], int(os.environ["ROUGE_SHELL_FEED"])
theirs, (ours, program) = socket.socket(fileno=os.dup(fd)), socket.socketpair()
if os.fork():
    os.dup2(program.fileno(), fd)
    os.set_inheritable(fd, True)
    os.execvp(command[0], command)
ends = {theirs: ours, ours: theirs}
kept = {s.fileno() for s in ends}
for other in range(3, 256):
    if other not in kept:
        try:
            os.close(other)
        except OSError:
            pass
while not os.path.exists(cut):
    for ready in select.select(list(ends), [], [], 0.05)[0]:
        said = ready.recv(65536)
        if not said:
            os._exit(0)
        ends[ready].sendall(said)
os._exit(0)
"""


def within(node):
    """The node and all under it."""
    return [node, *(inner for child in node.get("children") or [] for inner in within(child))]


class Dock(Desktop):
    """The desktop with our apps installed, and the dock's file as `rows` have it, or as `file` is. With
    `downloads`, the person has that folder, and the function is given this to fill it before the start."""

    def __init__(self, rows=None, file=None, downloads=None, bundle=BUNDLE, extra=(), **more):
        def prepare(desktop):
            for id in KEPT:
                command, _ = desktop.marks(id)
                desktop.install(id, id.split(".")[-1], command, image=True)
            with open(desktop.at("image", "share", "applications", SETTINGS + ".desktop"), "a") as f:
                f.write("DBusActivatable=true\n")
            for id in extra:
                desktop.install(id, id.split(".")[-1], image=True)
            # As the image has it: an app of its own that the bus reaches has a unit. None runs in one here.
            os.makedirs(desktop.at("units"))
            open(desktop.at("units", f"app-{SETTINGS}.service"), "w").close()
            more["env"].update(KIT_TEST_IMAGE_UNITS=desktop.at("units"), KIT_TEST_OWNER_UNCHECKED="1")
            os.makedirs(os.path.dirname(desktop.file()))
            if downloads is not None:
                os.makedirs(desktop.downloads())
                more["env"].update(XDG_CONFIG_HOME=desktop.at("home", "config"))
                with open(desktop.at("home", "config", "user-dirs.dirs"), "w") as f:
                    f.write('XDG_DOWNLOAD_DIR="$HOME/files/Downloads"\n')
                downloads(desktop)
            if file is not None:
                with open(desktop.file(), "wb") as f:
                    f.write(file)
            elif rows is not None:
                with sqlite3.connect(desktop.file()) as db:
                    db.executescript("CREATE TABLE dockApps (id TEXT PRIMARY KEY, position INTEGER NOT NULL);"
                                     "CREATE TABLE dockSettings (id TEXT PRIMARY KEY, value TEXT NOT NULL); PRAGMA user_version = 1;")
                    db.executemany("INSERT INTO dockSettings VALUES (?, ?)", rows)
                    if extra:
                        db.executemany("INSERT INTO dockApps VALUES (?, ?)", [(id, at) for at, id in enumerate([*KEPT, *extra])])
                        db.execute("INSERT INTO dockSettings VALUES ('isArranged', 'yes')")
            with open(desktop.at("relay.py"), "w") as f:
                f.write(RELAY)
            more["through"][:] = [sys.executable, desktop.at("relay.py"), desktop.at("cut")]

        more["through"], more["env"] = [], dict(more.get("env") or {})
        more["compositor_env"] = {"ROUGE_COMPOSITOR_TEST_PING_MS": "500", "ROUGE_COMPOSITOR_TEST_LATE_MS": "1200", **more.get("compositor_env", {})}
        super().__init__(bundle, prepare=prepare, **more)
        self.windows = []
        # How tall its surface is; and where its sign is, where that cannot be asked.
        self.height, self.sign = TALL, None

    def focused(self):
        """The dock's items that have the focus, by their ids in it."""
        def walk(node):
            found = [node["id"].removeprefix("dock-")] if "focused" in (node.get("states") or []) and str(node.get("id", "")).startswith("dock-") else []
            return found + [id for child in node.get("children") or [] for id in walk(child)]
        return walk(self.tree())

    def is_on(self, id, timeout=5):
        wait_for(lambda: self.focused() == [id], timeout, 0.02)
        return self.focused() == [id]

    def in_dock(self):
        return self.front() is None and self.node("dock-launcher") is not None

    def key_to_dock(self):
        self.hold(29, 61)  # Control and F3

    def brought(self):
        """The key, and the dock's first item has the keyboard: what is typed before then is nobody's."""
        self.key_to_dock()
        return self.is_on("launcher")

    def goes(self, code, id):
        self.key(code)
        return self.is_on(id)

    def file(self):
        return self.at("home", "config", "desktop", "desktop.db")

    def downloads(self):
        return self.at("home", "files", "Downloads")

    def kept_file(self):
        """What the desktop's file holds now, from a copy: the program has the file for itself."""
        time.sleep(0.5)
        os.mkdir(self.at("copy"))
        for path in glob.glob(self.file() + "*"):
            shutil.copy(path, self.at("copy"))
        db = sqlite3.connect(self.at("copy", "desktop.db"))
        print("MEASURE dock: the file has", db.execute("SELECT count(*) FROM dockApps").fetchone()[0], "kept apps", flush=True)
        file = db.serialize()
        db.close()
        return file

    def usable(self):
        """How far the windows' area ends over the screen's bottom."""
        x, y, w, h = ask(self.ctl, {"cmd": "scale"})["outputs"][0]["usable"]
        return SCREEN[1] - (y + h)

    def asked_together(self):
        """The surfaces that the program asks for before it makes the device for any: later than that the
        next one waits for the first frame, 2 s here."""
        asked = []
        for line in self.text().splitlines():
            if ": available" in line and "kit: shell trace" in line:
                return asked
            m = re.search(r"kit: shell trace \d+ ([\w-]+): show requested", line)
            if m:
                asked.append(m[1])
        return None

    def is_there(self):
        return bool(wait_for(lambda: self.node("dock") is not None and self.usable() > 0, 30))

    def bar(self):
        """The dock itself, in its surface, which has the same name."""
        return next((node for node in (self.node("dock") or {}).get("children") or [] for node in within(node) if node.get("role") == "toolbar"), None)

    def row(self):
        """The apps' ids, from the start of the row."""
        found = []

        def walk(node):
            id = node.get("id") or ""
            if id.startswith("dock-") and id.removeprefix("dock-").count(".") >= 2 and not id.endswith(("-place", "-name", "-tip", "-menu", "-fault")) and "-menu-" not in id:
                found.append((node["bounds"][0], id.removeprefix("dock-")))
            for child in node.get("children") or []:
                walk(child)
        walk(self.bar() or {})
        return [id for _, id in sorted(found)]

    def said(self, id):
        """How the app is, as it is said after its name. An answer that did not come is asked for again."""
        return (find(wait_for(self.tree, 5, 0.02) or {}, f"dock-{id}") or {}).get("description")

    def comes(self, id, said, timeout=5):
        wait_for(lambda: self.said(id) == said, timeout, 0.02)
        return self.said(id) == said

    def place(self, id):
        """The middle of an item's tile, or of a menu's row, on the screen."""
        # An answer that did not come is asked for again; an answer without the item is a fault.
        node = find(wait_for(self.tree, 5, 0.02) or {}, f"dock-{id}")
        assert node, f"{id} is not in the dock: {self.row()}"
        x, y, w, h = node["bounds"]
        surface = self.height
        # A dock button includes the 8 points under the bar. Menu rows are wider than tall.
        return x + w / 2, SCREEN[1] - surface + y + (h - 8 if h > w else h) / 2

    def still(self, id):
        """An item, once the bar has made room for it and nothing in it moves."""
        def look():
            was = self.node(f"dock-{id}")
            time.sleep(0.1)
            now = self.node(f"dock-{id}")
            return now if was and now and was["bounds"] == now["bounds"] else None
        return wait_for(look, 5, 0.02)

    def is_seen(self):
        """Whether it is on the screen, in its place: by the sign on the launcher's tile. What is behind it
        here is of one color."""
        x, y = (round(v) for v in self.sign or self.place("launcher"))
        rows = self.picture()
        # (Above its middle, which is between the four squares of the sign.)
        return any(not near(pixel(rows, x + off, y - 6), pixel(rows, x - 20, y - 6)) for off in range(-18, 20))

    def has_come(self):
        """That it comes, and has come to rest: a press while it is on its way goes past it."""
        def rests():
            was = self.picture()
            time.sleep(0.05)
            return self.is_seen() and self.picture() == was
        return bool(wait_for(rests, 3, 0.01))

    def on_mark(self, id):
        """A point of the red mark at a tile's corner, which is drawn and not in the tree, beside its sign."""
        x, y = self.place(id)
        return round(x + 16), round(y - 20)

    def is_marked(self, id):
        r, g, b = pixel(self.picture(), *self.on_mark(id))[:3]
        return r > 150 and g < 90 and b < 90

    def press(self, id, button=None, at=None):
        x, y = at or self.place(id)
        for state in ("press", "release"):
            ask(self.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state, **({"button": button} if button else {})})

    def over(self, x, y):
        ask(self.ctl, {"cmd": "test_motion", "x": x, "y": y})

    def token(self, id, timeout=5):
        """What the app's command was given, once it ran; then it is forgotten."""
        told = self.at(f"{id}.told")
        if not wait_for(lambda: os.path.exists(told), timeout, 0.02):
            return None
        with open(told) as f:
            said = f.read().strip().removeprefix("token=")
        os.remove(told)
        return said

    def names(self, id):
        """What connects from now on is that app's."""
        ask(self.ctl, {"cmd": "test_units", "entries": self.at("image", "share", "applications"),
                       "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{id}@1.service"})

    def open(self, id, more=""):
        """A window of that app."""
        self.names(id)
        window = Window(self, f"{id}{more}")
        self.windows.append(window)
        return window

    def front(self):
        return next((w["app_id"] for w in ask(self.ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)

    def menu(self, id):
        """Opens an app's menu: it, and its items from the top."""
        self.press(id, RIGHT)
        wait_for(lambda: self.node(f"dock-{id}-place-menu"), 5, 0.02)
        return self.menu_now(id)

    def menu_now(self, id):
        """An app's open menu as it is: it, and its items from the top."""
        menu = f"dock-{id}-place-menu"
        top = self.node(menu) or {}
        rows = [row for row in (find(top, f"{menu}-{value}") for value in ("open", "dismiss", "move", "quit", "quitByForce", "keep")) if row]
        return top, sorted(rows, key=lambda row: row["bounds"][1])

    def pick(self, rows, label):
        row = next((r for r in rows if r.get("label") == label), None)
        if row is not None:
            self.app.act(row["id"], surface="dock")
        return row is not None

    def away(self, id):
        """Closes its menu."""
        self.key(1)
        return bool(wait_for(lambda: self.node(f"dock-{id}-place-menu") is None, 5, 0.02))

    def stop(self, name):
        for window in self.windows:
            window.p.send_signal(signal.SIGCONT)
            window.close()
        super().stop(f"dock-{name}")


def as_it_ships():
    d = Dock(env={"KIT_SHELL_TRACE": "1"})
    try:
        zones = next((l.split("=", 1)[1].split() for l in d.piece if l.startswith("zones")), None)
        check("dock.piece", zones == ["com.rougeos.Shell.menu-bar", "com.rougeos.Shell.dock"], {"zones": zones})
        is_there = d.is_there()
        check("dock.keeps-its-room", is_there and d.usable() == KEEPS, {"there": is_there, "kept": d.usable()})
        together = d.asked_together()
        check("dock.keeps-its-room-with-the-bar", {"menu-bar", "dock"} <= set(together or []), {"asked_for_together": together})
        if not is_there:
            print(d.text()[-3000:], flush=True)
            return None
        wait_for(lambda: d.row() == KEPT, 10)
        check("dock.the-kept-apps-in-order", d.row() == KEPT, {"row": d.row()})
        bar = d.bar()["bounds"]
        tiles = [d.node(f"dock-{id}")["bounds"] for id in ("launcher", *KEPT)]
        lefts = [round(t[0] - bar[0], 1) for t in tiles]
        under = TALL - (bar[1] + bar[3])
        check("dock.settled-sizes", lefts == [12, 85, 145, 205, 265] and all(t[1:4] == [bar[1], 48, bar[3] + 8] for t in tiles) and bar[3] == 72 and round(under, 1) == 8
              and abs(bar[0] + bar[2] / 2 - SCREEN[0] / 2) <= 0.5 and bar[0] == int(bar[0]), {"bar": bar, "tiles_from_its_edge": lefts, "buttons": tiles, "under_it": under})
        rows = d.picture()
        x, y = round(bar[0] + bar[2] / 2), SCREEN[1] - 8 - 4
        check("dock.is-on-the-screen", not near(pixel(rows, x, y), pixel(rows, 20, y)), {"in_it": pixel(rows, x, y), "beside_it": pixel(rows, 20, y)})
        check("dock.none-runs", all(d.said(id) is None for id in KEPT), {id: d.said(id) for id in KEPT})

        # At rest. The menu bar draws once as each minute begins.
        time.sleep(1.5)
        frames = lambda: [ask(d.ctl, {"cmd": "frames"})["frames"]["drawn"], d.app.frames()]  # noqa: E731
        since, before = time.time(), frames()
        time.sleep(2)
        after, until = frames(), time.time()
        ticks = int(until // 60) - int((since - 1) // 60)
        check("dock.draws-nothing-at-rest", all(0 <= a - b <= ticks for a, b in zip(after, before)), {"screen_and_app_frames": [before, after], "minutes_begun": ticks})

        # A name, at once.
        x, y = d.place(MAIL)
        d.over(x, y)
        shown = wait_for(lambda: d.node(f"dock-{MAIL}-name-tip"), 0.4, 0.01)
        d.over(x, 300)
        gone = wait_for(lambda: d.node(f"dock-{MAIL}-name-tip") is None, 3, 0.01)
        check("dock.a-name-at-once", bool(shown and gone), {"shown": bool(shown), "gone": bool(gone)})

        # A press on one that does not run.
        d.press(NOTES)
        dot = wait_for(lambda: d.said(NOTES), 1, 0.005)
        token = d.token(NOTES)
        opening = d.comes(NOTES, "Notes is opening", 1)
        check("dock.a-press-starts-an-app", bool(token), {"token_given": bool(token)})
        check("dock.running-at-the-press-then-opening", dot == "Running" and opening, {"first": dot, "then": d.said(NOTES)})
        d.press(NOTES)
        again = d.token(NOTES, 0.5)
        check("dock.a-press-on-one-that-opens-does-nothing", again is None, {"started_again": again is not None})
        notes = d.open(NOTES)
        runs = d.comes(NOTES, "Running")
        in_front = wait_for(lambda: d.front() == NOTES, 5)
        check("dock.runs-once-its-window-is-there", runs and bool(in_front), {"said": d.said(NOTES), "front": d.front()})
        d.press(NOTES)
        again = d.token(NOTES, 0.7)
        check("dock.a-press-on-the-app-in-front-does-nothing", again is None, {"started_again": again is not None})

        # Another app that runs, after the kept ones, for as long as it does.
        other = d.open(OTHER)
        came = wait_for(lambda: d.row() == [*KEPT, OTHER], 5)
        check("dock.another-that-runs-comes-last", bool(came), {"row": d.row()})
        wait_for(lambda: d.front() == OTHER, 5)
        d.press(NOTES)
        came = wait_for(lambda: d.front() == NOTES, 5)
        again = d.token(NOTES, 0.7)
        check("dock.a-press-on-one-behind-brings-it-and-starts-no-second-copy", again is None and bool(came), {"started_again": again is not None, "front": d.front()})

        # Its windows, in its menu.
        notes.say(f"title {PRIVATE} plans")
        notes.say(f"extra 1 200 150 aa5533 app={NOTES}")
        ids = lambda: [w["id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == NOTES]  # noqa: E731
        first = next(w["id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == NOTES and w["title"].startswith(PRIVATE))
        second = next((id for id in ids() if id != first), None)
        ask(d.ctl, {"cmd": "test_focus", "id": second})
        rows = lambda: {r["label"]: r for r in within(d.node(f"dock-{NOTES}-place-menu") or {}) if "-menu-window:" in (r.get("id") or "")}  # noqa: E731
        d.press(NOTES, RIGHT)
        wait_for(lambda: len(rows()) == 2, 5, 0.02)
        shown = rows()
        checked = [label for label, r in shown.items() if "checked" in (r.get("states") or [])]
        check("dock.the-menu-has-its-windows", list(shown) == ["probe extra", f"{PRIVATE} plans"] and checked == ["probe extra"], {"rows": list(shown), "checked": checked, "states": [r.get("states") for r in shown.values()]})
        if f"{PRIVATE} plans" in shown:
            d.app.act(shown[f"{PRIVATE} plans"]["id"], surface="dock")
        focused = lambda: next((w["id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)  # noqa: E731
        came = wait_for(lambda: focused() == first, 5)
        check("dock.a-window-chosen-in-the-menu-comes", bool(came), {"front": focused(), "chosen": first, "was": second})
        notes.say("extra-gone")

        # Minimized: Command-M.
        def minimize():
            d.key(125, "press")
            d.key(50)
            d.key(125, "release")
            return d.still(f"window-{first}")

        item = minimize() or {}
        last = max(d.node(f"dock-{id}")["bounds"][0] for id in d.row())
        check("dock.a-minimized-window-is-after-the-apps", item.get("label") == f"{PRIVATE} plans" and item.get("description") == "Minimized window" and item["bounds"][0] > last,
              {"item": {k: item.get(k) for k in ("label", "description", "bounds")}, "the_last_app_starts_at": last})

        # Its small picture, which the compositor draws where the dock says: the window's color in the item's
        # middle and up to its app's icon at the corner, also while the bar grows, and darker while it is pressed.
        # (Its window is 300 by 200 and its frame's bar over it, so the picture is as wide as the tile.)
        x, y = (round(v) for v in d.place(f"window-{first}"))
        told = lambda: ((d.app.call("window") or {}).get("windowPictures") or {}).get("dock")  # noqa: E731
        at = lambda x, y: pixel(d.picture(), x, y)[:3]  # noqa: E731
        seen = wait_for(lambda: near(at(x, y), (0x33, 0x55, 0xAA)), 3)
        rows = d.picture()
        line = [pixel(rows, x + off, y)[:3] for off in range(-22, 14)]
        icon = [pixel(rows, x + off, y + 12)[:3] for off in range(10, 21)]
        beside = [pixel(rows, x + 5, y + 3)[:3], pixel(rows, x + 4, y + 8)[:3]]
        check("dock.a-minimized-window-has-its-picture", bool(seen) and all(near(c, (0x33, 0x55, 0xAA)) for c in line + beside) and not any(near(c, (0x33, 0x55, 0xAA), 20) for c in icon),
              {"middle": at(x, y), "along": sorted(set(line))[:4], "beside": beside, "icon": icon[::3], "bar": (d.app.call("window") or {}).get("material"), "told": told(), "row": d.row()})
        if files := os.environ.get("KIT_JOB_FILES"):
            with open(os.path.join(files, "dock.png"), "wb") as f:
                f.write(ask(d.ctl, {"cmd": "picture"})["png"])
        ask(d.ctl, {"cmd": "test_button", "x": x, "y": y, "state": "press"})
        # (Beside the pointer, which is drawn.)
        dark = wait_for(lambda: near(at(x - 12, y), (0x24, 0x3C, 0x77), 6), 2, 0.02)
        pressed = at(x - 12, y)
        # (Not on it any more, so that it brings nothing.)
        d.over(x, 200)
        ask(d.ctl, {"cmd": "test_button", "x": x, "y": 200, "state": "release"})
        light = wait_for(lambda: near(at(x - 12, y), (0x33, 0x55, 0xAA)), 2, 0.02)
        check("dock.a-press-darkens-the-picture-too", bool(dark and light), {"pressed": pressed, "after": at(x - 12, y)})
        # The item's area goes on under its tile, to the screen's edge (T2469).
        edge = SCREEN[1] - 1
        d.over(x, edge)
        ask(d.ctl, {"cmd": "test_button", "x": x, "y": edge, "state": "press"})
        dark = wait_for(lambda: near(at(x, y), (0x24, 0x3C, 0x77), 6), 2, 0.02)
        pressed = at(x, y)
        d.over(x, 200)
        ask(d.ctl, {"cmd": "test_button", "x": x, "y": 200, "state": "release"})
        light = wait_for(lambda: near(at(x, y), (0x33, 0x55, 0xAA)), 2, 0.02)
        check("dock.a-press-at-the-very-edge-darkens-the-picture-too", bool(dark and light), {"pressed": pressed, "after": at(x, y)})

        back = lambda: focused() == first and d.node(f"dock-window-{first}") is None  # noqa: E731
        if item:
            d.press(f"window-{first}")
        came = wait_for(back, 5)
        check("dock.a-press-on-it-brings-it-back", bool(item and came), {"front": focused(), "meant": first})
        gone = wait_for(lambda: not told(), 3)
        check("dock.and-its-picture-goes-with-its-place", bool(gone), {"told": told()})
        # While the window is on its way and far, the dock draws no icon for it (T1941): none of the white of
        # the icon's tile at the place's corner. It is there once the window has arrived.
        d.over(x, 200)
        white = lambda: sum(min(pixel(rows, x + dx, y + dy)[:3]) > 245 for rows in [d.picture()] for dx in range(8, 25) for dy in range(4, 23))  # noqa: E731
        ask(d.ctl, {"cmd": "hold_ways", "ms": 40})
        on_way = minimize()
        time.sleep(0.6)
        far = white()
        ask(d.ctl, {"cmd": "hold_ways"})
        there = wait_for(lambda: white() > 40, 3)
        check("dock.a-window-on-its-way-has-no-icon-yet", bool(on_way) and far == 0 and bool(there), {"white far": far, "white there": white()})
        d.press(f"window-{first}")
        wait_for(back, 5)
        again = minimize()
        d.press(NOTES)
        came = wait_for(back, 5)
        started = d.token(NOTES, 0.5)
        check("dock.a-press-on-its-app-does-too", bool(again and came) and started is None, {"front": focused(), "meant": first, "started_again": started is not None})
        ask(d.ctl, {"cmd": "test_focus", "id": next(w["id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == OTHER)})
        d.names(SETTINGS)
        reached = App(bundle=WINDOW, size="400x300", cwd=os.path.dirname(WINDOW), env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": SETTINGS, "KIT_NEW_INSTANCE": None, **d.ours})
        try:
            reached.wait_first_frame(60)
            runs = d.comes(SETTINGS, "Running")
            ask(d.ctl, {"cmd": "test_focus", "id": next(w["id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == OTHER)})
            behind = wait_for(lambda: d.front() == OTHER, 5)
            d.press(SETTINGS)
            came = wait_for(lambda: d.front() == SETTINGS, 5)
            check("dock.a-press-on-one-behind-brings-it", runs and bool(behind and came), {"runs": runs, "behind_first": bool(behind), "front": d.front()})
            # In front, and reached as the one behind was: asked again, it would lose the keyboard for a moment.
            time.sleep(0.5)
            d.press(SETTINGS)
            fronts, end = set(), time.monotonic() + 0.7
            while time.monotonic() < end:
                fronts.add(d.front())
            check("dock.a-press-on-the-app-in-front-does-not-ask-it", fronts == {SETTINGS}, {"front_meanwhile": sorted(map(str, fronts))})
        finally:
            reached.stop()
        d.comes(SETTINGS, None)
        other.close()
        went = wait_for(lambda: d.row() == KEPT, 5)
        check("dock.and-goes-as-it-ends", bool(went), {"row": d.row()})

        # One that does not answer: known once it is asked, by the press on it.
        d.over(600, 300)
        d.open(OTHER)
        wait_for(lambda: d.front() == OTHER, 5)
        notes.p.send_signal(signal.SIGSTOP)
        d.press(NOTES)
        stuck = d.comes(NOTES, "Notes is not answering", 5)
        d.token(NOTES, 0.5)
        d.press(NOTES)
        again = d.token(NOTES, 0.7)
        check("dock.one-that-does-not-answer", stuck and again is None, {"said": d.said(NOTES), "started_again": again is not None})
        top, rows = d.menu(NOTES)
        labels = [r.get("label") for r in rows]
        check("dock.its-menu-offers-force-quit", labels == ["Move Window", "Force Quit", "Keep in Dock"], {"rows": labels, "menu": {k: top.get(k) for k in ("bounds", "label")}})
        at = lambda: next(((w["x"], w["y"]) for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["focused"] and w["app_id"] == NOTES), None)  # noqa: E731
        told = lambda: [n["label"] for n in within(d.tree() or {}) if n.get("role") == "status" and n.get("label")]  # noqa: E731
        picked = d.pick(rows, "Move Window")
        said = wait_for(told, 5, 0.02)
        x, y = at() or (0, 0)
        d.key(106)
        moved = at()
        d.key(1)
        quiet = wait_for(lambda: not told(), 5, 0.02)
        check("dock.moves-the-window-of-one-that-does-not-answer", picked and moved == (x + 10, y) and at() == (x, y), {"picked": picked, "from": (x, y), "moved": moved, "put_back": at()})
        check("dock.and-says-so-to-a-screen-reader", said == ["Moving a window of Notes. The arrow keys move it, Return puts it down, and Escape puts it back."] and bool(quiet), {"said": said, "after": told()})
        notes.p.send_signal(signal.SIGCONT)
        back = d.comes(NOTES, "Running", 5)
        check("dock.it-answers-again", back, {"said": d.said(NOTES)})

        # One whose window waits for its content.
        d.press(MAIL)
        d.token(MAIL)
        mail = d.open(MAIL, " nobuffer")
        late = d.comes(MAIL, "Mail is taking long to open", 5)
        d.press(MAIL)
        again = d.token(MAIL, 0.7)
        check("dock.one-that-takes-long", late and again is None, {"said": d.said(MAIL), "started_again": again is not None})
        mail.say("redraw")
        check("dock.until-its-window-shows", d.comes(MAIL, "Running"), {"said": d.said(MAIL)})

        # The menu, over the icon, with the name away.
        x, y = d.place(FILES)
        d.over(x, y)
        wait_for(lambda: d.node(f"dock-{FILES}-name-tip"), 1, 0.01)
        top, rows = d.menu(FILES)
        labels = [r.get("label") for r in rows]
        # Nor does the name come back as the pointer does, from the next icon.
        d.over(*d.place(MAIL))
        time.sleep(0.2)
        d.over(x, y)
        time.sleep(0.5)
        named = d.node(f"dock-{FILES}-name-tip") is not None
        check("dock.the-menu", labels == ["Open", "Keep in Dock"] and not named, {"rows": labels, "name_shown": named, "bounds": top.get("bounds")})
        kept = d.pick(rows, "Keep in Dock")
        went = wait_for(lambda: d.row() == [id for id in [*KEPT, OTHER] if id != FILES], 5)
        check("dock.kept-no-more", kept and bool(went), {"picked": kept, "row": d.row()})
        _, rows = d.menu(OTHER)
        d.pick(rows, "Keep in Dock")
        time.sleep(0.5)

        # The launcher's button.
        d.is_ready()
        d.press("launcher")
        opened = wait_for(lambda: d.now()["open"], 3, 0.01)
        time.sleep(0.5)
        d.press("launcher")
        closed = d.is_closed()
        time.sleep(0.5)
        check("dock.the-button-opens-the-launcher-and-closes-it", bool(opened) and closed and not d.now()["open"], {"opened": bool(opened), "closed": closed, "now": d.now()})

        # The feed cut: nothing is guessed.
        was = {id: d.said(id) for id in d.row()}
        open(d.at("cut"), "w").close()
        cut = wait_for(lambda: d.row() and all(d.said(id) is None for id in d.row()), 5)
        check("dock.without-the-feed-the-kept-apps-stay-and-no-dot", "Running" in was.values() and bool(cut) and d.row() == [MAIL, NOTES, SETTINGS, OTHER],
              {"before": was, "after": {id: d.said(id) for id in d.row()}})
        check("dock.no-title-in-the-log", len(d.text()) > 0 and PRIVATE not in d.text(), {"characters": len(d.text())})
    finally:
        d.stop("ships")
        d.kept = None
    return d


def after_a_restart():
    """What was kept, in a second start over the first one's file."""
    first = Dock()
    file = None
    try:
        first.is_there()
        wait_for(lambda: first.row() == KEPT, 10)
        _, rows = first.menu(MAIL)
        first.pick(rows, "Keep in Dock")
        wait_for(lambda: MAIL not in first.row(), 5)
        file = first.kept_file()
    finally:
        first.stop("first")
    second = Dock(file=file)
    want, shown = [id for id in KEPT if id != MAIL], []

    def look():
        row = second.row()
        if row and row not in shown:
            shown.append(row)
        return row == want
    try:
        wait_for(look, 40, 0.01)
        time.sleep(0.5)
        # Never the first ones, for as long as the file is not read.
        check("dock.kept-over-a-restart", look() and shown == [want], {"row": second.row(), "shown_since_the_start": shown})
    finally:
        second.stop("second")


def small():
    d = Dock(rows=[("size", "small")], env={"KIT_SHELL_TRACE": "1"})
    seen = set()
    try:
        end = time.monotonic() + 30
        while time.monotonic() < end and d.node("dock") is None:
            seen.add(d.usable())
            time.sleep(0.01)
        wait_for(lambda: d.row() == KEPT, 10)
        seen.add(d.usable())
        bar, tile = d.bar()["bounds"], d.node(f"dock-{FILES}")["bounds"]
        check("dock.small", d.usable() == 69 and bar[3] == 60 and tile[1:4] == [bar[1], 40, bar[3] + 8], {"kept": d.usable(), "bar": bar, "tile": tile})
        # Each area the windows had, from the log: a wrong one is over before it can be asked for.
        areas = re.findall(r"the usable area is now \S+ \d+x(\d+)", d.text())
        together = d.asked_together()
        check("dock.the-room-is-right-from-the-first", seen <= {0, 69} and set(areas) <= {"772", "703"} and "dock" in (together or []),
              {"kept_meanwhile": sorted(seen), "areas": areas, "asked_for_together": together})

        # A menu while an app opens: the press on it ends that, and gives the keyboard back to a window.
        front = d.open(NOTES)
        d.comes(NOTES, "Running")
        d.press(MAIL)
        given = d.token(MAIL)
        _, rows = d.menu(FILES)
        time.sleep(0.5)
        stays = d.node(f"dock-{FILES}-place-menu") is not None
        check("dock.a-menu-while-an-app-opens", bool(given) and len(rows) == 2 and stays, {"token_given": bool(given), "rows": [r.get("label") for r in rows], "stays": stays})
        d.away(FILES)

        # Started from its menu, by the pointer: its token is that press's, and brings a window that opens behind.
        d.comes(NOTES, "Running")
        d.menu(FILES)
        d.press(f"{FILES}-place-menu-open")
        token = d.token(FILES)
        files = Unasked(d, FILES)
        d.windows.append(files)
        time.sleep(0.3)
        behind = d.front()
        answer = files.say(f"activate {token}") if token else None
        came = wait_for(lambda: d.front() == FILES, 3)
        check("dock.one-started-from-its-menu-comes-in-front", bool(token and came), {"token_given": bool(token), "answer": answer, "front_before": behind, "front": d.front()})
        front.close()
    finally:
        d.stop("small")


def hides():
    """One that hides: chosen in its menu, with a zoomed window, and in the next start."""
    if FAKE_UNITS is None:
        check("dock.hides", False, "no stand-in for the service manager (kit-system-fake-units) beside the system helper")
        return
    manager, d = Manager(FAKE_UNITS), None
    gone = lambda: bool(wait_for(lambda: not d.is_seen(), 3, 0.05))  # noqa: E731
    came = lambda: d.has_come()  # noqa: E731
    top = "dock-launcher-place-menu"
    try:
        d = Dock(compositor_env={"DBUS_SESSION_BUS_ADDRESS": manager.address})
        d.is_there()
        wait_for(lambda: d.row() == KEPT, 10)
        notes = d.open(NOTES)
        notes.say("maximize")
        notes.say("frame 500")
        ends = lambda: next(SCREEN[1] - w["y"] - w["height"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == NOTES)  # noqa: E731
        before = ends()
        d.press("launcher", RIGHT)
        line = wait_for(lambda: d.node(f"{top}-hide"), 5, 0.02) or {}
        menu = [r.get("label") for r in (d.node(top) or {}).get("children") or [] if r.get("label")]
        there = d.is_seen()
        d.press("launcher-place-menu-hide")
        # The pointer is over the dock then, where the menu was.
        whole = wait_for(lambda: d.usable() == 0 and notes.say("frame 100") and ends() == 0, 5, 0.02)
        went = gone()
        x, y = d.place("launcher")
        check("dock.hides", before == KEEPS and line.get("label") == "Hide the Dock Automatically" and there and bool(whole) and went,
              {"window_ends_over_the_edge": [before, ends()], "kept": d.usable(), "menu": menu, "line": {k: line.get(k) for k in ("label", "states")}, "seen_before": there, "gone_after": went})
        d.over(x, SCREEN[1] - 1)
        comes = came()
        d.press("launcher", RIGHT)
        line = wait_for(lambda: d.node(f"{top}-hide"), 5, 0.02) or {}
        d.over(x, 200)
        time.sleep(1.5)
        stays = d.is_seen()
        d.away("launcher")
        went = gone()
        check("dock.comes-at-the-edge-and-stays-for-its-menu", comes and "checked" in (line.get("states") or []) and stays and went, {"comes": comes, "states": line.get("states"), "stays": stays, "goes": went})

        # An app that ends before its window, once the dock is away again; and another at once.
        looks, says = [], []
        for id, start in ((MAIL, "7" * 32), (FILES, "8" * 32)):
            d.over(x, SCREEN[1] - 1)
            came()
            d.press(id)
            d.over(x, 200)
            opening = bool(wait_for(lambda: "open" in (d.said(id) or ""), 2, 0.02)) and gone()
            manager.tells(id, start)
            time.sleep(0.3)
            manager.tells(id, start, "failed", "exit-code", 1, 1)
            wait_for(lambda: "could not open" in (d.said(id) or ""), 3, 0.02)
            says.append((opening, d.said(id)))
            seen = came()
            time.sleep(1)
            looks.append((seen, d.is_seen(), gone() if id == FILES else bool(wait_for(lambda: not d.is_seen(), 5, 0.05))))
        check("dock.is-shown-for-a-mark", says == [(True, "Mail could not open"), (True, "Files could not open")] and looks == [(True, True, True), (False, False, True)],
              {"away_while_it_opens_and_said": says, "comes_stays_and_goes": looks})
        file = d.kept_file()
        notes.close()
        d.stop("hides")
        assistive(True)
        d = Dock(file=file, env={"KIT_SHELL_TRACE": "1"})
        d.sign = x, y
        wait_for(lambda: d.row() == KEPT, 30)
        areas = re.findall(r"the usable area is now \S+ \d+x(\d+)", d.text())
        seen = d.is_seen()

        # What a screen reader does: it is away for the eye alone.
        client, token, answer, node = None, None, None, None
        try:
            client = Client(d.pid())
            is_told_away(d, client, x)
            node = next((n for n in of_the_dock(client.walk()) if n["name"] == "Mail" and "Action" in n["ifaces"]), None)
            answer = node and client.call(node["path"], "org.a11y.atspi.Action.DoAction", "0")
            token = d.token(MAIL)
        except (LookupError, RuntimeError) as e:
            answer = str(e)
        said, stays = d.said(MAIL), not d.is_seen()
        check("dock.away-a-screen-reader-presses-an-item", token is not None and stays,
              {"item": node and {k: node[k] for k in ("role", "name", "states")}, "answer": answer, "started": token is not None, "said": said, "away_all_the_time": stays})

        d.over(x, SCREEN[1] - 1)
        comes = came()
        check("dock.hides-after-a-restart", set(areas) <= {str(SCREEN[1] - 28)} and d.usable() == 0 and not seen and comes, {"areas": areas, "kept": d.usable(), "seen": seen, "comes": comes})
        comes_at_once(d)
    finally:
        if d is not None:
            d.stop("hides-again")
        assistive(False)
        manager.stop()


def of_the_dock(nodes):
    """Those of the program's accessible objects that are in the dock's surface. The launcher's has our apps too,
    and all of the program's surfaces have one name there, so it is the one that the dock's bar is in."""
    surfaces = []
    for n in nodes:
        if n["depth"] == 1:
            surfaces.append([])
        if n["depth"] > 0:
            surfaces[-1].append(n)
    return next((s for s in surfaces if any((n["role"], n["name"]) == (TOOL_BAR, "Dock") for n in s)), [])


def is_told_away(d, client, x):
    """What a screen reader is told as the dock comes and goes (T2450), and that nothing else of it changes."""
    labels = {"Mail", "Notes", "Files", "Settings"}
    at = lambda down: d.over(x, SCREEN[1] - 1 if down else 200)  # noqa: E731
    gone = lambda: bool(wait_for(lambda: not d.is_seen(), 3, 0.05))  # noqa: E731
    all = client.walk()
    items = {n["path"]: n["name"] for n in of_the_dock(all) if n["name"] in labels and VISIBLE in n["states"] and "Action" in n["ifaces"]}
    others = [n for n in all if n["path"] not in items and SHOWING in n["states"]]
    showing = lambda: sorted(items[p] for p in items if SHOWING in client.node(p)["states"])  # noqa: E731
    away = showing()
    with client.events() as heard:
        at(True)
        out = bool(wait_for(lambda: d.is_seen() and showing() == sorted(items.values()), 5, 0.05))
        at(False)
        went = gone() and bool(wait_for(lambda: showing() == [], 3, 0.05))
    told = {name: [int(m[1]) for line in heard.lines if line.startswith(path + ":") and (m := re.search(r"StateChanged \('showing', (\d)", line))] for path, name in items.items()}
    kept = sum(SHOWING in client.node(n["path"])["states"] for n in others)
    check("dock.a-screen-reader-is-told-that-it-is-away", set(items.values()) == labels and away == [] and out and went and set(map(tuple, told.values())) == {(1, 0)} and len(others) == kept > 0,
          {"items": sorted(items.values()), "showing_while_away": away, "all_showing_as_it_comes": out, "none_after": went, "told": told, "showing_elsewhere": [len(others), kept]})

    # Brought by a pointer under it, at a scale that came while it was away, once more, and at one that comes
    # while it is out: the same picture. It is taken as it has been the same for 3.5 s: while the dock is away
    # its program draws once a second, and takes two of these to lie as the new scale has it.
    picture = lambda: ask(d.ctl, {"cmd": "picture", "rect": [0, SCREEN[1] - 160, SCREEN[0], 160]})["png"]  # noqa: E731

    def still():
        seen, since = picture(), time.monotonic()
        while time.monotonic() - since < 3.5:
            time.sleep(0.1)
            now = picture()
            if now != seen:
                seen, since = now, time.monotonic()
            assert time.monotonic() < end, "the dock's picture does not come to rest"
        return seen

    # (A scale that is set tells it to every surface, also where it is the one there was.)
    sets = lambda scale: ask(d.ctl, {"cmd": "set_scale", "scale": scale})  # noqa: E731

    def drawn(scale):
        d.over(x / scale, SCREEN[1] / scale - 1)
        wait_for(lambda: picture() != without, 3, 0.05)
        return still()
    end = time.monotonic() + 90
    sets(2)
    without = still()
    first = drawn(2)
    d.over(x / 2, 100)
    is_away = wait_for(lambda: picture() == without, 5, 0.05)
    # (Its program is told that it left as the movement ends, which is after the last of it was seen, and draws
    # for that within a second.)
    time.sleep(2.5)
    again = drawn(2)
    sets(1)
    one = drawn(1)
    sets(2)
    out = drawn(2)
    sets(1)
    at(False)
    went = gone()
    check("dock.away-its-scale-is-the-screen-s", bool(is_away) and first == again == out and without != out != one and went,
          {"away_between": bool(is_away), "at_the_scale_that_came_while_away": first == out, "once_more": again == out, "it_is_in_the_picture": without not in (first, out), "another_at_scale_1": one != out, "gone_after": went})


def comes_at_once(d):
    """Called right after a scale that came while it was away, where it did not lie before (T2470)."""
    sets = lambda scale: ask(d.ctl, {"cmd": "set_scale", "scale": scale})  # noqa: E731
    middle = lambda: ask(d.ctl, {"cmd": "picture", "rect": [560, SCREEN[1] - 60, 40, 8]})["png"]  # noqa: E731
    d.over(600, 200)
    time.sleep(2.5)
    empty, waits = middle(), []
    for _ in range(3):
        sets(2)
        time.sleep(2.5)
        sets(1)
        since = time.monotonic()
        d.over(600, SCREEN[1] - 1)
        came = wait_for(lambda: middle() != empty, 4, 0.01)
        waits.append(came and round(time.monotonic() - since, 2))
        d.over(600, 200)
        wait_for(lambda: middle() == empty, 5, 0.05)
    check("dock.away-it-comes-at-once-after-another-scale", all(waits) and min(waits) < 0.8, {"seconds": waits})


def strip():
    """From the dock's top to the screen's edge, with a window under all of it."""
    d, edge = Dock(), SCREEN[1] - 1
    tip = lambda: next((n["id"] for n in within(d.tree() or {}) if (n.get("id") or "").endswith("-name-tip")), None)  # noqa: E731
    try:
        d.is_there()
        wait_for(lambda: d.row() == KEPT, 10)
        running = {}
        for id in (NOTES, SETTINGS):
            d.open(id)
            running[id] = d.comes(id, "Running")
        d.names("under")
        under = Tall(d, "under")
        d.windows.append(under)
        at = lambda: next((w["x"], w["x"] + w["width"], w["y"] + w["height"]) for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == "under")  # noqa: E731
        pressed = lambda: int(under.say("pointer").split()[3])  # noqa: E731
        shows = lambda id: bool(wait_for(lambda: tip() == f"dock-{id}-name-tip", 1, 0.01))  # noqa: E731

        def looks(kind, starts):
            window, was = at(), pressed()
            places = {id: d.place(id)[0] for id in KEPT}
            # Aim from the bar itself: in T2469 the button began one inset too low.
            x, y, width, height = d.bar()["bounds"]
            top = SCREEN[1] - d.height + y
            gap = (places[NOTES] + places[SETTINGS]) / 2
            d.over(gap, top)
            ready = wait_for(lambda: tip() is None and d.front() == "under", 3, 0.02)
            d.press(None, at=(gap, top))
            d.press(None, RIGHT, at=(gap, top))
            # Neither neighbor should answer either button.
            taken = wait_for(lambda: tip() or d.front() in (NOTES, SETTINGS) or any(d.node(f"dock-{id}-place-menu") for id in (NOTES, SETTINGS)), 0.3, 0.02)
            leaked = pressed() - was
            check(f"dock.the-gap-at-the-top-takes-neither-item{kind}", ready and not taken and d.front() == "under" and leaked == 0,
                  {"ready": ready, "name": tip(), "front": d.front(), "taken": bool(taken), "heard_by_the_window": leaked})

            for where, id, line in (("top", NOTES, top), ("bottom", SETTINGS, top + height - 1)):
                point = places[id], line
                d.over(*point)
                named = shows(id)
                before = d.front()
                d.press(id, at=point)
                came = bool(wait_for(lambda: d.front() == id, 3, 0.02))
                d.press(id, RIGHT, at=point)
                menu = bool(wait_for(lambda: d.node(f"dock-{id}-place-menu"), 3, 0.02))
                closed = d.away(id)
                leaked = pressed() - was
                check(f"dock.both-buttons-at-the-{where}{kind}", running[id] and named and before != id and came and menu and closed and leaked == 0,
                      {"point": point, "running": running[id], "named": named, "before": before, "came": came, "menu": menu, "closed": closed, "heard_by_the_window": leaked})

            d.over(places[NOTES], edge)
            named = shows(NOTES)
            d.press(starts, at=(places[starts], edge))
            token = d.token(starts)
            d.press(NOTES, RIGHT, at=(places[NOTES], edge))
            menu = bool(wait_for(lambda: d.node(f"dock-{NOTES}-place-menu"), 3, 0.02))
            d.away(NOTES)
            leaked = pressed() - was
            check(f"dock.under-an-item-the-edge-is-its-own{kind}", window[2] >= SCREEN[1] and named and bool(token) and menu and leaked == 0,
                  {"window": window, "named": named, "started": bool(token), "menu": menu, "heard_by_the_window": leaked})
            got = {}
            for where, point in (("before_the_first", x + 5), ("between_two", (places[MAIL] + places[NOTES]) / 2), ("after_the_last", x + width - 5)):
                was = pressed()
                d.over(point, edge)
                time.sleep(0.3)
                name = tip()
                d.press(None, at=(point, edge))
                d.press(None, RIGHT, at=(point, edge))
                # Both buttons, down and up, reach the window.
                got[where] = name, bool(wait_for(lambda: pressed() - was == 4, 1, 0.02))
            check(f"dock.beside-the-items-the-edge-is-the-window-s{kind}", window[0] < x and x + width < window[1] and set(got.values()) == {(None, True)},
                  {"window": window, "dock": [x, x + width], "name_and_heard_by_the_window": got})
        looks("", FILES)

        d.press("launcher", RIGHT)
        wait_for(lambda: d.node("dock-launcher-place-menu-hide"), 5, 0.02)
        d.press("launcher-place-menu-hide")
        d.over(600, 200)
        hides = bool(wait_for(lambda: d.usable() == 0 and not d.is_seen(), 5, 0.05))
        d.over(d.place(NOTES)[0], edge)
        shown, end = [], time.monotonic() + 1.5
        while time.monotonic() < end:
            name = tip()
            if shown[-1:] != [name]:
                shown.append(name)
        check("dock.as-it-comes-one-name-that-stays", hides and d.is_seen() and [name for name in shown if name] == shown[-1:] == [f"dock-{NOTES}-name-tip"], {"hides": hides, "names": shown})
        looks("-of-one-that-hides", MAIL)
    finally:
        d.stop("strip")


class Tall(Window):
    """A window that goes from over the dock to under the screen's edge."""

    def say(self, line):
        return super().say(line.replace("toplevel 300 200", "toplevel 1000 790"))


class Unasked(Window):
    """A window that opens as one the person did not ask for, until its token is used."""

    def say(self, line):
        if line.startswith("toplevel"):
            super().say("asked off")
        return super().say(line)


FAKE_UNITS = next((f for f in (os.path.join(KIT, "target", "addon", "kit-system-fake-units"), os.path.join(KIT, "..", "desktop", "system", "target", "release", "kit-system-fake-units")) if os.access(f, os.X_OK)), None)


class Manager:
    """A stand-in for the service manager, on a bus of its own (desktop/system/fake-units)."""

    def __init__(self, fake):
        self.address = f"unix:path=/tmp/kit-dock-bus-{os.getpid()}"
        # What this bus starts (an accessibility bus) inherits its runtime folder and puts its socket there: in
        # the session's own it would take the place of the session's, and remove it as it goes.
        self.runtime = tempfile.mkdtemp(prefix="kit-dock-run-")
        self.bus = int(subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={self.address}"], capture_output=True, text=True, check=True,
                                      env=dict(os.environ, XDG_RUNTIME_DIR=self.runtime)).stdout)
        self.p = subprocess.Popen([fake], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1, env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=self.address))
        self.called = []
        self.p.stdout.readline()

    def reads(self):
        """A screen reader reads, for a desktop on this bus."""
        subprocess.run(["gdbus", "call", "--address", self.address, "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus",
                        "--method", "org.freedesktop.DBus.Properties.Set", "org.a11y.Status", "IsEnabled", "<true>"], check=True, capture_output=True, timeout=10)

    def tells(self, id, start, active="active", result="success", code=0, status=0):
        """How that start of the app is from now on."""
        self.step({"unit": f"app-{id}@1.service", "active": active, "sub": "running" if active == "active" else active, "start": start, "job": 0,
                   "result": result, "code": code, "status": status})

    def step(self, said):
        self.p.stdin.write(json.dumps(said) + "\n")
        self.p.stdin.flush()
        while (line := self.p.stdout.readline().strip()) != "fake-units: set":
            assert line, "the stand-in ended"
            self.called.append(line)

    def runs(self, id, start):
        """Once a start of the app is asked of it, it tells that it runs. Whether it was asked: a start told
        before the press was handled could be taken for the one before."""
        unit = f'"app-{id}@'
        is_asked = self.hears(unit)
        self.called = [line for line in self.called if unit not in line]
        self.tells(id, start)
        return is_asked

    def hears(self, start):
        """Whether it is asked something of that start."""
        os.set_blocking(self.p.stdout.fileno(), False)
        wait_for(lambda: self.called.append((self.p.stdout.readline() or "").strip()) or any('"called"' in line and start in line for line in self.called), 5, 0.05)
        os.set_blocking(self.p.stdout.fileno(), True)
        return any('"called"' in line and start in line for line in self.called)

    def stop(self):
        self.p.kill()
        self.p.wait()
        os.kill(self.bus, signal.SIGTERM)
        shutil.rmtree(self.runtime, ignore_errors=True)


def with_a_manager():
    """What the service manager is asked for Force Quit, and what it tells of an app that ended."""
    if FAKE_UNITS is None:
        check("dock.force-quit", False, "no stand-in for the service manager (kit-system-fake-units) beside the system helper")
        return
    manager, d = Manager(FAKE_UNITS), None
    # The helper that asks a file for a process's control group (desktop/system/fake-helper): a check cannot
    # put one into a scope of its choosing.
    groups = f"/tmp/kit-dock-groups-{os.getpid()}"
    open(groups, "w").close()
    helper = os.path.join(os.path.dirname(FAKE_UNITS), "kit-system-fake-helper")
    fault = lambda id: bool(wait_for(lambda: d.is_marked(id), 1, 0.05))  # noqa: E731
    try:
        manager.tells(NOTES, STARTED)
        # An app has its 10 s to open: in the 1.2 s of the other parts a launch could be over before a busy
        # machine had read that it opens, or before its start was told.
        d = Dock(compositor_env={"DBUS_SESSION_BUS_ADDRESS": manager.address, "ROUGE_COMPOSITOR_TEST_LATE_MS": "10000"},
                 env={"KIT_SYSTEM_HELPER": helper, "KIT_FAKE_UNITS": "/nonexistent", "KIT_FAKE_GROUPS": groups})
        d.is_there()
        wait_for(lambda: d.row() == KEPT, 10)
        notes = d.open(NOTES)
        d.comes(NOTES, "Running")
        notes.p.send_signal(signal.SIGSTOP)
        _, rows = d.menu(NOTES)  # which asks whether it answers, and changes as it does not
        wait_for(lambda: d.said(NOTES) == "Notes is not answering", 5, 0.02)
        d.away(NOTES)
        _, rows = d.menu(NOTES)
        picked = d.pick(rows, "Force Quit")
        check("dock.force-quit", manager.hears(STARTED) and picked, {"picked": picked, "the_manager_was_told": manager.called, "rows": [r.get("label") for r in rows]})
        notes.close()
        manager.tells(NOTES, STARTED, "inactive")
        d.comes(NOTES, None)

        # A fault, of an app that is not kept: its place stays, marked, until the mark is dismissed.
        manager.tells(OTHER, "6" * 32)
        other = d.open(OTHER)
        d.comes(OTHER, "Running")
        unmarked = not d.is_marked(OTHER)
        other.close()
        manager.tells(OTHER, "6" * 32, "failed", "core-dump", 3, 11)
        told = d.comes(OTHER, "Settings quit unexpectedly")
        check("dock.one-that-quit-by-a-fault", told and unmarked and fault(OTHER) and d.row() == [*KEPT, OTHER],
              {"said": d.said(OTHER), "marked": fault(OTHER), "marked_before": not unmarked, "row": d.row()})
        _, rows = d.menu(OTHER)
        labels = [r.get("label") for r in rows]
        picked = d.pick(rows, "Dismiss")
        gone = wait_for(lambda: d.row() == KEPT, 5)
        check("dock.dismiss-takes-the-mark-away", labels == ["Open", "Dismiss", "Keep in Dock"] and picked and bool(gone), {"rows": labels, "row": d.row()})

        # One that ends before its window.
        d.press(MAIL)
        asked = manager.runs(MAIL, "7" * 32)
        opening = d.comes(MAIL, "Mail is opening")
        time.sleep(0.3)
        manager.tells(MAIL, "7" * 32, "failed", "exit-code", 1, 1)
        told = d.comes(MAIL, "Mail could not open")
        check("dock.one-that-could-not-open", asked and opening and told and fault(MAIL), {"asked": asked, "opening": opening, "said": d.said(MAIL), "marked": fault(MAIL)})

        # As `flatpak run` ends where the question of the app's first start kept it closed (joinAppStates.ts).
        # Mail has its mark before each press, and Notes was at rest: no start of theirs is under way.
        for name, id, called, status, says in (("nobody-could-be-asked", MAIL, "Mail", 194, "Mail could not ask what it may do"),
                                               ("one-that-changed-meanwhile", MAIL, "Mail", 195, "Mail changed while you were asked about it"),
                                               ("closed-by-the-person", NOTES, "Notes", 193, None)):
            d.press(id)
            start = str(status) * 10 + "00"
            asked = manager.runs(id, start)
            opening = d.comes(id, f"{called} is opening")
            time.sleep(0.3)
            manager.tells(id, start, "failed", "exit-code", 1, status)
            told = d.comes(id, says)
            time.sleep(0.5)
            marked = d.is_marked(id)
            check(f"dock.{name}", asked and opening and told and d.said(id) == says and marked == (says is not None),
                  {"asked": asked, "opening": opening, "in_time": told, "said": d.said(id), "marked": marked})

        # A press on the mark itself opens it again.
        d.press(MAIL, at=d.on_mark(MAIL))
        again = d.comes(MAIL, "Mail is opening", 2)
        unmarked = bool(wait_for(lambda: not d.is_marked(MAIL), 1, 0.05))
        check("dock.a-press-opens-it-again", again and unmarked, {"said": d.said(MAIL), "marked": not unmarked})

        # One whose start is refused: no unit ever tells of it.
        manager.step({"refuses": "StartTransientUnit"})
        before = d.said(FILES)
        d.press(FILES)
        told = d.comes(FILES, "Files could not open")
        check("dock.one-that-was-not-started", before is None and told and fault(FILES), {"before": before, "said": d.said(FILES), "marked": fault(FILES)})
        manager.step({"refuses": None})
        another_id(manager, d, groups)
    finally:
        if d is not None:
            d.stop("with-a-manager")
        manager.stop()
        os.remove(groups)


def another_id(manager, d, groups):
    """Starts whose windows are told under another id (T2545): the unit is named after the entry that was
    pressed, and `flatpak run`, its main process, is in the scope of the sandbox, whose id the windows
    have. Here Notes' start runs Mail's sandbox."""
    scope = f"app-flatpak-{MAIL}-1.scope"
    with open(groups, "w") as f:
        f.write(f"4242 /user.slice/user-1000.slice/user@1000.service/app.slice/{scope}\n")
    step = {"job": 0, "result": "success", "code": 0, "status": 0}
    for name, start, has_window, result, code, status, says in (
            ("a-window-under-another-id", "a" * 32, True, "exit-code", 1, 1, None),
            ("a-crash-under-another-id", "b" * 32, True, "core-dump", 3, 11, "Notes quit unexpectedly"),
            ("no-window-under-another-id", "c" * 32, False, "exit-code", 1, 1, "Notes could not open")):
        d.press(NOTES)
        asked = manager.hears(f'"app-{NOTES}@')
        manager.called = [line for line in manager.called if NOTES not in line]
        manager.step({**step, "unit": f"app-{NOTES}@1.service", "active": "active", "sub": "running", "start": start, "pid": 4242})
        manager.step({**step, "unit": scope, "active": "active", "sub": "running", "start": "d" + start[1:]})
        is_counted = True
        if has_window:
            window = d.open(MAIL)
            is_counted = d.comes(MAIL, "Running")
            time.sleep(0.3)
            window.close()
            d.windows.remove(window)
            d.comes(MAIL, None)
        else:
            time.sleep(0.3)
        manager.step({"removed": scope})
        manager.tells(NOTES, start, "inactive" if says is None else "failed", result, code, status)
        # (Its launch may be told for 10 s yet: a mark takes its place at once, and none leaves it.)
        told = d.comes(NOTES, says, 12) if says else not wait_for(lambda: d.is_marked(NOTES), 2, 0.05)
        # (The tree says how it is before the picture need have the mark.)
        marked = bool(wait_for(lambda: d.is_marked(NOTES), 2, 0.02)) if says else d.is_marked(NOTES)
        check(f"dock.{name}", asked and is_counted and bool(told) and marked == (says is not None),
              {"asked": asked, "window_counted": is_counted, "said": d.said(NOTES), "marked": marked})
        if says is None:
            wait_for(lambda: d.said(NOTES) is None, 12)


def quits():
    """Quit in the menu, by presses of the pointer alone."""
    if FAKE_UNITS is None:
        check("dock.quit", False, "no stand-in for the service manager (kit-system-fake-units) beside the system helper")
        return
    CHAT, CHAT_STARTED = "org.example.Chat", "9" * 32
    manager, d = Manager(FAKE_UNITS), None
    windows = lambda: ask(d.ctl, {"cmd": "windows"})["windows"]  # noqa: E731
    of = lambda id: [w for w in windows() if w["app_id"] == id]  # noqa: E731
    focused = lambda: next((w["id"] for w in windows() if w["focused"]), None)  # noqa: E731
    closes = lambda window: int(window.say("pings").split()[3])  # noqa: E731

    def picks(id, value):
        """Presses a row of an app's menu: the rows' labels."""
        _, rows = d.menu(id)
        if any(row["id"].endswith(f"-menu-{value}") for row in rows):
            d.press(f"{id}-place-menu-{value}")
            wait_for(lambda: d.node(f"dock-{id}-place-menu") is None, 5, 0.02)
        else:
            d.away(id)
        return [row.get("label") for row in rows]

    def asks(window):
        """Its app opens a question over it: that window's number."""
        before = {w["id"] for w in windows()}
        window.say("d open question 120 80 cc2222 over=main")
        return wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before), None), 5, 0.02)

    def behind():
        """Another app in front of all."""
        ask(d.ctl, {"cmd": "test_focus", "id": of(OTHER)[0]["id"]})
        return bool(wait_for(lambda: d.front() == OTHER, 5, 0.02))
    try:
        for id, start in ((NOTES, STARTED), (CHAT, CHAT_STARTED)):
            manager.tells(id, start)
        d = Dock(compositor_env={"DBUS_SESSION_BUS_ADDRESS": manager.address, "ROUGE_COMPOSITOR_TEST_LATE_MS": "10000"})
        d.install(CHAT, "Chat")
        d.is_there()
        wait_for(lambda: d.row() == KEPT, 10)

        # A window with no title bar: moved, and closed.
        notes = d.open(NOTES)
        notes.say(f"extra 1 200 150 aa5533 app={NOTES}")
        wait_for(lambda: len(of(NOTES)) == 2, 5)
        d.comes(NOTES, "Running")
        at = lambda: {w["id"]: (w["x"], w["y"]) for w in of(NOTES)}  # noqa: E731
        was = at()
        rows = picks(NOTES, "move")
        wait_for(lambda: ask(d.ctl, {"cmd": "info"})["grabs"]["pointer"], 3, 0.02)
        x, y = ask(d.ctl, {"cmd": "scale"})["outputs"][0]["pointer"]
        d.over(x + 60, y + 80)
        d.press(None, at=(x + 60, y + 80))
        moved = [(now[0] - was[id][0], now[1] - was[id][1]) for id, now in at().items() if now != was[id]]
        check("dock.moves-a-window-with-no-title-bar-by-the-pointer", moved == [(60, 80)], {"moved": moved, "rows": rows})
        picks(NOTES, "quit")
        asked = wait_for(lambda: closes(notes) == 2, 3)
        time.sleep(0.5)
        still = len(of(NOTES))
        check("dock.quit-asks-each-window-once", rows == ["Move Window", "Keep in Dock", "Quit"] and bool(asked) and closes(notes) == 2 and still == 2,
              {"rows": rows, "asked_to_close": closes(notes), "windows": still})
        # (Its app goes on: one that has gone does not run.)
        notes.say("extra-gone")
        notes.say("close")
        gone = wait_for(lambda: not of(NOTES), 5)
        # (The dock hears of it a moment later, and its menu changes, also one that is open by then.)
        d.menu(NOTES)
        labels = lambda: [row.get("label") for row in d.menu_now(NOTES)[1]]  # noqa: E731
        wait_for(lambda: labels() == ["Open", "Keep in Dock"], 5, 0.02)
        rows = labels()
        d.away(NOTES)
        check("dock.a-part-of-the-system-with-no-window-has-no-quit", bool(gone) and d.said(NOTES) == "Running" and rows == ["Open", "Keep in Dock"],
              {"windows": len(of(NOTES)), "said": d.said(NOTES), "rows": rows})
        ended = manager.hears(STARTED)
        check("dock.quit-ends-nothing", not ended, {"the_manager_was_told": manager.called})

        # One that a dialog holds.
        d.open(OTHER)
        mail = d.open(MAIL)
        d.comes(MAIL, "Running")
        dialog = asks(mail)
        is_behind = behind()
        picks(MAIL, "quit")
        came = wait_for(lambda: focused() == dialog, 5, 0.02)
        held = closes(mail)
        mail.say("d close question")
        asked = wait_for(lambda: closes(mail) == 1, 3)
        check("dock.quit-brings-a-dialog-and-asks-its-window-after-it", is_behind and bool(came) and held == 0 and bool(asked),
              {"behind_first": is_behind, "the_dialog_came": bool(came), "asked_meanwhile": held, "asked_after": closes(mail)})
        mail.close()

        # A minimized one, whose app then asks.
        settings = d.open(SETTINGS)
        d.comes(SETTINGS, "Running")
        settings.say("minimize")
        away = wait_for(lambda: of(SETTINGS)[0]["minimized"], 5, 0.02)
        is_behind = behind()
        picks(SETTINGS, "quit")
        back = wait_for(lambda: not of(SETTINGS)[0]["minimized"], 5, 0.02)
        asked = wait_for(lambda: closes(settings) == 1, 3)
        question = asks(settings)
        came = wait_for(lambda: focused() == question, 5, 0.02)
        check("dock.quit-brings-a-minimized-window-back-with-its-question", bool(away) and is_behind and bool(back) and bool(asked) and bool(came),
              {"minimized": bool(away), "behind_first": is_behind, "came_back": bool(back), "asked_to_close": closes(settings), "its_question_in_front": bool(came)})
        settings.close()

        # Two after each other: the first one, which a dialog holds, is still asked once the dialog has gone.
        first, second = d.open(FILES), d.open(MAIL)
        d.comes(FILES, "Running")
        d.comes(MAIL, "Running")
        asks(first)
        picks(FILES, "quit")
        picks(MAIL, "quit")
        asked = wait_for(lambda: closes(second) == 1, 3)
        held = closes(first)
        first.say("d close question")
        then = wait_for(lambda: closes(first) == 1, 3)
        check("dock.quit-two-after-each-other-and-the-first-is-still-asked", bool(asked) and held == 0 and bool(then),
              {"second_asked": closes(second), "first_asked_meanwhile": held, "first_asked_after": closes(first)})

        # One of a person's own apps with no window.
        # (The compositor knows it by the person's own entry, not the image's.)
        ask(d.ctl, {"cmd": "test_units", "entries": d.apps,
                    "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{CHAT}@1.service"})
        chat = Window(d, CHAT)
        d.windows.append(chat)
        d.comes(CHAT, "Running")
        chat.say("close")
        wait_for(lambda: not of(CHAT), 5)
        # (New in the row: a press waits until nothing moves.)
        d.still(CHAT)
        rows = picks(CHAT, "quit")
        ended = manager.hears(CHAT_STARTED)
        check("dock.quit-ends-an-app-with-no-window", rows == ["Open", "Keep in Dock", "Quit"] and ended,
              {"rows": rows, "row": d.row(), "said": d.said(CHAT), "the_manager_was_told": [line for line in manager.called if line]})
    finally:
        if d is not None:
            d.stop("quits")
        manager.stop()


ALT, END, ENTER = 56, 107, 28


def forces():
    """Force Quit in Quit's place while Option is held (T2541)."""
    if FAKE_UNITS is None:
        check("dock.option", False, "no stand-in for the service manager (kit-system-fake-units) beside the system helper")
        return
    CHAT, CHAT_STARTED, MAIL_STARTED, HELPER = "org.example.Chat", "9" * 32, "7" * 32, "e" * 32
    helper_unit = f"app-flatpak-{NOTES}-4242.scope"
    manager, d = Manager(FAKE_UNITS), None
    closes = lambda window: int(window.say("pings").split()[3])  # noqa: E731
    row = lambda id: d.node(f"dock-{id}-place-menu-quit") or {}  # noqa: E731
    says = lambda id, label: bool(wait_for(lambda: row(id).get("label") == label, 5, 0.02))  # noqa: E731
    size = lambda id: (d.node(f"dock-{id}-place-menu") or {}).get("bounds")  # noqa: E731

    def helper(active):
        manager.step({"unit": helper_unit, "active": active, "sub": "running" if active == "active" else "dead", "start": HELPER, "job": 0, "result": "success", "code": 0, "status": 0})

    def choose(id):
        """With Option held, a press of the pointer on the row: what it said at the press."""
        d.key(ALT, "press")
        shown = says(id, "Force Quit")
        d.press(f"{id}-place-menu-quit")
        wait_for(lambda: d.node(f"dock-{id}-place-menu") is None, 5, 0.02)
        d.key(ALT, "release")
        return shown

    try:
        for id, start in ((NOTES, STARTED), (CHAT, CHAT_STARTED), (MAIL, MAIL_STARTED)):
            manager.tells(id, start)
        helper("active")
        manager.reads()
        d = Dock(compositor_env={"DBUS_SESSION_BUS_ADDRESS": manager.address, "ROUGE_COMPOSITOR_TEST_LATE_MS": "10000"})
        d.install(CHAT, "Chat")
        d.is_there()
        wait_for(lambda: d.row() == KEPT, 10)

        # One that ignores a request to close, and has a process beside it in a unit of its own.
        notes = d.open(NOTES)
        d.comes(NOTES, "Running")
        d.menu(NOTES)
        was = (says(NOTES, "Quit"), size(NOTES))
        d.key(ALT, "press")
        held = (says(NOTES, "Force Quit"), size(NOTES))
        d.key(ALT, "release")
        let_go = (says(NOTES, "Quit"), size(NOTES))
        check("dock.option-changes-quit-while-the-menu-is-open", was[0] and held[0] and let_go[0] and was[1] == held[1] == let_go[1], {"before": was, "held": held, "let_go": let_go})
        d.away(NOTES)
        d.key(ALT, "press")
        d.menu(NOTES)
        opened = says(NOTES, "Force Quit")
        d.key(ALT, "release")
        after = says(NOTES, "Quit")
        check("dock.option-held-as-the-menu-opens", opened and after, {"opened_with_it": opened, "after_it": after, "row": row(NOTES).get("label")})
        d.away(NOTES)

        d.menu(NOTES)
        d.key(END)
        client = Client(d.pid(), session=manager.address)
        focused = lambda: [n["name"] for n in client.walk() if 12 in n["states"]]  # noqa: E731
        on_quit = bool(wait_for(lambda: focused()[-1:] == ["Quit"], 5))
        with client.events() as ev:
            d.key(ALT, "press")
            on_force = bool(wait_for(lambda: focused()[-1:] == ["Force Quit"], 5))
            time.sleep(0.5)
        told = [line for line in ev.lines if "accessible-name" in line]
        check("dock.option-is-heard-on-the-row-with-the-keys", on_quit and on_force and bool(told), {"on_quit": on_quit, "on_force_quit": on_force, "told": told[:3], "focused": focused()})
        d.key(ALT, "release")
        d.away(NOTES)

        d.menu(NOTES)
        shown = choose(NOTES)
        both = manager.hears(STARTED), manager.hears(HELPER)
        time.sleep(0.5)
        check("dock.force-quit-under-option-asks-no-window", shown and both[0] and closes(notes) == 0, {"shown": shown, "asked_to_close": closes(notes), "the_manager_was_told": manager.called})
        check("dock.force-quit-ends-every-unit-of-the-app", all(both), {"app": both[0], "beside_it": both[1], "the_manager_was_told": manager.called})
        notes.close()
        helper("inactive")
        manager.tells(NOTES, STARTED, "inactive")

        # One with a question of unsaved work open: ended, with nothing asked.
        mail = d.open(MAIL)
        d.comes(MAIL, "Running")
        before = {w["id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"]}
        mail.say("d open question 120 80 cc2222 over=main")
        asking = wait_for(lambda: {w["id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"]} - before, 5, 0.02)
        d.menu(MAIL)
        shown = choose(MAIL)
        ended = manager.hears(MAIL_STARTED)
        check("dock.force-quit-with-a-question-open", bool(asking) and shown and ended and closes(mail) == 0, {"asking": bool(asking), "shown": shown, "ended": ended, "asked_to_close": closes(mail)})
        mail.close()

        # One with no window, by the keys. (Known to the compositor by the person's own entry, as in quits.)
        ask(d.ctl, {"cmd": "test_units", "entries": d.apps,
                    "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{CHAT}@1.service"})
        chat = Window(d, CHAT)
        d.windows.append(chat)
        d.comes(CHAT, "Running")
        chat.say("close")
        wait_for(lambda: not [w for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == CHAT], 5)
        d.still(CHAT)
        d.menu(CHAT)
        quit_first = says(CHAT, "Quit")
        d.key(END)
        d.key(ALT, "press")
        shown = says(CHAT, "Force Quit")
        d.key(ENTER)
        d.key(ALT, "release")
        ended = manager.hears(CHAT_STARTED)
        check("dock.force-quit-of-an-app-with-no-window-by-the-keys", quit_first and shown and ended, {"quit_first": quit_first, "shown": shown, "ended": ended})
    except (LookupError, RuntimeError) as e:
        check("dock.option.run", False, {"error": str(e)})
    finally:
        if d is not None:
            d.stop("forces")
        manager.stop()


def sizes():
    """The size set by another program, as Settings does (T3183)."""
    d = Dock()
    try:
        d.is_there()
        wait_for(lambda: d.row() == KEPT, 10)
        notes = d.open(NOTES)
        notes.say("maximize")
        notes.say("frame 500")
        ends = lambda: next(SCREEN[1] - w["y"] - w["height"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == NOTES)  # noqa: E731
        tile = lambda: round((d.node(f"dock-{MAIL}") or {"bounds": [0, 0, 0, 0]})["bounds"][2])  # noqa: E731
        program = lambda *what: subprocess.Popen([NODE, ASK, *what], cwd=KIT, env={**os.environ, **d.ours}, stdout=subprocess.PIPE, text=True)  # noqa: E731
        says = lambda *what: program(*what).communicate(timeout=20)[0].strip()  # noqa: E731
        told, follower = [], program("settings")
        threading.Thread(target=lambda: told.extend(json.loads(line) for line in follower.stdout if line.startswith("{")), daemon=True).start()
        wait_for(lambda: told, 10, 0.02)
        first = told[:1] == [{"size": 48, "isHiding": False, "isFull": False}]

        # Sixteen steps, 100 ms apart: shorter than it takes the size to be still.
        steps = program("steps", "49", "64", "100")
        kept, tiles = [d.usable()], [tile()]
        while steps.poll() is None:
            for seen, now in ((kept, d.usable()), (tiles, tile())):
                if now and seen[-1] != now:
                    seen.append(now)
        meanwhile = list(kept)
        end = time.monotonic() + 3
        while time.monotonic() < end:
            for seen, now in ((kept, d.usable()), (tiles, tile())):
                if now and seen[-1] != now:
                    seen.append(now)
        said = steps.stdout.read().strip()
        check("dock.size-follows-each-step", said == "set" and len(tiles) > 4 and tiles == sorted(tiles) and tiles[-1] == 64, {"said": said, "tiles": tiles})
        check("dock.room-follows-once-the-size-is-still", meanwhile == [KEEPS] and kept == [KEEPS, 105], {"during_the_steps": meanwhile, "in_all": kept})
        whole = wait_for(lambda: notes.say("frame 100") and ends() == 105, 5, 0.02)
        check("dock.a-window-follows-the-size", bool(whole), {"ends": ends()})
        check("dock.tells-the-settings", first and bool(told) and told[-1] == {"size": 64, "isHiding": False, "isFull": False}, {"first": told[:1], "last": told[-1:]})

        got = {}
        for size in ("32", "72"):
            says("size", size)
            wait_for(lambda: tile() == int(size), 3, 0.02)
            time.sleep(1)
            got[size] = tile(), d.usable()
        check("dock.the-smallest-and-the-largest", got == {"32": (32, 57), "72": (72, 117)}, {"tile_and_room": got})
        says("size", "57")
        wait_for(lambda: d.usable() == 94, 3, 0.02)
        follower.kill()
        file = d.kept_file()
        notes.close()
        d.stop("sizes")
        d = Dock(file=file, env={"KIT_SHELL_TRACE": "1"})
        seen = set()
        end = time.monotonic() + 30
        while time.monotonic() < end and d.node("dock") is None:
            seen.add(d.usable())
            time.sleep(0.01)
        wait_for(lambda: d.row() == KEPT, 10)
        seen.add(d.usable())
        check("dock.a-size-is-kept-from-the-first-picture", seen <= {0, 94} and 94 in seen and "dock" in (d.asked_together() or []), {"rooms_seen": sorted(seen), "tile": tile()})
    finally:
        d.stop("sizes-again")


def hidden_size():
    """One that hides, and its size set meanwhile (T3183): no room before, during or after, and it comes at
    the new size."""
    d = Dock(rows=[("isHiding", "yes")])
    try:
        wait_for(lambda: d.row() == KEPT, 30)
        window = d.open(NOTES)
        window.say("maximize")
        away = bool(wait_for(lambda: d.usable() == 0 and not d.is_seen(), 5, 0.05))
        tile = lambda: round((d.node(f"dock-{MAIL}") or {"bounds": [0, 0, 0, 0]})["bounds"][2])  # noqa: E731
        rooms, before = {d.usable()}, tile()
        steps = subprocess.Popen([NODE, ASK, "steps", "49", "64", "100"], cwd=KIT, env={**os.environ, **d.ours}, stdout=subprocess.PIPE, text=True)
        while steps.poll() is None:
            rooms.add(d.usable())
        end = time.monotonic() + 1.5
        while time.monotonic() < end:
            rooms.add(d.usable())
        said, unseen = steps.stdout.read().strip(), not d.is_seen()
        x = d.place("launcher")[0]
        d.over(x, SCREEN[1] - 1)
        came = d.has_come()
        rooms.add(d.usable())
        save = os.environ.get("KIT_JOB_FILES")
        if save:
            with open(os.path.join(save, "dock-hidden-size.png"), "wb") as f:
                f.write(ask(d.ctl, {"cmd": "picture"})["png"])
        bar = d.bar()["bounds"]
        check("dock.a-hidden-one-takes-a-new-size-and-keeps-no-room", away and said == "set" and rooms == {0} and unseen and came and (before, tile(), bar[3]) == (48, 64, 96),
              {"away": away, "said": said, "rooms": sorted(rooms), "unseen_after": unseen, "came": came, "tile": [before, tile()], "bar": bar})
        window.close()
    finally:
        d.stop("hidden-size")


def crowd():
    """More items than fit at the chosen size (T3183): all on the screen, and the room is that of the
    size they are drawn at, changed once with each change of the row."""
    extra = [f"org.example.App{i:02}" for i in range(30)]
    def fill(desktop):
        for i in range(5):
            with open(os.path.join(desktop.downloads(), f"{i}.txt"), "w") as f:
                f.write("x")

    d = Dock(rows=[], extra=extra, downloads=fill)
    follower = None
    try:
        d.is_there()
        wait_for(lambda: len(d.row()) == len(KEPT) + len(extra), 15)
        tile = lambda: round((d.node(f"dock-{MAIL}") or {"bounds": [0, 0, 0, 0]})["bounds"][2])  # noqa: E731
        keeps = lambda: 8 + tile() + 2 * int(tile() / 4 + 0.5) + 1  # noqa: E731
        whole = lambda: d.bar()["bounds"]  # noqa: E731
        inside = lambda b: b[0] >= 8 and b[0] + b[2] <= SCREEN[0] - 8  # noqa: E731

        def folder(name):
            save = os.environ.get("KIT_JOB_FILES")
            if save:
                with open(os.path.join(save, f"dock-crowd-{name}.png"), "wb") as f:
                    f.write(ask(d.ctl, {"cmd": "picture"})["png"])

        def rooms(do, there):
            """What is kept, each value once as it comes, while `do` changes the row."""
            seen = [d.usable()]
            do()
            end = time.monotonic() + 30
            rest = None
            while time.monotonic() < end and (rest is None or time.monotonic() < rest):
                now = d.usable()
                if now != seen[-1]:
                    seen.append(now)
                if rest is None and there():
                    rest = time.monotonic() + 1.5
            return seen

        wait_for(lambda: d.usable() == keeps(), 5)
        check("dock.a-full-dock-is-on-the-screen", tile() < 48 and inside(whole()), {"tile": tile(), "bar": whole()})
        check("dock.a-full-dock-keeps-the-room-of-its-drawn-size", d.usable() == keeps(), {"kept": d.usable(), "tile": tile()})
        says = subprocess.Popen([NODE, ASK, "settings"], cwd=KIT, env={**os.environ, **d.ours}, stdout=subprocess.PIPE, text=True)
        follower = says
        told = says.stdout.readline().strip()
        check("dock.says-that-it-is-full", told.startswith("{") and json.loads(told) == {"size": 48, "isHiding": False, "isFull": True}, {"told": told})
        folder("at-rest")

        before, many = tile(), len(d.row())
        window = []
        seen = rooms(lambda: window.append(d.open(OTHER)), lambda: len(d.row()) == many + 1)
        check("dock.the-room-changes-once-as-an-item-comes", len(seen) <= 2 and seen[-1] == keeps() and tile() <= before and inside(whole()), {"kept": seen, "tile": [before, tile()], "bar": whole()})
        before = tile()
        seen = rooms(lambda: window[0].say("minimize"), lambda: any((n.get("id") or "").startswith("dock-window-") for n in within(d.bar() or {})))
        check("dock.the-room-changes-once-as-a-window-is-minimized", len(seen) <= 2 and seen[-1] == keeps() and inside(whole()), {"kept": seen, "tile": [before, tile()], "bar": whole()})

        # The names at both ends, and a folder's card, are on the screen.
        for id in ("launcher", "folder-downloads"):
            d.over(*d.place(id))
            name = wait_for(lambda: d.node(f"dock-{id}-name-tip"), 3, 0.02) or {"bounds": [-1, 0, 0, 0]}
            left = name["bounds"][0]
            check(f"dock.a-full-dock-names-{id}", left >= 0 and left + name["bounds"][2] <= SCREEN[0], {"name": name["bounds"]})
            folder(f"name-{id}")
        # Its folder is near the end of the bar: the card keeps the dock's margin from the screen's sides,
        # a wide one and a narrow one.
        for kind, files in (("wide", 5), ("narrow", 0)):
            for i in range(files, 5):
                if os.path.exists(os.path.join(d.downloads(), f"{i}.txt")):
                    os.remove(os.path.join(d.downloads(), f"{i}.txt"))
            d.over(600, 200)
            d.press("folder-downloads")
            card = wait_for(lambda: d.node("dock-folder-downloads-card"), 5, 0.02)
            time.sleep(1.5)
            card = d.node("dock-folder-downloads-card")
            left, _, wide, _ = card["bounds"] if card else (-1, 0, 0, 0)
            check(f"dock.a-full-dock-s-{kind}-card-keeps-its-margin", left >= 8 and left + wide <= SCREEN[0] - 8 and (wide > 400) == (files > 0), {"card": card and card["bounds"]})
            folder(f"card-{kind}")
            d.key(1)
            wait_for(lambda: d.node("dock-folder-downloads-card") is None, 5, 0.02)
    finally:
        if follower:
            follower.kill()
        d.stop("crowd")


def meets():
    """A maximized window ends where a dragged one lines up: a point over the dock's drawn edge, not over the
    room for its shadow (T2892). Both sizes, both renderers, the scales 1, 1.75 and 2."""
    for renderer in ("pixman", "gles"):
        for size in ("regular", "small"):
            d = Dock(rows=[("size", size)], renderer=renderer)
            try:
                d.is_there()
                wait_for(lambda: d.row() == KEPT, 30)
                window = d.open(NOTES)
                window.say("maximize")
                for scale in (1, 1.75, 2):
                    ask(d.ctl, {"cmd": "set_scale", "scale": scale})

                    seen = {}

                    def look():
                        window.say("frame 100")
                        output = ask(d.ctl, {"cmd": "scale"})["outputs"][0]
                        rows = d.picture()
                        # In pixels, up from the screen's bottom in its middle, where the dock is: the window's
                        # own color, and over its rows the first that is the dock's, which is light.
                        column = len(rows[0]) // 8
                        colors = [pixel(rows, column, y) for y in range(len(rows))]
                        # (Blue, not its one color: the dock's shadow falls on its last rows.)
                        ends = next((y + 1 for y in reversed(range(len(colors))) if colors[y][2] - colors[y][0] > 60), None)
                        starts = next((y for y in range(ends, len(colors)) if min(colors[y]) > 150), None) if ends else None
                        if starts is None:
                            return False
                        scale = output["scale"]
                        seen.update(scale=scale, window_ends_px=ends, dock_drawn_from_px=starts, gap_px=starts - ends, gap=round((starts - ends) / scale, 2))
                        # A point, to the whole pixel on either side.
                        return int(scale) <= seen["gap_px"] <= math.ceil(scale)

                    meets_it = bool(wait_for(look, 5, 0.1))
                    check(f"dock.a-maximized-window-meets-it.{renderer}.{size}.{scale}", meets_it, seen)
                    print(f"MEASURE dock meets {renderer} {size} {scale}: {seen}", flush=True)
                    if (files := os.environ.get("KIT_JOB_FILES")) and renderer == "pixman" and size == "regular":
                        for look_as in ("light", "dark"):
                            d.app.call("appearance", dark=look_as == "dark")
                            time.sleep(1.5)
                            window.say("frame 100")
                            with open(os.path.join(files, f"{os.environ.get('MEETS_NAME', 'after')}-{scale}-{look_as}.png"), "wb") as f:
                                f.write(ask(d.ctl, {"cmd": "picture"})["png"])
                        d.app.call("appearance", dark=False)
                window.close()
            finally:
                d.stop("meets")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} dock: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    for part in (as_it_ships, after_a_restart, small, strip, hides, with_a_manager, quits, forces, sizes, hidden_size, crowd, meets):
        part()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
