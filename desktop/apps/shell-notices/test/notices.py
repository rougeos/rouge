#!/usr/bin/env python3
"""The notices in the desktop's one program, under our compositor. The desktop's own (T1781):

- with nothing to say there is no banner surface at all;
- each notice comes when its cause happens: an app that ended by a fault (with Open Again, which
  starts it), changes that may be lost, little space and almost none, a battery about to run out;
- a banner is at the top end under the bar, as wide as the design's; a press beside it reaches the
  window under it, and the keyboard stays where it was; it leaves after its time, but a critical one;
- the desktop shows blurred behind a banner as far as it is painted, and where the compositor's blur is off the
  banner is opaque;
- what a banner showed is in the column under the tiles, reached and cleared with the keyboard;
- nothing is shown while the screen is locked, and what came meanwhile is in the column after;
- Do Not Disturb holds back all but the critical, and is still on after the program ended.

And the external disks' (T2580), from the disk service's file: a failed write, a removal and an eject that
failed after sleep, one notice a disk, and none again after the program ended.

And the apps' (T1832), given by a stand-in for the portal's receiver on its socket (`Receiver`):

- an app's is a banner with the app's name and its words, one banner an app, and a press on it opens the
  app; one of an app that is not installed is not shown; none is while the screen is locked;
- one that is to be kept nowhere is in no file; the others are there after the program ended, also of an app
  that is not the image's, whose name comes later than the image's;
- they come again after the receiver was away, and go as their app is removed;
- while a game has game mode (T1961) an app's comes with no banner, and has it as the game leaves the full screen,
  also where the desktop's program started again in between;
- a screen reader is told of the first, whose surface comes with it, and of the next.

The desktop is the launcher's check's (../desktop/apps/shell-launcher/test/launcher.py). The services are the
system helper's own stand-ins, on buses of this check's: kit-system-fake-helper, -fake-units and
-fake-power (desktop/system; taken from target/addon, or from cargo's release folder). The compositor's binary as for the painter's;
without one all of it is UNJUDGED, except on arm64 in the workflow, where a missing one is a FAIL.

    python3 ../desktop/apps/shell-notices/test/notices.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import glob, importlib.util, json, os, re, select, shutil, signal, socket, sqlite3, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from atspi import Client, said  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from shell import window  # noqa: E402
from launcher import BUNDLE, OPAQUE, Desktop, ask_ok  # noqa: E402
sys.path.insert(0, os.path.join(KIT, "..", "desktop", "apps", "shell-menubar", "test"))
from menubar import settings_stand_in  # noqa: E402

# Where the workflow's build job puts the stand-ins, beside the native module; else a checkout's own build.
FAKES = next((folder for folder in (os.path.join(KIT, "target", "addon"), os.path.join(KIT, "..", "desktop", "system", "target", "release"))
              if os.access(os.path.join(folder, "kit-system-fake-helper"), os.X_OK)), os.path.join(KIT, "..", "desktop", "system", "target", "release"))
SCREEN_WIDTH, BAR_HEIGHT, COLUMN, SURFACE, CARD = 1200, 28, 392, 384, 360
ESC, TAB, DOWN, DELETE, KEY_A, KEY_B = 1, 15, 108, 111, 30, 48
FILES, CHAT, MAIL, GAME = "org.example.Files", "org.example.Chat", "org.example.Mail", "org.example.Chess"
PROBE = next((path for path in (os.path.join(os.path.dirname(COMPOSITOR), *inside, "probe-client") for inside in ((), ("examples",))) if os.path.exists(path)), None)
START = "0123456789abcdef0123456789abcdef"


def walk(node):
    yield node
    for child in node.get("children") or []:
        yield from walk(child)


class Receiver:
    """In the place of rouge-portal-notices: gives what the check puts in, as that program does
    (desktop/portal/docs/notifications.md, section 2), until it is said to be stored."""

    def __init__(self, path):
        self.path, self.runs, self.change = path, 0, threading.Condition()
        os.makedirs(os.path.dirname(path), mode=0o700)
        self.start()

    def start(self):
        self.runs, self.number, self.held, self.asked = self.runs + 1, 0, [], []
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(self.path)
        self.listener.listen(8)
        threading.Thread(target=self.accept, args=(self.listener, f"run {self.runs}"), daemon=True).start()

    def end(self):
        """Nobody answers any more; the socket's file stays, as systemd's does."""
        self.listener.shutdown(socket.SHUT_RDWR)
        self.listener.close()
        with self.change:
            self.held = None
            self.change.notify_all()

    def begin_again(self):
        os.unlink(self.path)
        self.start()

    def accept(self, listener, run):
        while True:
            try:
                caller, _ = listener.accept()
            except OSError:
                return
            threading.Thread(target=self.answer, args=(caller, run), daemon=True).start()

    def answer(self, caller, run):
        with caller:
            said = b""
            while not said.endswith(b"\0"):
                piece = caller.recv(4096)
                if not piece:
                    return
                said += piece
            call = json.loads(said[:-1])
            self.asked.append(call["parameters"])
            stored = call["parameters"].get("stored", 0) if call["parameters"].get("run") == run else 0
            with self.change:
                if self.held:
                    self.held = [entry for entry in self.held if entry["number"] > stored]
                    self.change.notify_all()
                while self.held == []:
                    self.change.wait(0.05)
                    # The caller has gone: what comes is for the next one.
                    if select.select([caller], [], [], 0)[0]:
                        return
                if self.held is None:
                    return
                entries = self.held[:20]
            caller.sendall(json.dumps({"parameters": {"run": run, "entries": entries}}).encode() + b"\0")

    def put(self, app, id, **notice):
        with self.change:
            self.number += 1
            self.held.append({"number": self.number, "app": app, "id": id, **notice})
            self.change.notify_all()

    def send(self, app, id, title, body="", is_transient=False, is_quiet=False):
        self.put(app, id, notice={"title": title, "body": body, "posted": int(time.time() * 1000), "is_transient": is_transient, "is_quiet": is_quiet})

    def is_stored(self, timeout=5):
        """Whether all of it was said to be stored."""
        with self.change:
            return self.change.wait_for(lambda: self.held == [], timeout)


class Notices:
    """The desktop with its services' stand-ins, and what makes each thing happen."""

    def __init__(self, is_read=False):
        """`is_read`: a screen reader is there before the desktop is."""
        self.stand = tempfile.mkdtemp(prefix="t1781-", dir="/tmp")
        for name in ("units", "space", "notices"):
            os.mkdir(os.path.join(self.stand, name))
        self.buses = []
        session, system = self.bus("session"), self.bus("system")
        self.session = session
        if is_read:
            subprocess.run(["gdbus", "call", "--address", session, "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus", "--method",
                            "org.freedesktop.DBus.Properties.Set", "org.a11y.Status", "IsEnabled", "<true>"], capture_output=True, text=True, check=True, timeout=10)
        self.fakes = {
            "units": self.fake("kit-system-fake-units", session, "fake-units: ready"),
            "power": self.fake("kit-system-fake-power", system, "fake-power: ready"),
        }
        self.power(Percentage=60, State=2, WarningLevel=1)
        self.space(free=50_000_000_000)
        env = {
            "DBUS_SESSION_BUS_ADDRESS": session, "DBUS_SYSTEM_BUS_ADDRESS": system,
            "KIT_SYSTEM_HELPER": os.path.join(FAKES, "kit-system-fake-helper"),
            "KIT_FAKE_UNITS": os.path.join(self.stand, "units"), "KIT_FAKE_SPACE": os.path.join(self.stand, "space"),
            "KIT_FAKE_SPACE_OWNER": str(os.getuid()), "KIT_FAKE_NOTICES": os.path.join(self.stand, "notices"),
            # The disk service is its file alone: nothing here asks anything of it.
            "ROUGE_DISKS_FILE": os.path.join(self.stand, "disks.json"), "ROUGE_DISKS_SOCKET": os.path.join(self.stand, "disks.sock"),
        }
        self.written = 0
        self.disks()
        self.files_command = None

        def prepare(desktop):
            # For a press that asks Settings for a page (`settings_env` of the menu bar's checks).
            env["KIT_TEST_IMAGE_UNITS"] = desktop.at("image", "units")
            env["KIT_TEST_OWNER_UNCHECKED"] = "1"
            command, self.started_files = desktop.marks(FILES)
            # In the image's folder, where the desktop has it already and which comes before the person's.
            desktop.install(FILES, "Files", command=command, image=True)
            # Two apps of the person's own, as Flatpak installs them: the list of apps has them later than the image's.
            command, self.started_chat = desktop.marks(CHAT)
            desktop.install_flatpak("persons", CHAT, "Chat", command)
            self.mail = desktop.install_flatpak("persons", MAIL, "Mail", "/bin/true")
            entry = desktop.install_flatpak("persons", GAME, "Chess", "/bin/true")
            with open(entry, "a") as f:
                f.write("Categories=Game;BoardGame;\n")
            with open(os.path.join(os.path.dirname(os.path.realpath(entry)), *[".."] * 3, "metadata"), "w") as f:
                f.write(f"[Application]\nname={GAME}\n")
            self.receiver = Receiver(desktop.at("rouge-portal", "notices"))

        self.put("notices", {"last_changes_lost": False})
        self.d = Desktop(BUNDLE, env, prepare=prepare, compositor_env={"DBUS_SESSION_BUS_ADDRESS": session})
        self.opened = []

    def bus(self, name):
        address = f"unix:path={os.path.join(self.stand, name)}"
        # What a bus starts has its files and its settings here: an accessibility bus of its own would else take
        # the place of the test session's, and take the file with it as it ends.
        daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={address}"],
                                env=dict(os.environ, XDG_RUNTIME_DIR=self.stand, GSETTINGS_BACKEND="memory"), capture_output=True, text=True, check=True)
        self.buses.append(int(daemon.stdout.split()[0]))
        return address

    def fake(self, program, address, ready):
        p = subprocess.Popen([os.path.join(FAKES, program)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                             env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, DBUS_SYSTEM_BUS_ADDRESS=address))
        assert p.stdout.readline().strip() == ready, program
        return p

    def tell(self, name, line, answer):
        p = self.fakes[name]
        p.stdin.write(json.dumps(line) + "\n")
        p.stdin.flush()
        while (said := p.stdout.readline().strip()) != answer:
            assert said, f"the stand-in {name} ended"

    def power(self, **display):
        """What the power service says of the machine as a whole (UPower's display device)."""
        self.tell("power", {"display": display}, "fake-power: set")

    def put(self, folder, what):
        path = os.path.join(self.stand, folder, f"{os.getuid()}.json")
        with open(path + ".new", "w") as f:
            json.dump(what, f)
        os.rename(path + ".new", path)

    def disks(self, attached=(), ejected=(), vanished=()):
        """The disk service's file."""
        self.written += 1
        path = os.path.join(self.stand, "disks.json")
        with open(path + ".new", "w") as f:
            json.dump({"version": 1, "written": self.written, "disks": list(attached), "ejected": list(ejected), "vanished": list(vanished)}, f)
        os.rename(path + ".new", path)

    def disk_rows(self):
        """The disks' notices in the file, as their attachments: read from a copy."""
        copy = tempfile.mkdtemp(prefix="copy-", dir=self.stand)
        for path in glob.glob(self.d.at("home", "config", "cache", "desktop", "notices.db*")):
            shutil.copy(path, copy)
        file = sqlite3.connect(os.path.join(copy, "notices.db"))
        try:
            return sorted(key for key, in file.execute("SELECT appKey FROM notices WHERE kind = 'disk'"))
        finally:
            file.close()

    def disk_says(self, words, timeout=8):
        """The banner of a disk that has these words, once it is there."""
        return next(iter(wait_for(lambda: [b for b in self.banners("disk") if words in json.dumps(b, ensure_ascii=False)], timeout, 0.05) or []), None)

    def space(self, free):
        self.put("space", {"version": 1, "serial": 1, "taken": int(time.clock_gettime(time.CLOCK_BOOTTIME)), "view": "own",
                           "capacity": 100_000_000_000, "used": 1, "free": free, "shared": 0, "others": 0, "system": 0, "kept": 0})

    def quits(self, app, start):
        """The app runs, and ends by a fault."""
        unit = f"app-{app}@1.service"
        for active, sub, job, result, code, status in (("activating", "start", 7, "success", 0, 0),
                                                       ("active", "running", 0, "success", 0, 0),
                                                       ("failed", "failed", 0, "core-dump", 3, 11)):
            self.tell("units", {"unit": unit, "active": active, "sub": sub, "start": start, "job": job,
                                "result": result, "code": code, "status": status}, "fake-units: set")

    def nodes(self, pattern):
        """The tree's nodes whose whole id matches, in the tree's order."""
        return [n for n in walk(self.d.tree()) if re.fullmatch(pattern, str(n.get("id") or ""))]

    def banners(self, kind=r"\w+"):
        return self.nodes(rf"banner-{kind}-\d+")

    def listed(self, kind=r"\w+"):
        return self.nodes(rf"column-{kind}-\d+")

    def comes(self, kind, timeout=8):
        return next(iter(wait_for(lambda: self.banners(kind), timeout, 0.05) or []), None)

    def says(self, words, timeout=8):
        """The banner of an app's that has these words, once it is there."""
        return next(iter(wait_for(lambda: [b for b in self.banners("app") if words in json.dumps(b, ensure_ascii=False)], timeout, 0.05) or []), None)

    def kept(self):
        """The apps' notices in the file, as "app id" with the title: read from a copy."""
        copy = tempfile.mkdtemp(prefix="copy-", dir=self.stand)
        for path in glob.glob(self.d.at("home", "config", "cache", "desktop", "notices.db*")):
            shutil.copy(path, copy)
        file = sqlite3.connect(os.path.join(copy, "notices.db"))
        try:
            return {f"{app} {key}": title for app, key, title in file.execute("SELECT app, appKey, title FROM notices WHERE kind IS NULL")}
        finally:
            file.close()

    def aside(self):
        """The pointer away from the banners, whose time does not pass under it."""
        ask_ok(self.d.ctl, {"cmd": "test_motion", "x": 100, "y": 700})

    def has_surface(self):
        return bool(self.nodes("banners"))

    def card_on_screen(self, node):
        """The card's rect on the screen: its surface is at the screen's end, under the bar."""
        x, y, w, h = node["bounds"]
        return round(SCREEN_WIDTH - SURFACE + x), round(BAR_HEIGHT + y), round(w), round(h)

    def click(self, x, y):
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": x, "y": y})

    def press(self, node, surface):
        x, y, w, h = node["bounds"]
        self.click(round(SCREEN_WIDTH - surface + x + w / 2), round(BAR_HEIGHT + y + h / 2))

    def press_clock(self):
        x, y, w, h = self.d.node("menu-bar-clock")["bounds"]
        self.click(round(x + w / 2), round(y + h / 2))

    def open_column(self):
        self.press_clock()
        return bool(wait_for(lambda: self.d.node("control-center-notices"), 5, 0.05)) and not time.sleep(0.6)

    def close_column(self):
        self.d.key(ESC)
        return bool(wait_for(lambda: self.d.node("control-center") is None, 5, 0.05)) and not time.sleep(0.6)

    def focused_id(self):
        """The id of the column's element that has the focus. (The bar's clock keeps its own mark.)"""
        return next((n.get("id") for n in walk(self.d.tree())
                     if "focused" in (n.get("states") or []) and str(n.get("id") or "").startswith(("control-center", "column-"))), None)

    def keep(self, name):
        """A picture of the screen, where the job or the run collects files."""
        folder = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "notices")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, f"{name}.png"), "wb") as f:
            f.write(ask(self.d.ctl, {"cmd": "picture"})["png"])

    def windows(self):
        return [w for w in ask(self.d.ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def title_bar_twice(self, x):
        """A double press at `x` on the window's title bar, which maximizes it or restores it; whether
        it did."""
        first = self.windows()[0]
        was = first["maximized"]
        for y in (first["y"] + 10, first["y"] - 10):
            for _ in range(2):
                self.click(x, y)
            if wait_for(lambda: self.windows()[0]["maximized"] != was, 1.5):
                return True
        return False

    def field(self):
        """The window's text field."""
        return next((node for node in walk(self.opened[0].inspect.tree()) if node.get("id") == "sh-field"), {})

    def stop(self):
        for w in self.opened:
            w.stop()
        self.d.stop("notices")
        for p in self.fakes.values():
            p.kill()
        for pid in self.buses:
            os.kill(pid, signal.SIGTERM)
        shutil.rmtree(self.stand, ignore_errors=True)


def storage_press(n):
    """A press on the notice of little space: it asks Settings for Storage and the notice goes, where
    Settings has the page (BUILT_SETTINGS_PAGES); until then the notice is no button."""
    with open(os.path.join(KIT, "packages", "apps", "src", "settingsLink.ts")) as f:
        is_built = '"storage"' in re.search(r"BUILT_SETTINGS_PAGES = \[([^\]]*)\]", f.read()).group(1)
    was = os.environ.get("DBUS_SESSION_BUS_ADDRESS")
    os.environ["DBUS_SESSION_BUS_ADDRESS"] = n.session
    try:
        with settings_stand_in(n.d.at("image")) as heard:
            time.sleep(2)
            card = n.banners("spaceLow")[0]
            n.press(card, SURFACE)
            wait_for(heard, 5 if is_built else 2)
            is_gone = bool(wait_for(lambda: not n.banners("spaceLow"), 5 if is_built else 1))
            check("notices.little-space-opens-storage", heard() == (["rouge-settings:storage"] if is_built else []) and is_gone == is_built,
                  {"built": is_built, "asked": heard(), "gone": is_gone})
    finally:
        os.environ.pop("DBUS_SESSION_BUS_ADDRESS") if was is None else os.environ.update(DBUS_SESSION_BUS_ADDRESS=was)
        n.aside()


def checks(n):
    d = n.d
    ready = bool(wait_for(lambda: d.node("menu-bar-clock"), 30))
    # A maximized window under where the banners come, with the keyboard.
    n.opened.append(window(d.ours))
    wait_for(lambda: n.windows(), 10)
    is_maximized = n.title_bar_twice(n.windows()[0]["width"] // 2 + n.windows()[0]["x"])
    time.sleep(2)
    check("notices.no-surface-at-rest", ready and is_maximized and not n.has_surface() and not n.banners(),
          {"ready": ready, "windows": n.windows(), "surface": n.has_surface()})
    if not (ready and is_maximized):
        return
    had = d.focused()
    # Something typed in the window's field before there is a banner, and more while one stands.
    window_at = n.windows()[0]
    x, y, w, h = n.field()["bounds"]
    n.click(round(window_at["x"] + x + w / 2), round(window_at["y"] + y + h / 2))
    time.sleep(0.3)
    d.key(KEY_A)
    typed_before = wait_for(lambda: n.field().get("value") == "a", 3)

    n.quits(FILES, START)
    banner = n.comes("appQuit")
    time.sleep(0.6)
    rect = banner and n.card_on_screen(n.banners("appQuit")[0])
    check("notices.an-app-that-quit", bool(banner) and "Files quit unexpectedly" in json.dumps(banner),
          {"banner": banner})
    check("notices.the-banners-place", bool(rect) and rect[0] + rect[2] == SCREEN_WIDTH - 8 and rect[1] == BAR_HEIGHT + 8 and rect[2] == CARD,
          {"rect": rect})
    d.key(KEY_B)
    typed = wait_for(lambda: n.field().get("value") == "ab", 3)
    check("notices.the-keyboard-stays", bool(typed_before and typed) and d.focused() == had,
          {"field": n.field().get("value"), "focused": d.focused(), "was": had})
    n.keep("banner-app-quit")

    # A double press on the window's title bar, beside the card and inside the banners' surface:
    # it reaches the window, which is no longer maximized.
    if rect:
        x = rect[0] - 6
        reached = n.title_bar_twice(x)
        check("notices.a-press-beside-reaches-the-window-under", reached and bool(n.banners("appQuit")), {"at": x, "windows": n.windows()})
    gone = wait_for(lambda: not n.banners("appQuit"), 9, 0.2)
    surface_gone = wait_for(lambda: not n.has_surface(), 3, 0.1)
    check("notices.a-banner-leaves-after-its-time-and-its-surface-with-it", bool(gone and surface_gone), {"banner": not gone, "surface": not surface_gone})

    n.space(free=4_200_000_000)
    low = n.comes("spaceLow")
    check("notices.little-space", bool(low) and "4.2 GB is left. Once it is used up, apps may not be able to save your work." in json.dumps(low), {"banner": low})
    storage_press(n)
    n.space(free=310_000_000)
    out = n.comes("spaceOut")
    check("notices.almost-no-space", bool(out) and "310 MB is left" in json.dumps(out) and bool(wait_for(lambda: not n.banners("spaceLow"), 3)), {"banner": out})
    n.power(Percentage=7, State=2, WarningLevel=4)
    battery = n.comes("battery")
    check("notices.a-battery-about-to-run-out", bool(battery) and "7% is left" in json.dumps(battery), {"banner": battery})
    time.sleep(8)
    check("notices.a-critical-banner-stays", bool(n.banners("spaceOut") and n.banners("battery")), {"banners": [b["id"] for b in n.banners()]})
    n.keep("banners-critical")
    # Behind them the desktop is blurred, as far as they are painted (T2491).
    told, seen = lambda: (d.app.call("window").get("material") or {}).get("banners") or {}, []
    x, y, w, h = n.card_on_screen(n.banners("spaceOut")[0])
    for on in (True, False, True):
        ask(d.ctl, {"cmd": "set_material", "on": on})
        wait_for(lambda: told().get("drawn") is on, 5, 0.02)
        time.sleep(0.4)
        seen.append((told(), pixel(d.picture(), x + 6, y + round(h / 2))))
    (at, tint), (_, opaque), (_, again) = seen
    check("notices.the-desktop-is-blurred-behind-a-banner", at.get("rects") == [[0, 0, 65536, 65536, 0]] and at.get("tint") == 0xD6 and tint != opaque
          and near(opaque, OPAQUE) and again == tint, {"told": at, "tint": tint, "opaque": opaque, "again": again})
    n.power(State=1, WarningLevel=1)
    check("notices.power-takes-the-battery-notice-down", bool(wait_for(lambda: not n.banners("battery"), 5)), {"banners": [b["id"] for b in n.banners()]})
    # The other has moved up, and the surface is as high as the two were until then.
    tall = lambda: next(iter(n.nodes("banners")), {}).get("bounds", [0] * 4)[3]
    d.app.idle(10, "banners")
    x, y, w, h = n.card_on_screen(n.banners("spaceOut")[0])
    is_shorter = wait_for(lambda: tall() == h + 24, 3)
    check("notices.the-surface-gets-shorter-once-one-has-left", bool(is_shorter), {"surface": tall(), "card": h})
    card = lambda: ask(d.ctl, {"cmd": "picture", "rect": [x, y, w, h]})["png"]
    n.space(free=50_000_000_000)
    is_down, leaving = bool(wait_for(lambda: not n.banners(), 5, 0.002)), []
    while n.has_surface() and len(leaving) < 1000:
        leaving.append(card())
    check("notices.room-takes-the-space-notice-down", is_down and not n.has_surface(), {"banners": [b["id"] for b in n.banners()]})

    # The last one leaves whole: where its first line is still seen, so is its last (T2495).
    time.sleep(0.3)
    bare = png_rows(card(), h)
    seen = lambda rows, row: max(abs(a - b) for a, b in zip(pixel(rows, w // 2, row), pixel(bare, w // 2, row)))
    ends = []
    for png in dict.fromkeys(leaving):
        rows = png_rows(png, h)
        ends.append((seen(rows, 6), seen(rows, h - 7)))
    check("notices.the-last-one-leaves-whole", any(top > 24 for top, _ in ends) and all(foot > top / 2 for top, foot in ends if top > 24), {"head, foot": ends, "pictures": len(leaving)})

    # From the moment it leaves, a press where it was reaches what is under it: a window's title bar.
    n.title_bar_twice(n.windows()[0]["x"] + n.windows()[0]["width"] // 2)
    under = n.windows()[0]
    n.space(free=310_000_000)
    came = n.comes("spaceOut")
    n.space(free=50_000_000_000)
    is_down = wait_for(lambda: not n.banners(), 5, 0.002)
    for _ in range(2):
        n.click(x + w // 2, under["y"] - 10)
    is_leaving = n.has_surface()
    is_reached = wait_for(lambda: n.windows()[0]["maximized"] != under["maximized"], 1.5)
    check("notices.a-press-where-one-leaves-reaches-the-window-under", bool(came and is_down) and is_leaving and under["maximized"] and bool(is_reached), {"leaving": is_leaving, "was": under, "windows": n.windows()})
    wait_for(lambda: not n.has_surface(), 5)

    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.the-clock-says-there-is-something-new", "new notifications" in said, {"clock": said})
    is_open = n.open_column()
    time.sleep(0.5)
    rows = [r["id"] for r in n.listed()]
    check("notices.the-column-has-it-after-the-banner-left", is_open and len(n.listed("appQuit")) == 1 and len(rows) == 1, {"open": is_open, "rows": rows})
    n.keep("column")
    n.close_column()
    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.seen-once-the-column-closed", "new notifications" not in said, {"clock": said})

    # Locked: it comes, is not shown, and is in the column after.
    ask_ok(d.ctl, {"cmd": "lock"})
    time.sleep(1)
    n.power(Percentage=6, State=2, WarningLevel=4)
    time.sleep(2)
    while_locked = [b["id"] for b in n.banners()]
    ask_ok(d.ctl, {"cmd": "unlock"})
    time.sleep(2)
    after = [b["id"] for b in n.banners()]
    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.nothing-shows-while-locked", not while_locked and "new notifications" in said, {"locked": while_locked, "clock": said})
    check("notices.a-critical-banner-comes-after-the-unlock", len(after) == 1 and after[0].startswith("banner-battery-"), {"after": after})
    n.open_column()
    check("notices.what-came-while-locked-is-in-the-column", len(n.listed("battery")) == 1, {"rows": [r["id"] for r in n.listed()]})

    # The keyboard: Tab to the list, arrows among the notices, Delete clears one.
    walked = []
    for _ in range(8):
        d.key(TAB)
        time.sleep(0.2)
        walked.append(n.focused_id())
        if str(walked[-1]).startswith("column-"):
            break
    d.key(DOWN)
    time.sleep(0.2)
    moved = n.focused_id()
    check("notices.the-keyboard-reaches-them", str(walked[-1] if walked else "").startswith("column-") and str(moved).startswith("column-") and moved != walked[-1],
          {"walked": walked, "then": moved})
    was = len(n.listed())
    d.key(DELETE)
    time.sleep(1)
    check("notices.delete-clears-one", len(n.listed()) == was - 1, {"was": was, "rows": [r["id"] for r in n.listed()]})
    check("notices.escape-still-closes-the-column", n.close_column(), {"focused": n.focused_id()})

    # Do Not Disturb, and the program ended.
    n.power(State=1, WarningLevel=1)
    n.open_column()
    tile = d.node("control-center-do-not-disturb")
    if tile:
        n.press(tile, COLUMN)
    time.sleep(1)
    n.close_column()
    n.space(free=4_200_000_000)
    time.sleep(2)
    held = not n.banners() and not n.has_surface()
    n.space(free=310_000_000)
    critical = n.comes("spaceOut")
    check("notices.do-not-disturb-holds-back-all-but-the-critical", bool(tile) and held and bool(critical), {"held": held, "critical": critical and critical["id"]})

    n.open_column()
    before = sorted(r["id"] for r in n.listed())
    n.close_column()
    pid = d.pid()
    os.kill(pid, signal.SIGKILL)
    restarted = wait_for(lambda: d.pid() != pid and d.node("menu-bar-clock"), 30, 0.2)
    time.sleep(2)
    # Do Not Disturb holds a banner back here, so a notice told again shows as one not seen.
    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.a-program-started-again-tells-nothing-twice", bool(restarted) and not n.banners() and "new notifications" not in said,
          {"restarted": bool(restarted), "banners": [b["id"] for b in n.banners()], "clock": said})
    n.open_column()
    after = sorted(r["id"] for r in n.listed())
    check("notices.the-rows-hold", after == before and len(after) > 0, {"before": before, "after": after})
    state = json.dumps(d.node("control-center-do-not-disturb"))
    tile = d.node("control-center-do-not-disturb") or {}
    # The pressed state says that it is on: the name does not say it again.
    check("notices.do-not-disturb-holds", tile.get("label") == "Do Not Disturb" and "checked" in tile.get("states", []), {"tile": state})

    # Open Again starts the app, and its notice goes.
    n.close_column()
    n.quits(FILES, START[::-1])
    time.sleep(1)
    n.open_column()
    # The test's manager starts nothing, so it leaves the bus: the app is then started by the desktop's
    # own process, as where a system has no user manager.
    n.tell("units", {"leaves": True}, "fake-units: set")
    card = next(iter(n.listed("appQuit")), None)
    if card:
        x, y, w, h = card["bounds"]
        ask_ok(d.ctl, {"cmd": "test_motion", "x": round(SCREEN_WIDTH - COLUMN + x + w / 2), "y": round(BAR_HEIGHT + y + h / 2)})
    action = next(iter(wait_for(lambda: n.nodes(r"column-appQuit-\d+-action-open"), 3, 0.05) or []), None)
    if action:
        n.press(action, COLUMN)
    started = wait_for(lambda: os.path.exists(n.started_files), 8)
    closed = wait_for(lambda: d.node("control-center") is None, 5)
    time.sleep(1)
    gone = closed and n.open_column() and not n.listed("appQuit")
    n.close_column()
    check("notices.open-again-starts-the-app", bool(action and "Open Again" in json.dumps(action) and started and gone),
          {"action": action, "started": bool(started), "closed": bool(closed), "gone": bool(gone),
           "said": [line for line in d.text().splitlines() if "[notices]" in line or "was not started" in line][-4:]})

    # What is said at a session's start.
    n.put("notices", {"last_changes_lost": True})
    pid = d.pid()
    os.kill(pid, signal.SIGKILL)
    wait_for(lambda: d.pid() != pid and d.node("menu-bar-clock"), 30, 0.2)
    lost = n.comes("changesLost")
    check("notices.changes-may-be-lost", bool(lost) and "Recent changes may be missing" in json.dumps(lost), {"banner": lost})

    log = d.text()
    check("notices.no-words-of-a-notice-in-the-log", not any(word in log for word in ("quit unexpectedly", "is left", "may be missing")), {"log": len(log)})


def checks_of_apps(n):
    """The apps' notices, after the desktop's own checks: Do Not Disturb is on, and notices of the desktop's
    are in the column."""
    d, r = n.d, n.receiver
    n.open_column()
    for id in ("control-center-do-not-disturb", "control-center-notices-clear-all"):
        node = d.node(id)
        if node:
            n.press(node, COLUMN)
        time.sleep(0.5)
    n.close_column()
    n.aside()
    had = d.focused()
    is_empty = not n.banners()

    r.send(CHAT, "1", "Mia", "Lunch?\nAt noon")
    first = n.says("Lunch?")
    text = json.dumps(first)
    check("notices.an-apps-has-its-name-and-its-words", is_empty and bool(first) and "Chat" in text and "Mia" in text, {"was empty": is_empty, "banner": first})
    check("notices.an-apps-leaves-the-keyboard-where-it-was", d.focused() == had, {"focused": d.focused(), "was": had})
    r.send(CHAT, "2", "Ben", "Are you there?")
    second = n.says("Are you there?")
    alone = wait_for(lambda: len(n.banners()) == 1, 3)
    check("notices.an-app-has-one-banner", bool(second and alone) and n.kept() == {f"{CHAT} 1": "Mia", f"{CHAT} 2": "Ben"}, {"banners": n.banners(), "kept": n.kept()})

    # A press on it starts the app (the test's manager has left the bus), and its notice goes; the other stays.
    time.sleep(0.6)
    if second:
        n.press(n.banners("app")[0], SURFACE)
    started = wait_for(lambda: os.path.exists(n.started_chat), 8)
    gone = wait_for(lambda: not n.banners() and list(n.kept()) == [f"{CHAT} 1"], 5)
    n.aside()
    check("notices.a-press-opens-the-app", bool(second and started and gone), {"started": bool(started), "banners": n.banners(), "kept": n.kept()})

    r.send("org.example.Gone", "1", "Nobody")
    r.send(MAIL, "1", "Three new messages")
    mail = n.says("Three new messages")
    check("notices.one-of-an-app-that-is-not-installed-is-not-shown",
          bool(mail) and r.is_stored() and "Nobody" not in json.dumps(n.banners()) and set(n.kept()) == {f"{CHAT} 1", f"{MAIL} 1"}, {"kept": n.kept()})
    # Its words turned around, no text at all, and no title: for the eye, in a picture.
    r.send(CHAT, "3", "\u05e9\u05dc\u05d5\u05dd, Mia!", "\u05d0\u05e0\u05d9 \u05d1-10:30 (Room 4)")
    r.send(FILES, "1", "", "A text with no title, long enough for a second line in the card and for a third that is not shown any more")
    r.send(MAIL, "1", "Four new messages")
    changed = n.says("Four new messages") and n.says("Room 4") and n.says("A text with no title")
    time.sleep(0.8)
    n.keep("banners-of-apps")
    check("notices.one-with-the-same-id-changes-in-its-place", bool(changed) and len(n.banners()) == 3 and n.kept().get(f"{MAIL} 1") == "Four new messages", {"banners": n.banners()})
    r.put(CHAT, "3")
    check("notices.one-taken-back-goes", bool(wait_for(lambda: len(n.banners()) == 2 and f"{CHAT} 3" not in n.kept(), 5)), {"banners": n.banners()})
    # The key that goes to what waits (T2431): to the newest, and none leaves while they have the keyboard.
    cards = [b["id"] for b in n.banners()]
    at = lambda: next((c["id"] for c in n.nodes(r"banner-app-\d+-open") if "focused" in (c.get("states") or [])), None)
    d.to_what_waits()
    reached = wait_for(at, 3)
    time.sleep(8)
    check("notices.the-key-goes-to-the-newest-and-none-leaves", len(cards) == 2 and reached == f"{cards[0]}-open" and [b["id"] for b in n.banners()] == cards,
          {"cards": cards, "reached": reached, "after 8 s": n.banners()})
    d.key(DELETE)
    on = wait_for(lambda: [b["id"] for b in n.banners()] == cards[1:] and at() == f"{cards[-1]}-open", 3)
    controls = bool(n.nodes(r"banner-app-\d+-close"))
    d.to_what_waits()
    back = wait_for(lambda: d.focused() == had, 3)
    bare = wait_for(lambda: not n.nodes(r"banner-app-\d+-close"), 3)
    check("notices.closed-with-a-key-the-next-has-the-focus", bool(on), {"banners": n.banners(), "focused": at()})
    check("notices.the-key-again-gives-the-keyboard-back", bool(back and bare) and controls and len(n.banners()) == 1, {"focused": d.focused(), "was": had, "controls": [controls, not bare], "banners": n.banners()})
    left = wait_for(lambda: not n.banners() and not n.has_surface(), 12, 0.2)
    check("notices.an-apps-banner-leaves-after-its-time", bool(left) and len(n.kept()) == 3, {"banners": n.banners(), "kept": n.kept()})

    # Kept nowhere: a banner, and its words in no file of the desktop's while it stands or after.
    r.send(CHAT, "passing", "PASSES-BY", is_transient=True)
    passing = n.says("PASSES-BY")
    files = lambda: b"".join(open(path, "rb").read() for path in glob.glob(d.at("home", "config", "cache", "desktop", "*")))
    while_it_stands = files()
    over = wait_for(lambda: not n.banners(), 12, 0.2)
    check("notices.one-to-be-kept-nowhere-is-in-no-file", bool(passing and over) and b"Four new messages" in while_it_stands and b"PASSES-BY" not in while_it_stands + files(),
          {"banner": bool(passing), "over": bool(over)})

    ask_ok(d.ctl, {"cmd": "lock"})
    time.sleep(1)
    r.send(CHAT, "4", "While locked")
    stored = r.is_stored()
    time.sleep(1.5)
    while_locked = n.banners()
    ask_ok(d.ctl, {"cmd": "unlock"})
    time.sleep(2)
    n.open_column()
    listed = json.dumps(n.listed("app"))
    n.keep("column-of-apps")
    check("notices.an-apps-while-locked-is-in-the-column-alone", stored and not while_locked and not n.banners() and "While locked" in listed, {"locked": while_locked, "column": listed[:600]})
    n.close_column()

    # The receiver ends and is there again; then the desktop's program, with a notice that nobody took.
    r.end()
    time.sleep(1.5)
    r.begin_again()
    r.send(CHAT, "5", "Here again")
    check("notices.they-come-again-after-the-receiver-was-away", bool(n.says("Here again", 10)), {"said": [line for line in d.text().splitlines() if "[notices]" in line][-3:]})
    before, last = n.kept(), r.number
    pid = d.pid()
    os.kill(pid, signal.SIGKILL)
    r.asked = []
    r.send(MAIL, "2", "While the desktop was away")
    restarted = wait_for(lambda: d.pid() != pid and d.node("menu-bar-clock"), 30, 0.2)
    came = n.says("While the desktop was away", 10)
    check("notices.the-apps-rows-hold-and-what-was-missed-comes", bool(restarted and came) and n.kept() == {**before, f"{MAIL} 2": "While the desktop was away"},
          {"before": sorted(before), "after": sorted(n.kept()), "came": bool(came)})
    check("notices.what-was-stored-is-said-after-a-start", bool(r.asked) and r.asked[0] == {"run": "run 2", "stored": last}, {"asked": r.asked[:1], "last": last})

    # Accents stacked on a letter, up in the title and down in the body (a Thai vowel): they cover nothing
    # beside the two.
    wait_for(lambda: not n.banners(), 12, 0.2)
    pictures, shots = [], {}
    for name, title, body in (("plain", "Mia", "Lunch?"), ("stacked", "M" + "\u0301" * 60 + "ia", "Lunch \u0e01" + "\u0e38" * 60 + "?")):
        r.send(CHAT, "accents", title, body)
        card = n.says(title)
        # At rest: a slow machine still moves the banner after any fixed time.
        still = []

        def rests():
            shots[name] = ask(d.ctl, {"cmd": "picture"})["png"]
            still.append(png_rows(shots[name], 200))
            return len(still) > 1 and all(near(pixel(still[-1], c, r), pixel(still[-2], c, r)) for r in range(0, 200, 5) for c in range(0, len(still[-1][0]) // 4, 5))

        time.sleep(0.8)
        wait_for(rests, 3, 0.2)
        n.keep(f"accents-{name}")
        pictures.append((n.says(title) or card, still[-1]))
    (first, plain), (second, stacked) = pictures
    beside, within, lines = set(), set(), range(1)
    if first and second:
        x, y, w, h = n.card_on_screen(second)
        _, top, _, height = next(node["bounds"] for node in walk(second) if node.get("role") == "text" and str(node.get("label")).startswith("Lunch"))
        # The title is no node of its own: a line of 17 pt, 2 pt over the body.
        body_y = round(y + top - second["bounds"][1])
        lines = range(body_y - 19, body_y + round(height))
        # But for the time, which may be another minute by then.
        for row in range(BAR_HEIGHT, y + h + 40):
            for column in range(x - 8, x + w - 80):
                # The banner's fill over the blur is a level off here and there from one picture to the next.
                if not near(pixel(plain, column, row), pixel(stacked, column, row)):
                    (within if row in lines else beside).add((column, row))
    alike = bool(within) and not beside
    if not alike and os.environ.get("KIT_CI_LOGS"):
        # Red twice on 2027-01-01, in whole runs alone, over more than the banner: the two pictures that were compared.
        for name, png in shots.items():
            with open(os.path.join(os.environ["KIT_CI_LOGS"], f"notices-accents-{name}.png"), "wb") as f:
                f.write(png)
    check("notices.stacked-accents-cover-nothing-beside-them", alike,
          {"within": len(within), "over": sum(row < lines[0] for _, row in beside), "under": sum(row > lines[-1] for _, row in beside),
           **({} if alike else {"banners": [(node or {}).get("bounds") for node in (first, second)]})})

    os.unlink(n.mail)
    gone = wait_for(lambda: not n.banners() and not any(key.startswith(MAIL) for key in n.kept()), 12)
    check("notices.an-apps-go-as-it-is-removed", bool(gone) and any(key.startswith(CHAT) for key in n.kept()), {"banners": n.banners(), "kept": n.kept()})

    words = ("Lunch", "Ben", "Nobody", "messages", "Room 4", "no title", "PASSES-BY", "While locked", "Here again", "was away")
    check("notices.no-words-of-an-apps-in-the-log", not any(word in d.text() for word in words), {"log": len(d.text())})


class Game:
    """A game of the person's in its sandbox, by the compositor's own stand-ins for both, its window in front."""

    def __init__(self, d):
        spec = importlib.util.spec_from_file_location("headless", os.path.join(KIT, "..", "desktop", "compositor", "test", "headless-check.py"))
        headless = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(headless)
        ask_ok(d.ctl, {"cmd": "test_units", "entries": d.at("image", "share", "applications"),
                       "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-{GAME}-1.scope"})
        self.box = headless.Sandbox(d.at(), "game", d.at("desktop"), engine="org.flatpak", app=GAME, instance="1")
        self.p = subprocess.Popen([PROBE], env=dict(os.environ, **{**d.ours, "WAYLAND_DISPLAY": self.box.path, "PROBE_CONTROL": d.ctl}),
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.says("toplevel 400 300 aa5533")

    def says(self, line):
        self.p.stdin.write(line + "\n")
        self.p.stdin.flush()
        return self.p.stdout.readline().strip()

    def fills(self, is_full):
        self.says(f"fullscreen {'on' if is_full else 'off'}")

    def quit(self):
        self.p.kill()
        self.p.wait()
        self.box.close()


def checks_of_a_game(n):
    """An app's notice while a game has game mode (T1961)."""
    d, r = n.d, n.receiver
    sign = lambda: (d.node("menu-bar-game") or {}).get("label")
    says = lambda words: bool(wait_for(lambda: sign() == words, 8))
    wait_for(lambda: not n.banners(), 12, 0.2)
    n.tell("units", {"leaves": False}, "fake-units: set")
    game = Game(d)
    try:
        before = sign()
        game.fills(True)
        is_on = says("Game Mode is on")
        r.send(CHAT, "10", "Zoe", "During the game")
        stored = r.is_stored()
        time.sleep(1.5)
        held, kept = n.banners(), n.kept().get(f"{CHAT} 10")
        check("notices.none-over-a-game", before is None and is_on and stored and not held and kept == "Zoe", {"sign": [before, sign()], "banners": held, "kept": kept})
        pid = d.pid()
        os.kill(pid, signal.SIGKILL)
        again = wait_for(lambda: d.pid() != pid and sign() == "Game Mode is on", 30, 0.2)
        time.sleep(1.5)
        held = n.banners()
        game.fills(False)
        came = n.says("During the game")
        is_off = says("Game Mode is off")
        check("notices.what-waited-comes-after-the-game", bool(again and came) and not held and is_off, {"again": bool(again), "banners": held, "came": bool(came), "sign": sign()})
    finally:
        game.quit()
    check("notices.the-games-sign-goes-with-it", bool(wait_for(lambda: sign() is None, 8)), {"sign": sign()})


def heard():
    """What a screen reader is told of an app's notices."""
    n = Notices(is_read=True)
    try:
        up = bool(wait_for(lambda: n.d.node("menu-bar-clock"), 30))
        reader, told = Client(n.d.pid(), session=n.session), []
        for id, title, body in (("1", "Mia", "Lunch?"), ("2", "Ben", "Are you there?")):
            with reader.events() as e:
                n.receiver.send(CHAT, id, title, body)
                came = bool(n.says(body))
                wait_for(lambda: said(e.lines), 5)
                time.sleep(0.5)
            told.append((came, said(e.lines)))
        check("notices.heard.the-first", up and told[0] == (True, ["Chat: Mia. Lunch?"]), {"told": told[0]})
        check("notices.heard.the-next", told[1][0] and told[1][1][:1] == ["Chat: Ben. Are you there?"], {"told": told[1]})
        # And at the focus: what one presses to open it says the text after its name.
        opens = [(x.get("label"), x.get("description")) for x in n.nodes(r"banner-app-\d+-open")]
        check("notices.heard.the-text-at-the-focus", bool(opens) and all(d for _, d in opens) and any(d == "Are you there?" for _, d in opens), {"told": opens})
        # The battery's tile is no control: what is read of it is its texts.
        n.open_column()
        texts = lambda: [x["name"] for x in reader.walk() if x["name"].startswith(("Battery,", "60%"))]
        wait_for(texts, 5)
        read = texts()
        check("notices.heard.the-battery-by-name", len(read) == 1 and read[0].startswith("Battery, "), {"read": read})
    except (LookupError, RuntimeError) as e:
        check("notices.heard.run", False, {"error": repr(e)})
    finally:
        n.stop()


def checks_of_disks(n):
    """External disks (T2580)."""
    d = n.d
    named = {"name": {"text": "Atlas", "is_exact": True}, "number": 1, "kind": "stick", "size": 16_000_000_000}
    volume = {"volume": "boot-1-p1", "number": 1, "size": 16_000_000_000, "state": "open", "opening": 5, "read_only": "fault"}
    n.disks(attached=[{"attachment": "boot-1", **named, "volumes": [volume]}])
    failed = n.disk_says("Couldn’t write to")
    check("notices.disk.a-failed-write", bool(failed) and "may be missing" in json.dumps(failed) and n.disk_rows() == ["boot-1"],
          {"banner": failed, "rows": n.disk_rows()})

    gone = [{"attachment": "boot-1", **named, "volumes": [], "vanished": 6, "was_open": True, "was_writing": "not_known", "during_sleep": False}]
    n.disks(vanished=gone)
    removed = n.disk_says("was disconnected")
    check("notices.disk.a-removal-takes-its-place", bool(removed) and "may be missing" in json.dumps(removed) and len(n.banners("disk")) == 1
          and n.disk_rows() == ["boot-1"], {"banner": removed, "rows": n.disk_rows()})

    slept = [{"attachment": "boot-2", **named, "volumes": [], "eject": 7, "asked_by": "person", "end": "failed", "after_sleep": True}]
    closed = {**volume, "volume": "boot-2-p1", "state": "closed"}
    del closed["opening"], closed["read_only"]
    n.disks(attached=[{"attachment": "boot-2", **named, "volumes": [closed]}], ejected=slept, vanished=gone)
    advised = n.disk_says("open it and eject it again")
    check("notices.disk.an-eject-that-fails-after-sleep", bool(advised) and n.disk_rows() == ["boot-1", "boot-2"], {"banner": advised, "rows": n.disk_rows()})

    opened = {**volume, "volume": "boot-2-p1", "opening": 8}
    del opened["read_only"]
    n.disks(attached=[{"attachment": "boot-2", **named, "volumes": [opened]}], ejected=slept, vanished=gone)
    over = wait_for(lambda: not n.disk_says("eject it again", 0.1), 5)
    text = json.dumps(n.banners("disk"), ensure_ascii=False)
    check("notices.disk.opened-again-the-advice-goes", bool(over) and "after sleep" in text and n.disk_rows() == ["boot-1", "boot-2"],
          {"banners": n.banners("disk")})
    check("notices.disk.nothing-says-unplug", "unplug" not in text.lower() and "remove" not in text.lower(), {"banners": text[:600]})

    # Seen: a notice told again would now have a banner.
    n.open_column()
    n.close_column()
    pid = d.pid()
    os.kill(pid, signal.SIGKILL)
    restarted = wait_for(lambda: d.pid() != pid and d.node("menu-bar-clock"), 30, 0.2)
    time.sleep(2)
    check("notices.disk.a-program-started-again-tells-nothing-twice", bool(restarted) and not n.banners("disk") and n.disk_rows() == ["boot-1", "boot-2"],
          {"restarted": bool(restarted), "banners": n.banners("disk"), "rows": n.disk_rows()})


def main():
    needed = [os.path.join(FAKES, f"kit-system-fake-{name}") for name in ("helper", "units", "power")]
    if not os.path.exists(BUNDLE):
        check("notices.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("notices.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED notices: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    elif not all(os.access(f, os.X_OK) for f in needed):
        check("notices.stand-ins", False, "not all built, in target/addon or ../desktop/system/target/release (the build job or behaviour.sh makes them)")
    else:
        n = Notices()
        try:
            checks(n)
            checks_of_apps(n)
            checks_of_a_game(n)
            checks_of_disks(n)
        finally:
            if failures:
                print(n.d.text()[-3000:], flush=True)
                n.keep("at-the-end")
            n.stop()
        heard()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
