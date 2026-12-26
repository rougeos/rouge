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
- the brightness bar sets the power service's display and follows it; the volume bar sets the sound
  server's output; with no power service and no sound server their bars are not there, and the
  battery's tile is not there with no UPower.

The desktop is the launcher's check's (apps/shell-launcher/test/launcher.py), the power and sound
stand-ins the menu bar's (apps/shell-menubar/test/menubar.py). The compositor's binary as for the
painter's (painter.py); without one all of it is UNJUDGED, except on arm64 in the workflow, where a
missing one is a FAIL. Linux:

    python3 apps/shell-controls/test/column.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("apps", "shell-launcher", "test"), ("apps", "shell-menubar", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402
from shell import window  # noqa: E402
from launcher import BUNDLE, HELPER, HELPERS, Desktop, ask_ok  # noqa: E402
from menubar import STANDIN, FakePower, sound_state, writes  # noqa: E402

WIDTH, SCREEN_WIDTH, BAR_HEIGHT = 392, 1200, 28
ESC, TAB, ENTER, SPACE, LEFT, RIGHT, DOWN = 1, 15, 28, 57, 105, 106, 108
TILES = ["control-center-do-not-disturb", "control-center-accessibility", "control-center-dark"]


def find_words(node, words):
    """The node of the tree, at or under `node`, whose label is `words`."""
    if node.get("label") == words:
        return node
    return next((found for child in node.get("children") or [] if (found := find_words(child, words))), None)


class Column:
    """The desktop with a maximized window, and the column in it."""

    def __init__(self, services):
        self.power = self.sound = None
        env = {"KIT_SYSTEM_TOOLS": STANDIN}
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
        self.d = Desktop(BUNDLE, env, prepare=prepare)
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

    def is_in(self):
        return bool(wait_for(lambda: self.d.node("control-center") and near(self.beside(), (0, 0, 0), 3), 5, 0.05))

    def is_back(self):
        return bool(wait_for(lambda: self.d.node("control-center") is None and not near(self.beside(), (0, 0, 0), 3), 5, 0.05))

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
        check("column.the-brightness-bar-says-the-services-level", bool(x) and abs(float(x.get("value", -1)) - level / 10000) < 0.01,
              {"node": x, "service": level})
        c.press("control-center-brightness")
        set_ = wait_for(lambda: next((a for m, a in c.power.calls if m == "SetBrightness"), None), 5)
        check("column.the-brightness-bar-sets-it", bool(set_) and set_.get("target") == "display" and abs(set_.get("level_bps", 0) - 5000) < 800,
              {"asked": set_, "calls": [m for m, _ in c.power.calls]})
        c.power.set("display", 2000)
        followed = wait_for(lambda: abs(float((c.d.node("control-center-brightness") or {}).get("value", -1)) - 0.2) < 0.01, 5)
        check("column.the-brightness-bar-follows-it", bool(followed), {"node": c.d.node("control-center-brightness")})
        c.press("control-center-volume")
        told = wait_for(lambda: [l for l in writes(c.sound) if l.startswith("set-volume")], 5)
        check("column.the-volume-bar-sets-the-output", bool(told), {"writes": writes(c.sound)})

        c.press("control-center-dark")
        dark = wait_for(lambda: c.appearance() == {"colorScheme": "dark"}, 5)
        check("column.dark-mode-is-written", bool(dark), {"file": c.appearance()})
        # The tile is no control: it is there as its two texts (Dark Mode's says that texts are found).
        is_drawn = wait_for(lambda: c.says("Dark Mode, On"), 5, 0.05)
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
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
