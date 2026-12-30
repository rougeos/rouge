"""The icons of apps in the menu bar (T2301), in the desktop's one program under our compositor
(desktop/compositor), with stand-ins for what is around it: a private bus, apps with status icons
(desktop/system/fake-status-app) that are each in a sandbox of its own as Flatpak writes its facts, and the
service manager (desktop/system/fake-units).

- `app-icons.none-of-an-app-with-none`: no item in the bar, with an app from the store running;
- `app-icons.shown`: an app that registers an icon has one item, left of the system's own, which
  stay where they were; its picture is on the screen in the picture's color;
- `app-icons.named-by-its-sandbox`: an app that says it is "Files" is called by its own name;
- `app-icons.none-outside-a-sandbox` and `app-icons.passive-is-not-drawn`;
- `app-icons.menu`: a press opens a menu that is the app's name, Open and Quit;
- `app-icons.the-apps-own-rows-are-under-ours`: an app with a menu is asked for it as it is opened and not
  before; its rows come under the bar's, with their marks;
- `app-icons.a-row-pressed-is-told-once`: the app is given a token, hears of that row, then that its menu is
  closed;
- `app-icons.a-row-leaves-the-keyboard-where-it-was`: no window is waited for after it, and the one in front
  has the keyboard again at once;
- `app-icons.a-menu-is-not-seen-to-grow`: an app that takes 60 ms: the menu is there with its rows at once;
- `app-icons.one-that-is-late-moves-nothing`: one that takes longer than the bar waits: the menu opens
  without its rows, and they come under Open and Quit, which stay where they are, and are drawn to the last;
- `app-icons.one-that-does-not-answer`: the menu opens all the same, and says so after a time;
- `app-icons.arrows`: Left goes on from the first of them to the system menu, and Right back to it (T1790);
- `app-icons.the-next-opening-of-a-silent-one-has-force-quit`;
- `app-icons.a-quit-of-its-own-that-does-nothing`: an app with a Quit row has none of ours; chosen, and the app
  goes on, the menu opened 5 s later has Force Quit, which ends it;
- `app-icons.says-that-it-could-not-quit`: with a manager that refuses, the menu's heading says so;
- `app-icons.and-says-so-once`: the menu opened after that one says it no more;
- `app-icons.quit-asks-a-window-that-came-to-close`: a window opened between the menu and the press on Quit;
  the menu's rows stay, the window is asked to close, and nothing is ended;
- `app-icons.a-question-said-no-to-keeps-quit`: the app shows a second window at the close, which is its
  question, and takes it away again, its own window staying: 6 s later nothing has been signalled, the row is
  Quit still, and the window closed later ends nothing;
- `app-icons.one-that-hides-in-its-icon-is-asked-to-end`: it closes its windows at our Quit and goes on: 5 s
  later its process is sent the signal that ends a program, and the manager is told to stop nothing;
- `app-icons.one-that-will-not-end-has-force-quit`: it goes on past that signal: it is left, and 10 s later the
  menu has Force Quit, which ends it;
- `app-icons.quit-ends-every-start-of-that-app-alone`: of two starts of an app both are over, and its
  icon is gone; another's stays;
- `app-icons.one-that-ignores-the-stop-is-killed`: it is told to stop, killed after that, and gone;
- `app-icons.eight-at-most`: of eleven, with an item that says that there are three more;
- `app-icons.a-row-has-the-icons-own-title-too`: in that item's menu, after its app's name, and cut short;
- `app-icons.one-with-no-place-is-brought-in`: picked in that item's menu, it is in the bar, and there are
  three more still;
- `app-icons.open-starts-the-app`: Open runs the app's own command, with a token to come in front.

The service manager's stand-in only says what it is told. What the real one does then (the process ends,
the unit goes) the check does. Which app a window is of is said to the compositor (`test_units`).

The compositor's binary is KIT_COMPOSITOR, or target/compositor/rouge-compositor; without one the
part is UNJUDGED, or a FAIL where the workflow leaves `required` beside it. The stand-ins are the build
job's (target/addon) or a checkout's own (../desktop/system/target/release).

    python3 ../desktop/apps/shell-menubar/test/appIcons.py     # after building ../desktop/apps/shell

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402
from launcher import BUNDLE, Desktop, ask_ok  # noqa: E402
from switcher import Window  # noqa: E402

# The clock moves the items before it only as its hour gains or loses a figure, or the date changes: a zone in
# which the hour goes on for half an hour at least.
ZONE = "UTC" if time.gmtime().tm_min < 30 else "Asia/Kolkata"

FAKES = next((folder for folder in (os.path.join(KIT, "target", "addon"), os.path.join(KIT, "..", "desktop", "system", "target", "release"))
              if os.access(os.path.join(folder, "kit-system-fake-status-app"), os.X_OK)), None)
CHAT, SYNC = "org.example.Chat", "org.example.Sync"
SLICE = f"/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice"
GREEN, ESC, LEFT, RIGHT = (40, 200, 80), 1, 105, 106


def walk(node):
    yield node
    for child in node.get("children") or []:
        yield from walk(child)


class Lines:
    """A stand-in, told a line of JSON at a time."""

    def __init__(self, program, address, before=None):
        self.p = subprocess.Popen([os.path.join(FAKES, program)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                                  env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address), preexec_fn=before)
        self.first = self.p.stdout.readline().strip()

    def tell(self, line, answer):
        """What it prints until it has done that."""
        self.p.stdin.write(json.dumps(line) + "\n")
        self.p.stdin.flush()
        said = []
        while (got := self.p.stdout.readline().strip()) != answer:
            assert got, f"a stand-in ended at {line}"
            said.append(got)
        return said

    def end(self):
        self.p.kill()
        self.p.wait()


class Bar:
    def __init__(self, *more):
        """`more`: other apps than the two that are installed, by their ids."""
        self.stand = tempfile.mkdtemp(prefix="t2301-", dir="/tmp")
        self.groups = os.path.join(self.stand, "groups")
        open(self.groups, "w").close()
        self.address = f"unix:path={self.stand}/bus"
        self.bus = int(subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={self.address}"],
                                      capture_output=True, text=True, check=True).stdout.split()[0])
        self.manager = Lines("kit-system-fake-units", self.address)
        self.apps, self.instances, self.windows = [], 100, []
        # What the manager was told, and how much of it is done.
        self.words, self.done = [], 0

        def prepare(desktop):
            command, self.started = desktop.marks(CHAT)
            desktop.install_flatpak("persons", CHAT, "Chat", command)
            for id in (SYNC, *more):
                desktop.install_flatpak("persons", id, id.split(".")[-1], "/bin/true")
        self.d = Desktop(BUNDLE, {
            "DBUS_SESSION_BUS_ADDRESS": self.address, "KIT_SYSTEM_HELPER": os.path.join(FAKES, "kit-system-fake-helper"),
            "KIT_FAKE_UNITS": self.stand, "KIT_FAKE_GROUPS": self.groups, "KIT_SYSTEM_CGROUP": self.stand, "TZ": ZONE,
        }, prepare=prepare)

    def app(self, id, sandboxed=True, declines=False):
        """An app of the store that runs: its process, its sandbox's facts and its unit. With no sandbox,
        a program that is in none. One that `declines` goes on past SIGTERM."""
        self.instances += 1
        number, start = str(self.instances), f"{self.instances:032x}"
        unit = f"app-flatpak-{id}-{number}.scope" if sandboxed else f"app-{id}@{number}.service"
        facts = self.d.at(".flatpak", number)
        if sandboxed:
            os.makedirs(facts)
            with open(os.path.join(facts, "info"), "w") as f:
                f.write(f"[Application]\nname={id}\nruntime=runtime/org.example.Platform/x86_64/1\n")

        def join():
            if declines:
                signal.signal(signal.SIGTERM, signal.SIG_IGN)
            # Its unit's control group, as the service manager's helper reads it.
            os.makedirs(os.path.join(self.stand, unit), exist_ok=True)
            with open(os.path.join(self.stand, unit, "cgroup.procs"), "w") as f:
                f.write(f"{os.getpid()}\n")
            with open(self.groups, "a") as f:
                f.write(f"{os.getpid()} {SLICE}/{unit}\n")
            if sandboxed:
                with open(os.path.join(facts, "pid"), "w") as f:
                    f.write(str(os.getpid()))
        app = Lines("kit-system-fake-status-app", self.address, join)
        app.start, app.unit, app.ignores_stop = start, unit, False
        self.manage({"unit": unit, "active": "active", "sub": "running", "start": start, "job": 0,
                           "result": "success", "code": 0, "status": 0, "group": f"/{unit}"})
        self.apps.append(app)
        return app

    def icon(self, app, path="/a", color=GREEN, **says):
        """Has the app show an icon; what the watcher answered."""
        app.tell({"icon": path, "says": {"Title": "", "Status": "Active", "IconPixmap": {"pictures": [[32, 32, [255, *color]]]}, **says}}, "set")
        return app.tell({"register": path}, "set")

    def items(self):
        """The bar's items of apps, in the tree's order."""
        return [n for n in walk(self.d.tree()) if re.fullmatch(r"menu-bar-app-\d+", str(n.get("id") or ""))]

    def shows(self, *names, timeout=8):
        """Whether exactly these come to be there, by their labels in any order."""
        return bool(wait_for(lambda: sorted(i.get("label") for i in self.items()) == sorted(names), timeout, 0.05))

    def item(self, name):
        return next((i for i in self.items() if i.get("label") == name), None)

    def press(self, node):
        x, y, w, h = node["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def menu(self, name):
        """Opens the item's menu; its rows, and all it says."""
        self.press(self.item(name))
        rows = wait_for(lambda: self.rows(name), 5, 0.05) or {}
        return rows, json.dumps(self.d.node(f"{self.item(name)['id']}-menu"), ensure_ascii=False)

    def rows(self, name):
        """The rows of its menu, if that is open, by their values."""
        start = f"{self.item(name)['id']}-menu"
        return {n["id"][len(start) + 1:]: n for n in walk(self.d.node(start) or {}) if re.fullmatch(re.escape(start) + r"-[A-Za-z]+", str(n.get("id") or ""))}

    def opens(self, name):
        """Presses the item: the seconds until its menu is there, the values of its rows as it is first seen, the app's
        among them, and where Open and Quit are."""
        start, began = f"{self.item(name)['id']}-menu", time.monotonic()
        self.press(self.item(name))
        menu = wait_for(lambda: self.d.node(start), 5, 0.002)
        return time.monotonic() - began, self.all_rows(name, menu), self.places(name)

    def all_rows(self, name, menu=None):
        start = f"{self.item(name)['id']}-menu-"
        found = [n for n in walk(menu or self.d.node(start[:-1]) or {}) if n.get("role", "").startswith("menuitem") and str(n.get("id") or "").startswith(start)]
        return [n["id"][len(start):] for n in sorted(found, key=lambda n: n["bounds"][1])]

    def places(self, name):
        return {value: row["bounds"] for value, row in self.rows(name).items() if value in ("open", "quit")}

    def whole_after(self, name):
        """The milliseconds until its menu, which has grown, is drawn to its end: the same above its first row and
        under its last. None if it is not within a second."""
        x, y, w, h = self.d.node(f"{self.item(name)['id']}-menu")["bounds"]
        began, pictures = time.monotonic(), []
        while time.monotonic() - began < 1:
            pictures.append((round((time.monotonic() - began) * 1000), ask(self.d.ctl, {"cmd": "picture"})["png"]))
            time.sleep(0.005)

        # (Read once all are taken: reading one takes longer than what is measured.)
        def is_whole(png):
            above, under = (pixel(png_rows(png), round(x + w / 2), round(at)) for at in (y + 3, y + h - 3))
            return near(above, under, 8)
        return next((at for at, png in pictures if is_whole(png)), None) if is_whole(pictures[-1][1]) else None

    def close_menu(self, name):
        self.d.key(ESC)
        wait_for(lambda: self.d.node(f"{self.item(name)['id']}-menu") is None, 5, 0.05)

    def pick(self, name, value):
        """Presses a row of the menu that is open; whether it was there."""
        row = f"{self.item(name)['id']}-menu-{value}"
        if self.d.node(row) is None:
            return False
        self.d.app.act(row, surface="menu-bar")
        return True

    def anew(self, app):
        """That app ended, and started again with its icon: a run that nothing was asked of."""
        app.end()
        self.manage({"removed": app.unit})
        app = self.app(CHAT)
        self.icon(app)
        self.shows("Chat", "Sync", "Sync", "Sync")
        return app

    def press_row(self, name, value):
        """A real press on a row of the menu that is open, which the compositor takes an order to quit on."""
        row = self.d.node(f"{self.item(name)['id']}-menu-{value}")
        if row is None:
            return False
        self.press(row)
        return True

    def manage(self, step):
        self.words += [json.loads(line) for line in self.manager.tell(step, "fake-units: set") if line.startswith("{")]

    def serve(self, seconds, until=lambda: False):
        """What the service manager would do with each word it is told, for so long at most. The words told
        meanwhile, as (word, start)."""
        first, end = self.done, time.monotonic() + seconds
        while time.monotonic() < end:
            self.manage({"quietly": []})
            for word in self.words[self.done:]:
                self.done += 1
                app = next(app for app in self.apps if app.start == word["start"])
                if word["called"] == "Kill" or not app.ignores_stop:
                    app.end()
                    self.manage({"removed": app.unit})
            if until():
                break
            time.sleep(0.05)
        return [(word["called"], word["start"]) for word in self.words[first:self.done]]

    def window(self, id):
        """A window of that app, once the desktop has heard of it (the dock shows it)."""
        ask_ok(self.d.ctl, {"cmd": "test_units", "entries": os.path.join(self.d.flatpaks["persons"], "exports", "share", "applications"),
                            "group": f"{SLICE}/app-{id}-1.scope"})
        window = Window(self.d, id)
        self.windows.append(window)
        return window, bool(wait_for(lambda: (self.d.node(f"dock-{id}") or {}).get("description") == "Running", 8, 0.05))

    def keep(self, name):
        folder = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "app-icons")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, f"{name}.png"), "wb") as f:
            f.write(ask(self.d.ctl, {"cmd": "picture"})["png"])

    def stop(self):
        for window in self.windows:
            window.close()
        self.d.stop("app-icons")
        for process in (*self.apps, self.manager):
            process.end()
        os.kill(self.bus, signal.SIGTERM)


def icons():
    b = Bar()
    try:
        clock = lambda: (b.d.node("menu-bar-clock") or {}).get("bounds")
        # (It is a button once the Control Center has room, and its box is larger then.)
        there = wait_for(lambda: (b.d.node("menu-bar-clock") or {}).get("label") == "Controls and Notifications" and clock(), 40, 0.05)
        chat = b.app(CHAT)
        check("app-icons.none-of-an-app-with-none", bool(there) and b.items() == [], {"clock": there, "items": b.items()})

        b.icon(chat)
        shown = b.shows("Chat")
        item = b.item("Chat") or {"bounds": [0, 0, 0, 0]}
        x, y, w, h = item["bounds"]
        middle = lambda: pixel(b.d.picture(), round(x + w / 2), round(y + h / 2))
        is_drawn = bool(wait_for(lambda: near(middle(), GREEN, 12), 5, 0.1))
        now = clock() or [0, 0, 0, 0]
        has_stayed = now == there
        check("app-icons.shown", shown and is_drawn and has_stayed and x + w <= now[0],
              {"item": item, "its_middle": middle(), "clock_before": there, "clock": now})
        b.keep("one")

        sync = b.app(SYNC)
        b.icon(sync, Title="Files")
        check("app-icons.named-by-its-sandbox", b.shows("Chat", "Sync"), {"items": [i.get("label") for i in b.items()]})

        # The icon registered after each is there last: by then the bar has heard of those before it.
        outside = b.icon(b.app("org.example.Outside", sandboxed=False))
        b.icon(sync, path="/quiet", Status="Passive")
        b.icon(sync, path="/last")
        check("app-icons.none-outside-a-sandbox", b.shows("Chat", "Sync", "Sync") and any("refused" in line for line in outside),
              {"answered": outside, "items": [i.get("label") for i in b.items()]})
        b.icon(sync, path="/quiet", Status="Active")
        came = b.shows("Chat", "Sync", "Sync", "Sync")
        check("app-icons.passive-is-not-drawn", came, {"items_once_it_is_active": [i.get("label") for i in b.items()]})

        rows, said = b.menu("Chat")
        b.keep("menu")
        check("app-icons.menu", list(rows) == ["open", "quit"] and '"Chat"' in said, {"rows": list(rows), "menu": said[:600]})
        b.close_menu("Chat")

        # The app's own menu.
        without, _, _ = b.opens("Chat")
        b.close_menu("Chat")
        heard = lambda: [line for line in chat.tell({}, "set") if not line.startswith("GetLayout")]
        own = [{"id": 1, "label": "New Message"}, {"id": 2, "label": "Muted", "toggle-type": "checkmark", "toggle-state": 1}, {"id": 3, "type": "separator"},
               {"id": 4, "label": "Status", "children": [{"id": 5, "label": "Away"}]}, {"id": 6, "label": "Quit"}]
        # (Its icon goes and comes, so that the item is a new one, of an app that has a menu.)
        chat.tell({"icon": "/a", "says": None}, "set")
        chat.tell({"signal": "NewTitle", "icon": "/a"}, "set")
        went = b.shows("Sync", "Sync", "Sync")
        chat.tell({"menuAt": "/menu", "menu": own}, "set")
        b.icon(chat, Menu={"path": "/menu"})
        b.shows("Chat", "Sync", "Sync", "Sync")
        time.sleep(1)
        before = heard()
        b.opens("Chat")
        ALL = ["open", "row:1", "row:2", "row:4", "row:6"]
        LATE = ["open", "quit", *ALL[1:]]
        came = wait_for(lambda: b.all_rows("Chat") == ALL, 5, 0.05)
        said = json.dumps(b.d.node(f"{b.item('Chat')['id']}-menu"), ensure_ascii=False)
        b.keep("own-rows")
        check("app-icons.the-apps-own-rows-are-under-ours", went and before == [] and bool(came) and all(word in said for word in ("New Message", "Muted", "Status")),
              {"asked_before": before, "rows": b.all_rows("Chat"), "menu": said[:600]})
        heard()
        picked = b.pick("Chat", "row:1")
        after = []
        wait_for(lambda: after.extend(heard()) or "Event 0 closed" in after, 5, 0.05)
        # (The token is a secret for a while: only that there was one is said.)
        after = [line if line.startswith("Event") else re.sub(r" \S+$", " …", line) for line in after]
        check("app-icons.a-row-pressed-is-told-once", picked and after == ["token /a …", "Event 1 clicked", "Event 0 closed"] and b.d.node(f"{b.item('Chat')['id']}-menu") is None,
              {"picked": picked, "told": after})

        front = Window(b.d, "org.example.Front")
        b.windows.append(front)
        focused = lambda: [w["id"] for w in ask(b.d.ctl, {"cmd": "windows"})["windows"] if w["focused"]]
        had = wait_for(focused, 5, 0.05)
        b.menu("Chat")
        picked, after = b.pick("Chat", "row:2"), []
        wait_for(lambda: after.extend(heard()) or "Event 0 closed" in after, 5, 0.05)
        # (An app that opens is waited for longer than this.)
        began = time.monotonic()
        kept = wait_for(lambda: focused() == had, 2, 0.02)
        check("app-icons.a-row-leaves-the-keyboard-where-it-was", picked and "Event 2 clicked" in after and bool(had) and bool(kept),
              {"had": had, "has": focused(), "ms": round((time.monotonic() - began) * 1000)})
        front.close()
        b.windows.remove(front)

        chat.tell({"menuAt": "/menu", "slow": 30}, "set")
        # (On a busy machine it may take longer than the bar waits, and is late then: it is tried again.)
        tried = []
        while len(tried) < 5 and not any(seen == ALL for _, seen in tried):
            quick, seen, _ = b.opens("Chat")
            b.close_menu("Chat")
            tried.append((round(quick * 1000), seen))
        check("app-icons.a-menu-is-not-seen-to-grow", tried[-1][1] == ALL, {"ms_and_first_seen_with": tried, "ms_with_no_menu": round(without * 1000)})

        def opens_late(slow, rows, picture):
            """The menu opened while the app takes so long, until these rows are there."""
            chat.tell({"menuAt": "/menu", "slow": slow}, "set")
            took, seen, before = b.opens("Chat")
            came = wait_for(lambda: b.all_rows("Chat") == rows, 5, 0.05)
            whole, after, then = b.whole_after("Chat"), b.places("Chat"), b.all_rows("Chat")
            b.keep(picture)
            b.close_menu("Chat")
            return seen == ["open", "quit"] and bool(came) and before == after and whole is not None, {
                "first_seen_with": seen, "then": then, "ms": round(took * 1000), "places": [before, after], "ms_until_it_is_drawn_whole": whole}
        check("app-icons.one-that-is-late-moves-nothing", *opens_late(300, LATE, "late"))
        check("app-icons.one-that-does-not-answer", *opens_late(60_000, ["open", "quit", "silent"], "not-answering"))
        b.opens("Chat")
        then = b.all_rows("Chat")
        b.keep("silent-again")
        b.close_menu("Chat")
        check("app-icons.the-next-opening-of-a-silent-one-has-force-quit", then[:2] == ["open", "quitByForce"], {"rows": then})

        chat.tell({"menuAt": "/menu", "slow": 0}, "set")
        b.menu("Chat")
        wait_for(lambda: b.all_rows("Chat") == ALL, 5, 0.05)
        first_rows, picked = b.all_rows("Chat"), b.pick("Chat", "row:6")
        # (The stand-in hears the press and goes on.)
        time.sleep(5.5)
        b.menu("Chat")
        wait_for(lambda: "quitByForce" in b.all_rows("Chat"), 2, 0.05)
        then = b.all_rows("Chat")
        b.keep("own-quit-did-nothing")
        forced, words = b.pick("Chat", "quitByForce"), b.serve(8, lambda: b.item("Chat") is None)
        check("app-icons.a-quit-of-its-own-that-does-nothing", picked and first_rows == ALL and then[:2] == ["open", "quitByForce"] and forced
              and words == [("Stop", chat.start)], {"first": first_rows, "then": then, "told": words})
        # (The rest is of one with no menu of its own.)
        chat = b.app(CHAT)
        b.icon(chat)
        b.shows("Chat", "Sync", "Sync", "Sync")

        first = min(b.items(), key=lambda i: i["bounds"][0])
        is_open = lambda: [id for id in ("menu-bar-system", first["id"]) if b.d.node(f"{id}-menu") is not None]
        b.press(first)
        went = [wait_for(lambda: is_open() == [first["id"]], 5, 0.05)]
        for code, to in ((LEFT, "menu-bar-system"), (RIGHT, first["id"])):
            b.d.key(code)
            went.append(wait_for(lambda: is_open() == [to], 5, 0.05))
        check("app-icons.arrows", all(went), {"went": [bool(w) for w in went], "open": is_open()})
        b.d.key(ESC)
        wait_for(lambda: is_open() == [], 5, 0.05)

        b.manage({"refuses": "Stop"})
        b.menu("Chat")
        picked = b.pick("Chat", "quit")
        # (What a menu says is as it was first drawn: it is opened again until the answer is there.)
        def says_it():
            rows, said = b.menu("Chat")
            if "Chat could not quit" in said:
                return list(rows), said
            b.close_menu("Chat")
        rows, said = wait_for(says_it, 8, 0.05) or ([], "")
        b.keep("could-not-quit")
        b.close_menu("Chat")
        _, then = b.menu("Chat")
        b.close_menu("Chat")
        check("app-icons.says-that-it-could-not-quit", picked and rows == ["open", "quitByForce"], {"rows": rows, "menu": said[:600]})
        check("app-icons.and-says-so-once", "Chat" in then and "could not quit" not in then, {"menu": then[:600]})
        b.manage({"refuses": None})

        # Between the menu and the press a window comes.
        chat = b.anew(chat)
        rows, _ = b.menu("Chat")
        window, is_heard = b.window(CHAT)
        still = list(rows), list(b.rows("Chat"))
        closes = lambda: int(window.say("pings").split()[3])
        picked = b.press_row("Chat", "quit")
        asked = bool(wait_for(lambda: closes() == 1, 5, 0.05))
        words = b.serve(1)
        check("app-icons.quit-asks-a-window-that-came-to-close", is_heard and picked and asked and words == [] and still[0] == still[1] == ["open", "quit"]
              and b.item("Chat") is not None, {"is_heard": is_heard, "picked": picked, "closes": closes(), "told": words, "rows_before_and_after": still})
        # (The test client only counts that it was asked, and stays.)
        time.sleep(4.5)
        rows, _ = b.menu("Chat")
        b.keep("force-quit")
        named = {value: row.get("label") for value, row in rows.items()}
        picked, words = b.pick("Chat", "quitByForce"), b.serve(8, lambda: b.item("Chat") is None)
        check("app-icons.one-that-stays-has-force-quit", named == {"open": "Open", "quitByForce": "Force Quit"} and picked
              and words == [("Stop", chat.start)] and b.shows("Sync", "Sync", "Sync"),
              {"rows": named, "told": words, "items": [i.get("label") for i in b.items()]})
        window.close()
        b.windows.remove(window)
        wait_for(lambda: all(w.get("app_id") != CHAT for w in ask(b.d.ctl, {"cmd": "windows"})["windows"]), 5, 0.05)

        # Quit with a window: what the app then does with it. The window is the test client's, whose "extra" one
        # is the question of an app that asks, and whose "close" is its window gone with the app running on.
        def quit_with_a_window(declines=False):
            app = b.app(CHAT, declines=declines)
            b.icon(app)
            b.shows("Chat", "Sync", "Sync", "Sync")
            window, is_heard = b.window(CHAT)
            b.menu("Chat")
            asked = b.press_row("Chat", "quit") and bool(wait_for(lambda: int(window.say("pings").split()[3]) == 1, 5, 0.05))
            return app, window, is_heard and asked

        def rows_now():
            rows, _ = b.menu("Chat")
            b.close_menu("Chat")
            return list(rows)

        def gone(app, window):
            app.end()
            b.manage({"removed": app.unit})
            window.close()
            b.windows.remove(window)
            wait_for(lambda: all(w.get("app_id") != CHAT for w in ask(b.d.ctl, {"cmd": "windows"})["windows"]), 5, 0.05)
            b.shows("Sync", "Sync", "Sync")

        app, window, asked = quit_with_a_window()
        question = window.say(f"extra 1 200 120 aa3333 child app={CHAT}")
        time.sleep(1.5)
        window.say("extra-gone")
        time.sleep(6.5)
        rows = rows_now()
        window.say("close")
        words = b.serve(7)
        check("app-icons.a-question-said-no-to-keeps-quit", asked and question == "extras 1" and rows == ["open", "quit"] and words == []
              and app.p.poll() is None, {"asked": asked, "question": question, "rows": rows, "told": words, "ended_with": app.p.poll()})
        gone(app, window)

        app, window, asked = quit_with_a_window()
        window.say("close")
        began = time.monotonic()
        ended = wait_for(lambda: app.p.poll() is not None, 12, 0.05)
        took, words = time.monotonic() - began, b.serve(1)
        check("app-icons.one-that-hides-in-its-icon-is-asked-to-end", asked and bool(ended) and app.p.returncode == -signal.SIGTERM and 4.5 < took < 9
              and words == [], {"asked": asked, "ended_with": app.p.poll(), "after_s": round(took, 1), "told": words})
        gone(app, window)

        app, window, asked = quit_with_a_window(declines=True)
        window.say("close")
        time.sleep(16)
        words = b.serve(0.5)
        is_left = app.p.poll() is None
        rows = rows_now()
        b.keep("would-not-end")
        b.menu("Chat")
        picked, stopped = b.pick("Chat", "quitByForce"), b.serve(8, lambda: b.item("Chat") is None)
        check("app-icons.one-that-will-not-end-has-force-quit", asked and is_left and words == [] and rows == ["open", "quitByForce"] and picked
              and stopped[:1] == [("Stop", app.start)], {"asked": asked, "left": is_left, "told_before": words, "rows": rows, "told": stopped})
        gone(app, window)

        # Two starts of the app, one with no icon.
        first, second = b.app(CHAT), b.app(CHAT)
        b.icon(first)
        b.shows("Chat", "Sync", "Sync", "Sync")
        wait_for(lambda: list(b.menu("Chat")[0]) == ["open", "quit"] or b.close_menu("Chat"), 8, 0.05)
        picked, words = b.pick("Chat", "quit"), b.serve(8, lambda: b.item("Chat") is None and second.p.poll() is not None)
        check("app-icons.quit-ends-every-start-of-that-app-alone", picked and sorted(words) == sorted([("Stop", first.start), ("Stop", second.start)])
              and b.shows("Sync", "Sync", "Sync") and sync.p.poll() is None,
              {"told": words, "starts": [first.start, second.start], "items": [i.get("label") for i in b.items()]})

        stubborn = b.app(CHAT)
        stubborn.ignores_stop = True
        b.icon(stubborn)
        b.shows("Chat", "Sync", "Sync", "Sync")
        b.menu("Chat")
        picked, words = b.pick("Chat", "quit"), b.serve(8, lambda: b.item("Chat") is None)
        check("app-icons.one-that-ignores-the-stop-is-killed", picked and words == [("Stop", stubborn.start), ("Kill", stubborn.start)]
              and b.shows("Sync", "Sync", "Sync"), {"told": words, "items": [i.get("label") for i in b.items()]})

        # Three of one app are there still, and two more have as many as an app may, four.
        for app in (b.app(CHAT), b.app("org.example.Third")):
            for path in ("/a", "/b", "/c", "/d"):
                b.icon(app, path=path)
        # What an icon says of itself is after its app's name, and cut short.
        b.icon(sync, path="/last", Title="Work")
        b.icon(sync, path="/quiet", Title="x" * 41)
        more = lambda: (b.d.node("menu-bar-app-rest") or {}).get("label")
        many = wait_for(lambda: more() == "3 more apps", 8, 0.05)
        names = lambda: [i.get("label") for i in b.items()]
        before = names()
        check("app-icons.eight-at-most", bool(many) and len(before) == 8 and "Sync" not in before, {"items": before, "more": more()})
        b.press(b.d.node("menu-bar-app-rest"))
        listed = lambda: [n for n in walk(b.d.node("menu-bar-app-rest-menu") or {}) if n.get("role") == "menuitem"]
        wait_for(listed, 5, 0.05)
        b.keep("eight")
        rows = listed()
        if rows:
            b.d.app.act(rows[-1]["id"], surface="menu-bar")
        came = wait_for(lambda: names()[:1] == ["Sync"], 5, 0.05)
        said = sorted(r.get("description") or "" for r in rows)
        check("app-icons.a-row-has-the-icons-own-title-too", said == ["Files", "Work", "x" * 39 + "…"], {"said": said})
        check("app-icons.one-with-no-place-is-brought-in", [r.get("label") for r in rows] == ["Sync"] * 3 and bool(came) and len(names()) == 8
              and more() == "3 more apps", {"rows": [r.get("label") for r in rows], "items": names(), "more": more()})
        b.keep("brought-in")

        # The manager's stand-in starts nothing: with none there the desktop starts the app itself.
        b.manage({"leaves": True})
        b.menu("Chat")
        picked = b.pick("Chat", "open")
        token = wait_for(lambda: os.path.exists(b.started) and open(b.started).read(), 8, 0.05)
        check("app-icons.open-starts-the-app", picked and bool(token) and token.strip() != "token=", {"picked": picked, "told": token})
    finally:
        b.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} app-icons: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    if FAKES is None:
        check("app-icons.stand-ins", False, "no kit-system-fake-status-app in target/addon or ../desktop/system/target/release")
        return len(failures)
    icons()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
