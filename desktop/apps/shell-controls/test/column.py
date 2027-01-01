#!/usr/bin/env python3
"""The Control Center (T1732) in the desktop's one program, started by our compositor from a piece
file as `kit-react shell-piece` writes it. How the compositor moves the edge is its own check's
(desktop/compositor); here is what the program asks of it and shows:

- the clock says what it opens and that it is closed; a press brings the column, the desktop's edge
  moves in over the maximized window (which the compositor neither moves nor tells), and the focus is
  on the first tile; the arrows go among the tiles and Tab on to the bars; Escape gives the column back, and the window that had the keyboard has it again;
- a press on the window beside closes it, and the clock opens it again; a press on the clock while it
  is open closes it, and it stays closed;
- Dark Mode, and Reduce Motion by the Accessibility tile's menu, are written to the appearance file,
  one key each, and read back; Escape with the menu open closes the menu alone; the compositor is
  told of the motion, and from then on the edge is in or away with nothing between;
- the arrow of a tile that has one reaches the tile's top, bottom and end edge (T2746);
- the Keep Awake tile (T868): a press is the person's hour, told until when, and ends by itself; a window that
  asks is named as the launcher names its app, two are "2 apps", a press stops them and the next allows them,
  the menu stops one; a covered window and one that has quit are not named; no line of the log names an app;
- the brightness bar sets the power service's display and follows it; the volume bar sets the sound
  server's output; with no power service and no sound server their bars are not there, and the
  battery's tile is not there with no UPower;
- with UPower, a screen reader is told of the battery in one text, which no named group under the column's
  dialog holds: a reader says a named group's texts again as it goes in (T2644);

The desktop is the launcher's check's (../desktop/apps/shell-launcher/test/launcher.py), the power and sound
stand-ins the menu bar's (../desktop/apps/shell-menubar/test/menubar.py). The compositor's binary as for the
painter's (painter.py); without one all of it is UNJUDGED, except on arm64 in the workflow, where a
missing one is a FAIL. Linux:

    python3 ../desktop/apps/shell-controls/test/column.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, select, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-menubar", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from upower import UPower  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from shell import window  # noqa: E402
from launcher import BUNDLE, HELPER, HELPERS, Desktop, ask_ok  # noqa: E402
from menubar import STANDIN, FakePower, sound_state, writes  # noqa: E402

WIDTH, SCREEN_WIDTH, BAR_HEIGHT = 392, 1200, 28
ESC, TAB, ENTER, SPACE, LEFT, RIGHT, DOWN = 1, 15, 28, 57, 105, 106, 108
TILES = ["control-center-do-not-disturb", "control-center-accessibility", "control-center-dark", "control-center-keep-awake"]
AWAKE = TILES[3]
# A window that asks to keep the screen on: our compositor's test client, beside its binary.
PROBE = os.path.join(os.path.dirname(COMPOSITOR), "probe-client")
if not os.path.exists(PROBE):
    PROBE = os.path.join(os.path.dirname(COMPOSITOR), "examples", "probe-client")
HOLD_MS = 6000


def battery_heard():
    """The battery as a screen reader meets it as the column opens."""
    upower = UPower()
    upower.start()
    c = None
    try:
        c = Column(services=True, system_bus=upower.address)
        assistive(True)
        wait_for(lambda: c.d.node("menu-bar-clock"), 30)
        c.press_clock()
        c.is_in()
        reader = Client(c.d.pid())

        def told():
            """The names above each text of the battery's, from the dialog down."""
            above, found = [], []
            for n in reader.walk():
                del above[n["depth"]:]
                if n["name"].startswith("Battery, 57%"):
                    at = next((i for i, name in enumerate(above) if name.startswith("Controls and Notifications")), None)
                    found.append(None if at is None else [name for name in above[at + 1:] if name])
                above.append(n["name"])
            return found

        heard = wait_for(told, 10) or []
        check("column.the-battery-is-told-once", heard == [[]], {"named above each": heard})
    finally:
        assistive(False)
        if c:
            c.stop("column-battery")
        upower.close()


def find_words(node, words):
    """The node of the tree, at or under `node`, whose label is `words`."""
    if node.get("label") == words:
        return node
    return next((found for child in node.get("children") or [] if (found := find_words(child, words))), None)


class Column:
    """The desktop with a maximized window, and the column in it."""

    def __init__(self, services, compositor_env=None, system_bus=None):
        self.power = self.sound = None
        env = {"KIT_SYSTEM_TOOLS": STANDIN}
        if system_bus:
            env["DBUS_SYSTEM_BUS_ADDRESS"] = system_bus
        if services:
            self.sound = sound_state()
            env["FAKE_SOUND"] = self.sound

        def prepare(desktop):
            if services:
                was = os.environ.get("XDG_RUNTIME_DIR")
                os.environ["XDG_RUNTIME_DIR"] = desktop.work
                self.power = FakePower()
                self.power.start()
                os.environ["XDG_RUNTIME_DIR"] = was or ""

        if not services:
            env["FAKE_SOUND"] = "/nonexistent"
        self.d = Desktop(BUNDLE, env, prepare=prepare, compositor_env=compositor_env)
        self.opened = []

    def windows(self):
        return [w for w in ask(self.d.ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def beside(self):
        """The color low on the screen at its end: the maximized window's while the edge is away, the
        compositor's black once it is in, where the column draws nothing."""
        return pixel(png_rows(ask(self.d.ctl, {"cmd": "picture"})["png"]), SCREEN_WIDTH - 40, 600)

    def maximized(self):
        """A window of our own, maximized by a double press on its title bar."""
        self.opened.append(window(self.d.ours))
        first = wait_for(lambda: next(iter(self.windows()), None), 10)
        for at in (first["y"] + 10, first["y"] - 10):
            for _ in range(2):
                ask_ok(self.d.ctl, {"cmd": "test_click", "x": first["x"] + first["width"] // 2, "y": at})
            if wait_for(lambda: self.windows()[0]["maximized"], 1.5):
                break
        return bool(wait_for(lambda: self.windows()[0]["maximized"] and self.windows()[0]["width"] == SCREEN_WIDTH and not near(self.beside(), (0, 0, 0), 3), 5))

    def area_widths(self, act, seconds=1.2):
        """The widths the compositor says the desktop's area has, read as fast as it answers, from
        `act` on."""
        read = lambda: ask(self.d.ctl, {"cmd": "desktop_corners"})["desktop_corners"]["area"]["width"]
        seen = {read()}
        act()
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            seen.add(read())
        return sorted(seen)

    def states(self, id):
        return (self.d.node(id) or {}).get("states") or []

    def says(self, words):
        """Whether the column shows a text of these words."""
        def walk(node):
            return node.get("label") == words or any(walk(child) for child in node.get("children") or [])
        return walk(self.d.node("control-center") or {})

    def press_clock(self):
        x, y, w, h = (self.d.node("menu-bar-clock") or {}).get("bounds", (0, 0, 0, 0))
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def edge_rests(self):
        """Whether the edge is not on its way: a press on the column while it is goes past what is read."""
        width = lambda: ask(self.d.ctl, {"cmd": "desktop_corners"})["desktop_corners"]["area"]["width"]
        was = width()
        time.sleep(0.05)
        return width() == was

    def is_in(self):
        """That the column is there and has come to rest."""
        return bool(wait_for(lambda: self.d.node("control-center") and near(self.beside(), (0, 0, 0), 3) and self.edge_rests(), 5, 0.05))

    def is_back(self):
        return bool(wait_for(lambda: self.d.node("control-center") is None and not near(self.beside(), (0, 0, 0), 3) and self.edge_rests(), 5, 0.05))

    def focused_in_column(self):
        """The id of the column's element that has the focus."""
        def walk(node):
            if "focused" in (node.get("states") or []) and str(node.get("id", "")).startswith("control-center"):
                return node["id"]
            return next((found for child in node.get("children") or [] if (found := walk(child))), None)
        return walk(self.d.tree())

    def appearance(self):
        try:
            with open(self.d.at("home", "config", "desktop", "appearance.json")) as f:
                return json.load(f)
        except (OSError, ValueError):
            return {}

    def press(self, id):
        """A press in the middle of the column's element, where it is there."""
        if self.d.node(id) is None:
            return
        x, y, w, h = self.d.node(id)["bounds"]
        # The column's surface is at the screen's end, under the bar; its bounds are its own.
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(SCREEN_WIDTH - WIDTH + x + w / 2), "y": round(BAR_HEIGHT + y + h / 2)})

    def two_fingers(self, dx, edge_mm):
        """A two-finger scroll sideways and its lift, the rightmost finger `edge_mm` from the edge."""
        for amount in (dx,) * 5 + (0,):
            ask_ok(self.d.ctl, {"cmd": "test_scroll", "source": "finger", "dx": amount, "edge_mm": edge_mm, "device": 0})

    def point(self, id):
        x, y, w, h = self.d.node(id)["bounds"]
        px, py = SCREEN_WIDTH - WIDTH + x + w / 2, BAR_HEIGHT + y + h / 2
        for dy in (1, 0):
            ask_ok(self.d.ctl, {"cmd": "test_motion", "x": px, "y": py + dy})
        time.sleep(0.2)

    def swipe(self, id, dx=0, dy=0, n=5):
        """Two fingers over the element: `n` movements, a rest, the lift. The content goes the
        fingers' way, so a finger moving right is a negative amount."""
        self.point(id)
        for _ in range(n):
            ask_ok(self.d.ctl, {"cmd": "test_scroll", "source": "finger", **({"dx": dx} if dx else {}), **({"dy": dy} if dy else {})})
            time.sleep(0.03)
        time.sleep(0.35)
        ask_ok(self.d.ctl, {"cmd": "test_scroll", "source": "finger", "dx": 0, "dy": 0})
        time.sleep(0.4)

    def percent(self, id):
        return float((self.d.node(id) or {}).get("value", "-1").rstrip("%"))

    def stop(self, name):
        for w in self.opened:
            w.stop()
        if self.power is not None:
            self.power.stop()
        self.d.stop(name)
        if self.sound is not None:
            shutil.rmtree(self.sound, ignore_errors=True)


def with_services():
    c = Column(services=True)
    try:
        check("column.piece-file", "area = com.rougeos.Shell.column" in c.d.piece, {"piece": c.d.piece[1:]})
        ready = bool(wait_for(lambda: c.d.node("menu-bar-clock"), 30)) and c.maximized()
        clock = c.d.node("menu-bar-clock") or {}
        mine = c.d.focused()
        check("column.the-clock-says-what-it-opens", ready and clock.get("label") == "Controls and Notifications"
              and "expanded" not in clock.get("states", []) and c.d.node("control-center") is None,
              {"ready": ready, "clock": clock, "column": c.d.node("control-center") is not None})
        if not ready:
            print(c.d.text()[-3000:], flush=True)
            return

        c.press_clock()
        is_in = c.is_in()
        check("column.a-press-on-the-clock-brings-it", is_in and "expanded" in c.states("menu-bar-clock"),
              {"column": c.d.node("control-center") is not None, "beside": c.beside(), "clock": c.states("menu-bar-clock")})
        first = wait_for(c.focused_in_column, 3, 0.05)
        check("column.the-focus-is-on-the-first-tile", str(first).startswith(TILES[0]), {"focused": first})
        walked = [first]
        for code in (RIGHT, RIGHT, RIGHT, TAB, TAB):
            c.d.key(code)
            time.sleep(0.2)
            walked.append(c.focused_in_column())
        check("column.the-keyboard-goes-through-it",
              walked[1:] == [TILES[1], f"{TILES[1]}-detail", TILES[2], "control-center-brightness", "control-center-volume"],
              {"walked": walked})

        level = c.power.level["display"]
        c.d.key(TAB)  # back round to the tiles
        x = c.d.node("control-center-brightness")
        check("column.the-brightness-bar-says-the-services-level", bool(x) and abs(float(x.get("value", "-1").rstrip("%")) / 100 - level / 10000) < 0.01,
              {"node": x, "service": level})
        c.press("control-center-brightness")
        set_ = wait_for(lambda: next((a for m, a in c.power.calls if m == "SetBrightness"), None), 5)
        check("column.the-brightness-bar-sets-it", bool(set_) and set_.get("target") == "display" and abs(set_.get("level_bps", 0) - 5000) < 800,
              {"asked": set_, "calls": [m for m, _ in c.power.calls]})
        c.power.set("display", 2000)
        followed = wait_for(lambda: abs(float((c.d.node("control-center-brightness") or {}).get("value", "-1").rstrip("%")) / 100 - 0.2) < 0.01, 5)
        check("column.the-brightness-bar-follows-it", bool(followed), {"node": c.d.node("control-center-brightness")})
        c.press("control-center-volume")
        told = wait_for(lambda: [l for l in writes(c.sound) if l.startswith("set-volume")], 5)
        check("column.the-volume-bar-sets-the-output", bool(told), {"writes": writes(c.sound)})
        two_fingers_over_the_bars(c)

        c.press("control-center-dark")
        dark = wait_for(lambda: c.appearance() == {"colorScheme": "dark"}, 5)
        check("column.dark-mode-is-written", bool(dark), {"file": c.appearance()})
        # The tile is no control: it is there as its two texts (Dark Mode's says that texts are found).
        is_drawn = wait_for(lambda: c.says("Dark Mode"), 5, 0.05)
        check("column.no-battery-tile-without-upower", bool(is_drawn) and not c.says("Battery"), {"tiles_drawn": bool(is_drawn), "says_battery": c.says("Battery")})

        c.d.key(ESC)
        is_back = c.is_back()
        check("column.escape-gives-it-back", is_back and "expanded" not in c.states("menu-bar-clock") and c.d.focused() == mine,
              {"back": is_back, "clock": c.states("menu-bar-clock"), "focused": c.d.focused(), "was": mine})

        c.press_clock()
        again = c.is_in()
        ask_ok(c.d.ctl, {"cmd": "test_click", "x": 100, "y": 400})
        closed = c.is_back()
        said_closed = wait_for(lambda: "expanded" not in c.states("menu-bar-clock"), 3)
        c.press_clock()
        reopened = c.is_in()
        check("column.a-press-beside-closes-it-and-the-clock-opens-it-again", bool(again and closed and said_closed and reopened),
              {"again": again, "closed": closed, "said": c.states("menu-bar-clock"), "reopened": reopened})

        # The press is in the bar, which the compositor passes on and does nothing of its own with.
        c.press_clock()
        closed = c.is_back()
        time.sleep(1)
        check("column.a-press-on-the-clock-closes-it-and-it-stays-closed",
              reopened and closed and c.is_back() and "expanded" not in c.states("menu-bar-clock"),
              {"closed": closed, "column": c.d.node("control-center") is not None, "clock": c.states("menu-bar-clock")})

        # Two fingers from the touchpad's right edge bring it, and back to the right take it away (T2550).
        ask_ok(c.d.ctl, {"cmd": "test_motion", "x": 300, "y": 400})
        c.two_fingers(-30, edge_mm=2)
        opened = c.is_in()
        check("column.two-fingers-from-the-edge-bring-it", opened and "expanded" in c.states("menu-bar-clock"),
              {"column": c.d.node("control-center") is not None, "beside": c.beside(), "clock": c.states("menu-bar-clock")})
        ask_ok(c.d.ctl, {"cmd": "test_motion", "x": SCREEN_WIDTH - 100, "y": 600})
        c.two_fingers(30, edge_mm=40)
        closed = c.is_back()
        said_closed = wait_for(lambda: "expanded" not in c.states("menu-bar-clock"), 3)
        check("column.two-fingers-to-the-right-take-it-away", bool(opened and closed and said_closed),
              {"opened": opened, "closed": closed, "clock": c.states("menu-bar-clock")})

        # With motion, the edge is seen on its way: the check below that it is not can see it.
        widths = c.area_widths(c.press_clock)
        between = [w for w in widths if SCREEN_WIDTH - WIDTH < w < SCREEN_WIDTH]
        check("column.the-edge-moves-while-motion-is-not-reduced", c.is_in() and len(between) > 2, {"widths": widths[:40]})

        # By a press, which chooses no item.
        time.sleep(0.3)
        c.press("control-center-accessibility-detail")
        opened = wait_for(lambda: find_words(c.d.tree(), "Reduce Motion"), 3, 0.05)
        c.d.key(ESC)
        gone = wait_for(lambda: not find_words(c.d.tree(), "Reduce Motion"), 3, 0.05)
        time.sleep(0.5)
        check("column.escape-closes-the-menu-alone", bool(opened and gone) and c.is_in() and "expanded" in c.states("menu-bar-clock"),
              {"opened": bool(opened), "gone": bool(gone), "column": c.d.node("control-center") is not None, "clock": c.states("menu-bar-clock")})

        c.press("control-center-accessibility-detail")
        wait_for(lambda: find_words(c.d.tree(), "Reduce Motion"), 3, 0.05)
        time.sleep(0.2)
        for code in (DOWN, DOWN, ENTER):
            c.d.key(code)
            time.sleep(0.1)
        written = wait_for(lambda: c.appearance() == {"colorScheme": "dark", "isMotionReduced": True}, 5)
        read_back = wait_for(lambda: (c.d.node("control-center-accessibility") or {}).get("label") == "Accessibility, Reduce Motion", 5)
        check("column.reduce-motion-is-written-and-read-back", bool(written and read_back),
              {"file": c.appearance(), "tile": (c.d.node("control-center-accessibility") or {}).get("label")})

        time.sleep(0.5)
        away = c.area_widths(c.press_clock)
        back = c.is_back()
        here = c.area_widths(c.press_clock)
        check("column.the-compositor-is-told-that-motion-is-reduced",
              back and c.is_in() and set(away + here) <= {SCREEN_WIDTH - WIDTH, SCREEN_WIDTH}, {"away": away[:40], "in": here[:40]})

        # By the keyboard alone: Space on the tile's arrow opens its menu with the first item chosen.
        is_open = lambda: bool(find_words(c.d.tree(), "Reduce Motion"))
        arrow = "control-center-accessibility-detail"
        wait_for(c.focused_in_column, 3, 0.05)
        c.d.key(RIGHT)  # past Do Not Disturb, to Accessibility and then its arrow
        c.d.key(RIGHT)
        was = wait_for(lambda: c.focused_in_column() == arrow, 3, 0.05)
        c.d.key(SPACE)
        opened = wait_for(is_open, 3, 0.05)
        time.sleep(0.2)
        c.d.key(ENTER)
        written = wait_for(lambda: c.appearance().get("contrast") == "high", 5)
        check("column.space-opens-the-menu-on-its-first-item", bool(was and opened and written) and not is_open(),
              {"on_the_arrow": bool(was), "opened": bool(opened), "file": c.appearance(), "menu": is_open()})
        time.sleep(0.2)
        c.d.key(SPACE)
        opened = wait_for(is_open, 3, 0.05)
        c.d.key(ESC)
        gone = wait_for(lambda: not is_open(), 3, 0.05)
        time.sleep(0.5)
        check("column.escape-closes-a-menu-opened-by-space-alone", bool(opened and gone) and c.is_in() and c.focused_in_column() == arrow,
              {"opened": bool(opened), "gone": bool(gone), "column": c.d.node("control-center") is not None, "focused": c.focused_in_column()})
    finally:
        if failures:
            print(c.d.text()[-3000:], flush=True)
        c.stop("column")


def two_fingers_over_the_bars(c):
    """Each bar takes a sideways swipe by the fingers' travel along its line, and nothing up, down
    or from a mouse's wheel (T2900). What was set is read at the service: the stand-in power service,
    unlike the sound one, does not say a level back to the bar."""
    r = ask(c.d.ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
    if not r.get("ok"):
        check("column.swipe.set-scrolling", False, r)
        return
    bars = (("brightness", "control-center-brightness", lambda: c.power.level["display"] / 100),
            ("volume", "control-center-volume", lambda: c.percent("control-center-volume")))
    for name, id, level in bars:
        time.sleep(0.5)
        # The line is the bar less the icon's side and the end (levelBar.tsx).
        line = c.d.node(id)["bounds"][2] - 60
        start = level()
        way = 1 if start < 50 else -1
        c.swipe(id, dx=-way * 12)
        swiped = level()
        want = start + way * 100 * 60 / line
        check(f"column.two-fingers-move-the-{name}", abs(swiped - want) <= 2, {"from": start, "to": swiped, "want": round(want, 1), "line": line})
        c.swipe(id, dy=12)
        ask_ok(c.d.ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        time.sleep(0.5)
        check(f"column.up-and-down-leave-the-{name}", level() == swiped, {"was": swiped, "is": level()})


def without_services():
    c = Column(services=False)
    try:
        ready = bool(wait_for(lambda: c.d.node("menu-bar-clock"), 30)) and c.maximized()
        if ready:
            c.press_clock()
        is_in = ready and c.is_in()
        time.sleep(1)
        there = [id for id in (*TILES, "control-center-brightness", "control-center-volume") if c.d.node(id)] + (["battery"] if c.says("Battery") else [])
        check("column.what-has-no-service-is-not-there", is_in and there == TILES, {"in": is_in, "there": there})
    finally:
        if failures:
            print(c.d.text()[-3000:], flush=True)
        c.stop("bare")


class Asking:
    """A window of an app that asks to keep the screen on (probe-client), as the compositor names it."""

    def __init__(self, c, id):
        ask_ok(c.d.ctl, {"cmd": "test_units", "entries": c.d.at("image", "share", "applications"),
                         "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{id}-1.scope"})
        self.p = subprocess.Popen([PROBE], env=dict(os.environ, **c.d.ours), stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        for line in ("toplevel 200 150 aa5533", "keep-awake on", "frame 1000"):
            self(line)
        # A window that opens with no press stays behind the maximized one, covered whole.
        self(f"activate {ask(c.d.ctl, {'cmd': 'test_token'})['token']}")
        self("frame 1000")

    def __call__(self, line):
        self.p.stdin.write(line + "\n")
        self.p.stdin.flush()
        r, _, _ = select.select([self.p.stdout], [], [], 10)
        return self.p.stdout.readline().strip() if r else "(no answer)"

    def quit(self):
        if self.p.poll() is None:
            self.p.kill()
            self.p.wait()


def keep_awake():
    """The tile over our compositor, with windows that ask."""
    c = Column(services=False, compositor_env={"ROUGE_COMPOSITOR_TEST_HOLD_MS": str(HOLD_MS)})
    apps = []
    label = lambda: (c.d.node(AWAKE) or {}).get("label")
    kept = lambda: ask(c.d.ctl, {"cmd": "test_idle"})["awake"]
    chevron = lambda: (c.d.node(f"{AWAKE}-detail") or {}).get("label")

    def says(words, awake, timeout=8):
        """The tile's words, and whether the compositor keeps the screen on."""
        ok = bool(wait_for(lambda: label() == words and kept() == awake, timeout, 0.05))
        return ok, (label(), kept())

    def group(node):
        """The tile's own box: the group of its name."""
        if node.get("role") == "group" and node.get("label") == "Keep Awake":
            return node.get("bounds")
        return next((found for child in node.get("children") or [] if (found := group(child))), None)

    def keys(*codes):
        for code in codes:
            c.d.key(code)
            time.sleep(0.15)

    try:
        for id, name in (("org.example.Film", "Film"), ("org.example.Slides", "Slides")):
            c.d.install(id, name, image=True)
        ready = bool(wait_for(lambda: c.d.node("menu-bar-clock"), 30)) and c.maximized()
        if ready:
            c.press_clock()
        is_in = ready and c.is_in()
        ok, r = says("Keep Awake", False)
        check("column.keep-awake-is-there-and-off", bool(is_in) and ok and chevron() is None, {"in": is_in, "tile": r, "chevron": chevron()})

        t0 = time.monotonic()
        c.press(AWAKE)
        until = wait_for(lambda: re.fullmatch(r"Keep Awake, Until (\d{1,2}):(\d\d) (AM|PM)", label() or "") and kept(), 8, 0.05)
        words = label()
        now = time.localtime(time.time() + HOLD_MS / 1000)
        said = re.fullmatch(r".*Until (\d{1,2}):(\d\d) (AM|PM)", words or "")
        near_end = bool(said) and abs((int(said[1]) % 12 + (12 if said[3] == "PM" else 0)) * 60 + int(said[2]) - (now.tm_hour * 60 + now.tm_min)) <= 1
        check("column.keep-awake-a-press-is-the-hour-with-its-end", bool(until) and near_end, {"tile": words, "wanted": (now.tm_hour, now.tm_min), "kept": kept()})
        ok, r = says("Keep Awake", False, HOLD_MS / 1000 + 5)
        t = time.monotonic() - t0
        check("column.keep-awake-the-hour-ends", ok and t >= HOLD_MS / 1000 - 0.5, {"tile": r, "after": round(t, 1)})
        c.press(AWAKE)
        on = bool(wait_for(lambda: "Until" in (label() or "") and kept(), 8, 0.05))
        c.press(AWAKE)
        ok, r = says("Keep Awake", False, 3)
        check("column.keep-awake-a-second-press-ends-the-hour", on and ok, {"was_on": on, "tile": r})

        # A window that asks. (It opens in front, and the column is over the desktop's end only.)
        film = Asking(c, "org.example.Film")
        apps.append(film)
        ok, r = says("Keep Awake, Film", True)
        check("column.keep-awake-names-the-app", ok and chevron() == "Keep Awake Options for Film", {"tile": r, "chevron": chevron()})
        # What is pressed of the arrow reaches the tile's own edge: no rim of the tile is left round it (T2746).
        tile, arrow = group(c.d.tree()), (c.d.node(f"{AWAKE}-detail") or {}).get("bounds")
        flush = bool(tile and arrow) and all(abs(a - b) < 0.5 for a, b in ((arrow[1], tile[1]), (arrow[3], tile[3]), (arrow[0] + arrow[2], tile[0] + tile[2])))
        check("column.the-arrow-fills-its-end-of-the-tile", flush, {"tile": tile, "arrow": arrow})
        c.press(AWAKE)
        ok, r = says("Keep Awake", False)
        stopped = ask(c.d.ctl, {"cmd": "test_idle"})["stops"]
        check("column.keep-awake-a-press-stops-it", ok and stopped == 1 and chevron() == "Keep Awake Options for Film", {"tile": r, "stops": stopped, "chevron": chevron()})
        c.press(AWAKE)
        ok, r = says("Keep Awake, Film", True)
        stopped = ask(c.d.ctl, {"cmd": "test_idle"})["stops"]
        check("column.keep-awake-the-next-allows-it", ok and stopped == 0, {"tile": r, "stops": stopped})

        slides = Asking(c, "org.example.Slides")
        apps.append(slides)
        ok, r = says("Keep Awake, 2 apps", True)
        check("column.keep-awake-says-how-many", ok and chevron() == "Keep Awake Options for 2 apps", {"tile": r, "chevron": chevron()})
        c.press(f"{AWAKE}-detail")
        rows = wait_for(lambda: all(find_words(c.d.tree(), w) for w in ("For 1 hour", "Film", "Slides")), 3, 0.05)
        time.sleep(0.2)

        def ends(node):
            x, _, w, _ = (node or {}).get("bounds", (0, 0, 0, 0))
            return x + w

        def menu_of(node):
            if node.get("role") == "menu":
                return node
            return next((found for child in node.get("children") or [] if (found := menu_of(child))), None)

        menu, arrow = menu_of(c.d.tree()), c.d.node(f"{AWAKE}-detail")
        check("column.keep-awake-the-menu-ends-where-the-tile-ends", bool(menu) and abs(ends(menu) - ends(arrow)) <= 1,
              {"menu": (menu or {}).get("bounds"), "arrow": (arrow or {}).get("bounds")})
        keys(DOWN, DOWN, DOWN, ENTER)  # the hour, Film, Slides
        ok, r = says("Keep Awake, Film", True)
        check("column.keep-awake-the-menu-stops-one", bool(rows) and ok, {"rows": bool(rows), "tile": r})
        c.press(AWAKE)
        ok, r = says("Keep Awake", False)
        c.press(AWAKE)
        ok2, r2 = says("Keep Awake, 2 apps", True)
        check("column.keep-awake-a-press-stops-all-and-allows-all", ok and ok2, {"stopped": r, "allowed": r2})

        # Covered whole by the maximized window: neither is named, and the column is opened again after it.
        # (The first press closes the column, the second brings the maximized window forward.)
        ask_ok(c.d.ctl, {"cmd": "test_click", "x": 20, "y": 700})
        c.is_back()
        ask_ok(c.d.ctl, {"cmd": "test_click", "x": 20, "y": 700})
        front = bool(wait_for(lambda: not kept(), 5, 0.05))
        c.press_clock()
        c.is_in()
        ok, r = says("Keep Awake", False)
        check("column.keep-awake-a-covered-window-is-not-named", front and ok and chevron() is None, {"covered": front, "tile": r, "chevron": chevron()})
        film.quit()
        slides.quit()
        third = Asking(c, "org.example.Film")
        apps.append(third)
        ok, r = says("Keep Awake, Film", True)
        third.quit()
        ok2, r2 = says("Keep Awake", False)
        check("column.keep-awake-an-app-that-has-quit-is-not-named", ok and ok2 and chevron() is None, {"asked": r, "quit": r2, "chevron": chevron()})
        named = [l for l in c.d.text().splitlines() if ("keep the screen" in l or "keeping the screen" in l) and "org.example" in l]
        stopped_said = "an app is stopped from keeping the screen on" in c.d.text()
        check("column.keep-awake-no-line-of-the-log-names-the-app", stopped_said and not named, {"said": stopped_said, "named": named[:4]})
    finally:
        for a in apps:
            a.quit()
        if failures:
            print(c.d.text()[-3000:], flush=True)
        c.stop("awake")


def main():
    if not os.path.exists(BUNDLE):
        check("column.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("column.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED column: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    elif HELPER is None:
        check("column.system-helper", False, "no system helper: none at " + ", ".join(HELPERS))
    else:
        with_services()
        without_services()
        battery_heard()
        if os.access(PROBE, os.X_OK):
            keep_awake()
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("column.probe-client", False, f"no probe-client beside {os.path.relpath(COMPOSITOR, KIT)}")
        else:
            print("UNJUDGED column.keep-awake: SKIPPED, no probe-client beside the compositor", flush=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
