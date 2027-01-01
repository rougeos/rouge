#!/usr/bin/env python3
"""Apps that do not answer, in the desktop's bar (T662; docs/proposals/app-states.md, "The menu bar"): the desktop's
one program under our compositor, an app of ours with menus (packages/components/test/app/exportedMenus.tsx) in
front and the compositor's test client, as Notes, beside it. An app is made to stop answering for real, by stopping
its process; a stand-in for the service manager says what Force Quit asked of it.

- `not-answering.none`: with every app answering there is no button, and nothing is drawn at rest.
- `.front-gray`: a press on a menu of the app in front, which does not answer, has it asked; then its name and titles
  are gray and take no press, the menu is away, and nothing says so in words. `.press-does-nothing`.
- `.button`: one button, named for the app, with one icon, before what stands at the bar's end.
- `.nothing-moves`: nothing else in the bar moved, as the button came or as it went.
- `.back`: the app answers again: the button is gone, the titles are as before and open again.
- `.behind`: an app behind is the button's alone: the one in front is not gray.
- `.two`: both: one button with two icons, the one in front first, and a section for each in its menu, whose Force
  Quit says its app.
- `.one-returns`: one answers again while the menu is open: both sections stay where they are, its Force Quit disabled.
- `.force-quit`: Force Quit ends the app of its section and no other.
- `.keys`: from the system menu Right passes the gray name and titles by and opens the button's menu; Return ends it.
- `.gone`: with no app left there is no button, and nothing is drawn at rest.

With KIT_JOB_FILES set, the screen's pictures are written there, light and dark, at scales 1 and 2. UNJUDGED without
the compositor's binary. Linux:

    python3 ../desktop/apps/shell-menubar/test/not_answering.py
"""
import json, os, re, signal, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-dock", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import png_rows, pixel  # noqa: E402
from launcher import ENTER, HELPER  # noqa: E402
from commands import READER, WRITER, Writer  # noqa: E402
from dock import FAKE_UNITS, NOTES, STARTED, Dock, Manager, within  # noqa: E402

CTRL, ESC, RIGHT = 29, 1, 106
STUCK = "menu-bar-stuck"
NAME = "menu-bar-app-menu-name"
WRITER_STARTED = "a" * 32
# The names of the apps as installed here: Notes is the dock's test entry.
WRITERS, NOTESS = "Writer", "Notes"
TITLE = re.compile(r"^menu-bar-app-menu-(-?\d+|name)$")
SHOTS = os.environ.get("KIT_JOB_FILES")


class Bar(Dock):
    """The dock's desktop, with the reader of the menus on the stand-in's bus."""

    def __init__(self, manager):
        stand = tempfile.mkdtemp(prefix="t662-", dir="/tmp")
        for program in (HELPER, READER):
            os.symlink(os.path.realpath(program), os.path.join(stand, os.path.basename(program)))
        super().__init__(compositor_env={"DBUS_SESSION_BUS_ADDRESS": manager.address, "XDG_CURRENT_DESKTOP": "Rouge",
                                         "ROUGE_COMPOSITOR_TEST_LATE_MS": "10000"},
                         env={"DBUS_SESSION_BUS_ADDRESS": manager.address, "KIT_SYSTEM_HELPER": os.path.join(stand, "kit-system"), "KIT_FAKE_UNITS": "/nonexistent"})

    def nodes(self):
        return within(self.tree() or {})

    def bar_places(self):
        """Where everything of the bar is, but the button and the menus."""
        return {n["id"]: n["bounds"] for n in self.nodes() if (n.get("id") or "").startswith("menu-bar")
                and not (n.get("id") or "").startswith(STUCK) and "-menu-row" not in n["id"] and not n["id"].endswith(("-menu", "-live"))}

    def titles(self):
        return [n for n in self.nodes() if TITLE.match(n.get("id") or "")]

    def disabled(self):
        return [n["label"] for n in self.titles() if "disabled" in (n.get("states") or [])]

    def ink(self):
        """The brightest pixel of the app's name in the bar: white on the black, or gray."""
        x, y, w, h = self.node(NAME)["bounds"]
        rows = png_rows(ask(self.ctl, {"cmd": "picture"})["png"])
        return max(pixel(rows, i, j)[0] for i in range(int(x) + 2, int(x + w) - 2) for j in range(int(y) + 4, int(y + h) - 4))

    def open_menus(self):
        return [n["id"] for n in self.nodes() if (n.get("id") or "").startswith("menu-bar-") and n["id"].endswith("-menu")]

    def click(self, id):
        x, y, w, h = self.node(id)["bounds"]
        ask(self.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def button(self):
        return self.node(STUCK)

    def says(self, label, timeout=10):
        wait_for(lambda: (self.button() or {}).get("label") == label, timeout, 0.05)
        return (self.button() or {}).get("label") == label

    def icons(self):
        """How many icons the button has: what of the app's icon is drawn inside it."""
        _, _, w, _ = self.button()["bounds"]
        # (Each icon is 16 points, with 6 between two, 6 at each side of the shape and 2 beside it.)
        return round((w - 10) / 22)

    def rows(self):
        """The menu's rows from the top: the value's words, what is said after them, whether disabled, and where."""
        found = [n for n in self.nodes() if (n.get("id") or "").startswith(f"{STUCK}-menu-") and n.get("role") == "menuitem"]
        return [(n.get("label"), n.get("description"), "disabled" in (n.get("states") or []), n["bounds"]) for n in sorted(found, key=lambda n: n["bounds"][1])]

    def has_rows(self, count):
        return bool(wait_for(lambda: len(self.rows()) == count, 5, 0.02))

    def open_button(self, count):
        self.click(STUCK)
        return self.has_rows(count)

    def drawn(self):
        return [ask(self.ctl, {"cmd": "frames"})["frames"]["drawn"], self.app.frames()]

    def rests(self):
        """Whether nothing is drawn for 2 s, but a minute that begins."""
        time.sleep(1.5)
        since, before = time.time(), self.drawn()
        time.sleep(2)
        after, until = self.drawn(), time.time()
        minutes = int(until // 60 - since // 60) * 3
        return all(0 <= a - b <= minutes for a, b in zip(after, before)), [before, after]


class App:
    """A process to stop and let go on again."""

    def __init__(self, process, window=None):
        self.p, self.window = process, window

    def stops(self):
        os.kill(self.p.pid, signal.SIGSTOP)

    def goes_on(self):
        os.kill(self.p.pid, signal.SIGCONT)
        if self.window is not None:
            # (The test client reads what waits for it as it is told something.)
            self.window.say("pings")


def pictures(d, name):
    if not SHOTS:
        return
    for scale in (1, 2):
        ask(d.ctl, {"cmd": "set_scale", "scale": scale})
        for look in ("light", "dark"):
            d.app.call("appearance", dark=look == "dark")
            time.sleep(1.5)
            with open(os.path.join(SHOTS, f"{name}-{look}-{scale}x.png"), "wb") as f:
                f.write(ask(d.ctl, {"cmd": "picture"})["png"])
    ask(d.ctl, {"cmd": "set_scale", "scale": 1})
    d.app.call("appearance", dark=False)
    time.sleep(1.5)


def run(d, manager, writer, notes):
    front, behind = App(writer.a.p), App(notes.p, notes)
    wait_for(lambda: d.node(f"dock-{WRITER}") is not None, 30, 0.05)
    d.press(WRITER)
    ready = bool(wait_for(lambda: d.front() == WRITER and len(d.titles()) == 3, 30, 0.05))
    time.sleep(1.5)
    rests, frames = d.rests()
    places, ink = d.bar_places(), d.ink()
    check("not-answering.none", ready and d.button() is None and d.disabled() == [] and rests, {"titles": [n.get("label") for n in d.titles()], "frames": frames, "front": d.front(), "disabled": d.disabled(), "windows": [(w["app_id"], w["focused"]) for w in ask(d.ctl, {"cmd": "windows"})["windows"]]})
    if not ready:
        return

    # The one in front, asked by a press on its menu.
    text = next(n["id"] for n in d.titles() if n.get("label") == "Text")
    front.stops()
    d.click(text)
    stuck = d.says(f"{WRITERS} is not answering")
    wait_for(lambda: len(d.disabled()) == 3 and d.open_menus() == [], 5, 0.05)
    time.sleep(0.5)
    words = [n.get("label") for n in d.nodes() if (n.get("id") or "").startswith("menu-bar") and "answering" in (n.get("label") or "") and not n["id"].startswith(STUCK)]
    gray = d.ink()
    check("not-answering.front-gray", stuck and sorted(d.disabled()) == sorted([WRITERS, "Text", "Edit"]) and ink > 180 and 50 < gray < 130 and d.open_menus() == [] and words == [],
          {"disabled": d.disabled(), "ink": [ink, gray], "open": d.open_menus(), "words": words})
    for title in (NAME, text):
        d.click(title)
    time.sleep(0.7)
    check("not-answering.press-does-nothing", d.open_menus() == [], {"open": d.open_menus()})

    button = d.button()
    # What stands at the bar's end, by the middle of the screen: the status and the clock. Neighbours'
    # targets lie over each other by 2 points, as everywhere at this end of the bar.
    ends = [bounds[0] for bounds in d.bar_places().values() if bounds[0] > 640 and bounds[2] < 640]
    check("not-answering.button", stuck and button is not None and d.icons() == 1 and bool(ends) and button["bounds"][0] + button["bounds"][2] <= min(ends) + 2.1,
          {"button": button and button["bounds"], "end": ends, "icons": button and d.icons()})
    during = d.bar_places()
    pictures(d, "front")

    front.goes_on()
    wait_for(lambda: d.button() is None and d.disabled() == [], 10, 0.05)
    d.press(WRITER)
    time.sleep(0.5)
    after, back = d.bar_places(), d.ink()
    d.click(text)
    opens = bool(wait_for(lambda: d.open_menus() != [], 5, 0.05))
    d.key(ESC)
    wait_for(lambda: d.open_menus() == [], 5, 0.05)
    check("not-answering.back", d.button() is None and d.disabled() == [] and back > 180 and opens, {"disabled": d.disabled(), "ink": back, "opens": opens})
    moved = {id: [places.get(id), during.get(id), after.get(id)] for id in places.keys() | during.keys() if not places.get(id) == during.get(id) == after.get(id)}
    check("not-answering.nothing-moves", len(places) >= 6 and any(b[0] > 640 for b in places.values()) and moved == {}, {"moved": moved, "compared": sorted(places)})

    # One behind, asked by a press on its icon in the dock.
    behind.stops()
    d.menu(NOTES)
    d.away(NOTES)
    d.press(WRITER)
    stuck = d.says(f"{NOTESS} is not answering")
    time.sleep(0.5)
    check("not-answering.behind", stuck and d.disabled() == [] and d.icons() == 1 and d.ink() > 180, {"disabled": d.disabled(), "button": (d.button() or {}).get("label")})

    front.stops()
    d.click(text)
    both = d.says(f"{WRITERS} and {NOTESS} are not answering")
    wait_for(lambda: len(d.disabled()) == 3, 5, 0.05)
    opened = d.open_button(2)
    rows = d.rows()
    check("not-answering.two", both and d.icons() == 2 and opened and [r[:3] for r in rows] == [("Force Quit", f"{WRITERS} is not answering", False), ("Force Quit", f"{NOTESS} is not answering", False)],
          {"button": (d.button() or {}).get("label"), "icons": d.button() and d.icons(), "rows": rows})
    pictures(d, "two")

    if not d.rows():
        d.open_button(2)
    before = d.rows()
    behind.goes_on()
    d.says(f"{WRITERS} is not answering")
    time.sleep(0.5)
    now = d.rows()
    check("not-answering.one-returns", len(before) == 2 and [r[3] for r in now] == [r[3] for r in before] and [r[2] for r in now] == [False, True],
          {"before": before, "now": now})
    d.key(ESC)
    wait_for(lambda: d.rows() == [], 5, 0.02)

    behind.stops()
    d.menu(NOTES)
    d.away(NOTES)
    d.press(WRITER)
    d.says(f"{WRITERS} and {NOTESS} are not answering")
    manager.called.clear()
    opened = d.open_button(2)
    if opened:
        x, y, w, h = d.rows()[1][3]
        ask(d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})
    heard = manager.hears(STARTED)
    check("not-answering.force-quit", opened and heard and not any(WRITER_STARTED in line or f"app-{WRITER}@" in line for line in manager.called), {"the_manager_was_told": manager.called})
    notes.close()
    manager.tells(NOTES, STARTED, "inactive")
    d.says(f"{WRITERS} is not answering")

    manager.called.clear()
    d.hold(CTRL, ESC)
    system = bool(wait_for(lambda: d.open_menus() == ["menu-bar-system-menu"], 5, 0.05))
    d.key(RIGHT)
    there = bool(wait_for(lambda: d.open_menus() == [f"{STUCK}-menu"], 5, 0.05))
    opened = d.open_menus()
    d.key(ENTER)
    heard = there and manager.hears(WRITER_STARTED)
    check("not-answering.keys", system and there and heard, {"system": system, "after_right": opened, "the_manager_was_told": manager.called})
    front.goes_on()
    writer.a.stop()
    manager.tells(WRITER, WRITER_STARTED, "inactive")
    wait_for(lambda: d.button() is None, 10, 0.05)
    d.over(600, 400)
    rests, frames = d.rests()
    check("not-answering.gone", d.button() is None and rests, {"button": d.button(), "frames": frames})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} not-answering: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    missing = [what for what, there in (("the stand-in for the service manager", FAKE_UNITS), ("the system helper", HELPER), ("rouge-menus", READER)) if not there]
    if missing:
        check("not-answering", False, f"not built: {', '.join(missing)}")
        return len(failures)
    manager, d, writer, notes = Manager(FAKE_UNITS), None, None, None
    try:
        manager.tells(NOTES, STARTED)
        manager.tells(WRITER, WRITER_STARTED)
        d = Bar(manager)
        d.install(WRITER, WRITERS, image=True)
        d.is_there()
        notes = d.open(NOTES)
        d.names(WRITER)
        writer = Writer(d, manager.address, {"key": "a", "isBold": True, "canErase": False})
        run(d, manager, writer, notes)
    finally:
        for thing in (notes, writer and writer.a):
            if thing is None:
                continue
            try:
                os.kill(thing.p.pid, signal.SIGCONT)
                thing.close() if hasattr(thing, "close") else thing.stop()
            except (OSError, ProcessLookupError):
                pass
        if d is not None:
            if failures:
                print(d.text()[-4000:], flush=True)
            d.stop("not-answering")
        manager.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
