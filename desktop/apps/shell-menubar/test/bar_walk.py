#!/usr/bin/env python3
"""The arrows along the whole menu bar (T1790), with the desktop's one program as it ships under our
compositor, a maximized window with a field in front, and a stand-in sound server: the system menu, the
menu under the app's name (T2537), the sound's menu and the clock's Control Center are the stops.
Control-Escape opens the first. The app here has no menus of its own (app_menus.py walks through those).

- `bar-walk.right`, `bar-walk.left`: each arrow closes the one before and opens the next, round at both
  ends: one is open at a time, the window has the keyboard at none, and the edge is in for the clock alone.
- `bar-walk.held`: an arrow held down goes one step. That is the display server's doing and none of ours: a
  surface gets no repeats of a key pressed before it had the keyboard. No fault of ours turns it red.
- `bar-walk.slider`: the sound's menu opens with no row chosen; Down chooses the volume, and then Left and
  Right move it and the menu stays.
- `bar-walk.column-goes-in`: in the Control Center Down goes to the first tile, and so does Tab; from then
  on Right goes to the next tile and not along the bar.
- `bar-walk.on-the-way`: an arrow, or Escape, 80 ms after the one that brings the Control Center is not lost,
  though the edge is still moving in.
- `bar-walk.escape`: from each of the three, and from inside the Control Center, the window has the keyboard
  again and what is typed goes to its field.
- `bar-walk.pointer`: opened by a press on the clock, the Control Center has the focus on its first tile.
- `bar-walk.after-a-press`: the arrows go along the bar as before once something on it was pressed, whatever
  the pointer rests on. The grab of the next menu was asked for with that old press, and refused.
- `bar-walk.pointer-keeps-the-end` (T3007): with the system menu or the name's open, the pointer on the items of
  the bar's end changes nothing. `.pointer-keeps-to-a-press-at-the-end`: with one of theirs open, the pointer on
  the mark, the name or another item changes nothing.
- `bar-walk.no-window`: once the window is closed the app's menu is gone, and the walk goes round without it.
- `bar-walk.reader`: what a screen reader is told over AT-SPI, at each: the menu's or the column's name, its
  place ("2 of 4") and what has the focus; and the bar's item says that it opens something and that it is
  open.

The desktop is the column's check's (../desktop/apps/shell-controls/test/column.py); without the compositor's binary all
of it is UNJUDGED, except on arm64 in the workflow, where a missing one is a FAIL. Linux:

    python3 ../desktop/apps/shell-menubar/test/bar_walk.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
sys.path.insert(0, os.path.join(KIT, "..", "desktop", "apps", "shell-controls", "test"))
import column  # noqa: E402 (it sets the paths to the rest)
from column import DOWN, ESC, LEFT, RIGHT, TAB, TILES, Column, ask, ask_ok, check, failures, wait_for, writes  # noqa: E402
from atspi import Client  # noqa: E402
from menubar import figure  # noqa: E402
from kitapp import find  # noqa: E402
from overlay_surfaces import assistive  # noqa: E402

CTRL, KEY_A = 29, 30
SYSTEM, SOUND, CLOCK = "menu-bar-system", "menu-bar-sound", "menu-bar-clock"
NAME = "menu-bar-app-menu-name"
CENTER = "control-center"
STOPS = [SYSTEM, NAME, SOUND, CLOCK]
# A person's two quick presses.
QUICK_S = 0.08
# Long enough for a menu that the pointer opens to be in the tree.
HOVER_S = 0.4
# States of AT-SPI (AtspiStateType).
EXPANDED, FOCUSED, HAS_POPUP = 10, 12, 42


class Walk:
    def __init__(self, c):
        self.c, self.d = c, c.d
        self.window = self.d.focused()

    def open(self):
        """The stops that are open now."""
        tree = self.d.tree()
        return [stop for stop, shown in ((SYSTEM, f"{SYSTEM}-menu"), (NAME, f"{NAME}-menu"), (SOUND, f"{SOUND}-menu"), (CLOCK, CENTER)) if find(tree, shown)]

    def comes(self, stop):
        """Waits until `stop` alone is open, and the edge is where it belongs. What there is instead, or None."""
        ok = wait_for(lambda: self.open() == [stop], 5, 0.02) and (self.c.is_in() if stop == CLOCK else self.c.is_back())
        return None if ok else {"wanted": stop, "open": self.open(), "beside": self.c.beside()}

    def start(self):
        """The system menu, by its key, from the window."""
        self.d.key(CTRL, "press")
        self.d.key(ESC)
        self.d.key(CTRL, "release")
        return self.comes(SYSTEM)

    def to(self, stop):
        """From the window to `stop`, by the arrows. What went wrong, or None."""
        wrong = self.start()
        for next_stop in STOPS[1:STOPS.index(stop) + 1]:
            if wrong:
                return wrong
            self.d.key(RIGHT)
            wrong = self.comes(next_stop)
        return wrong

    def node_of(self, stop):
        return self.d.node(CENTER if stop == CLOCK else f"{stop}-menu") or {}

    def typed(self):
        return (find(self.c.opened[0].tree(), "sh-field") or {}).get("value") or ""

    def is_shut(self):
        """Nothing is open, and the window has the keyboard."""
        return bool(wait_for(lambda: self.open() == [] and self.d.focused() == self.window, 5, 0.02)) and self.c.is_back()

    def escape(self):
        self.d.key(ESC)
        return self.is_shut()

    def seen(self):
        return {"open": self.open(), "window has the keyboard": self.d.focused() == self.window, "focused in the column": self.c.focused_in_column()}


def goes_round(w, name, code, order):
    seen = []
    wrong = w.start()
    for stop in order:
        if wrong:
            break
        w.d.key(code)
        wrong = w.comes(stop)
        seen.append((stop, w.d.focused()))
    check(name, not wrong and all(f == [] for _, f in seen), {"wrong": wrong, "seen": seen})
    w.escape()


def right_items(w):
    """The items of the bar's end that are drawn."""
    ids = (SOUND, CLOCK, "menu-bar-battery", "menu-bar-wifi", "menu-bar-bluetooth", "menu-bar-typing")
    return [id for id in ids if w.d.node(id)]


def hover(w, id):
    x, y, width, height = w.d.node(id)["bounds"]
    ask(w.d.ctl, {"cmd": "test_motion", "x": round(x + width / 2), "y": round(y + height / 2)})


def open_of_all(w):
    """As Walk.open, with the menus of the end's other items."""
    tree = w.d.tree()
    return w.open() + [id for id in right_items(w) if id not in STOPS and find(tree, f"{id}-menu")]


def pointer_stays_left(w):
    """With a menu of the start open, the pointer on an item of the end changes nothing; and the other way
    round, with a menu of the end open, nothing on either side opens under the pointer (T3007)."""
    items = right_items(w)
    changed = {}
    for stop in (SYSTEM, NAME):
        wrong = w.to(stop)
        for item in items:
            hover(w, item)
            time.sleep(HOVER_S)
            if wrong or open_of_all(w) != [stop]:
                changed[f"{stop} open, over {item}"] = wrong or open_of_all(w)
                wrong = w.to(stop) if w.escape() else w.seen()
        w.escape()
    check("bar-walk.pointer-keeps-the-end", not changed and len(items) >= 2, {"items": items, "changed": changed})

    changed = {}
    held = [item for item in items if item != CLOCK]
    for item in held:
        x, y, width, height = w.d.node(item)["bounds"]
        ask_ok(w.d.ctl, {"cmd": "test_click", "x": round(x + width / 2), "y": round(y + height / 2)})
        if not wait_for(lambda: open_of_all(w) == [item], 5, 0.02):
            changed[f"{item} did not open"] = open_of_all(w)
            continue
        for other in [SYSTEM, NAME, *items]:
            hover(w, other)
            time.sleep(HOVER_S)
            if open_of_all(w) != [item]:
                changed[f"{item} open, over {other}"] = open_of_all(w)
                break
        w.escape()
    check("bar-walk.pointer-keeps-to-a-press-at-the-end", not changed and bool(held), {"pressed": held, "changed": changed})


def reader(w):
    """The same over AT-SPI."""
    assistive(True)
    try:
        client = Client(w.d.pid())
        said = {}

        def heard(stop, name, item):
            """What there is of a stop on the bus: its menu's (or the column's) words, what has the focus, and its item's states."""
            nodes = client.walk()
            words = lambda n: (n["name"], client.prop(n["path"], "Accessible", "Description"))
            shown = [n for n in nodes if n["name"] == name and HAS_POPUP not in n["states"]]
            items = [n for n in nodes if n["name"] == item and HAS_POPUP in n["states"]]
            said[stop] = {"shown": [(n["role"], *words(n)) for n in shown], "focus": [n["name"] for n in nodes if FOCUSED in n["states"]],
                          "item": [(n["role"], EXPANDED in n["states"]) for n in items]}
            return said[stop]

        def tells(stop, name, place, focus, column=None):
            def ok():
                got = heard(stop, column or name, name)
                # A menu says its place as its description; the column, a dialog, in its name.
                return any(place in (n if column else d) for _, n, d in got["shown"]) and focus in got["focus"] and any(is_open for _, is_open in got["item"])
            return bool(wait_for(ok, 6, 0.1))

        wrong = w.start()
        told = [tells(SYSTEM, "System menu", "1 of 4", "Sleep")]
        w.d.key(RIGHT)
        wrong = wrong or w.comes(NAME)
        app = (w.d.node(NAME) or {}).get("label")
        told.append(tells(NAME, app, "2 of 4", f"Hide {app}"))
        w.d.key(RIGHT)
        wrong = wrong or w.comes(SOUND)
        told.append(tells(SOUND, "Volume 100%", "3 of 4", "Volume 100%"))
        w.d.key(RIGHT)
        wrong = wrong or w.comes(CLOCK)
        told.append(tells(CLOCK, "Controls and Notifications", "4 of 4", "Controls and Notifications, 4 of 4",
                           column="Controls and Notifications, 4 of 4"))
        check("bar-walk.reader", not wrong and all(told), {"told": told, "said": said, "wrong": wrong, **({} if all(told) else {"tree": client.tree()[:70]})})
        w.escape()
    except (LookupError, RuntimeError) as e:
        check("bar-walk.reader", False, {"error": str(e)})
    finally:
        assistive(False)


def run():
    c = Column(services=True)
    try:
        ready = bool(wait_for(lambda: c.d.node(CLOCK) and c.d.node(SOUND), 30)) and c.maximized()
        check("bar-walk.set-up", ready, {"clock": c.d.node(CLOCK), "sound": c.d.node(SOUND)})
        if not ready:
            return
        c.opened[0].action("sh-field", "focus")
        w = Walk(c)

        goes_round(w, "bar-walk.right", RIGHT, [NAME, SOUND, CLOCK, SYSTEM, NAME])
        goes_round(w, "bar-walk.left", LEFT, [CLOCK, SOUND, NAME, SYSTEM, CLOCK])

        wrong = w.start()
        w.d.key(RIGHT, "press")
        time.sleep(1.2)  # Past the delay and some of the repeats of a held key.
        w.d.key(RIGHT, "release")
        wrong = wrong or w.comes(NAME)
        check("bar-walk.held", not wrong, {"wrong": wrong, **w.seen()})
        w.escape()

        wrong, before = w.to(SOUND), len(writes(c.sound))
        w.d.key(DOWN)
        w.d.key(LEFT)
        moved = wait_for(lambda: [l for l in writes(c.sound)[before:] if l.startswith("set-volume")], 5)
        w.d.key(RIGHT)
        back = wait_for(lambda: writes(c.sound)[-1].endswith(" " + figure(1.0)), 5)
        check("bar-walk.slider", not wrong and bool(moved and back) and w.open() == [SOUND], {"wrong": wrong, "writes": writes(c.sound)[before:], **w.seen()})
        w.escape()

        went = {}
        for name, code in (("down", DOWN), ("tab", TAB)):
            wrong = w.to(CLOCK)
            at = wait_for(c.focused_in_column, 3, 0.05)
            w.d.key(code)
            first = wait_for(lambda: c.focused_in_column() == TILES[0], 3, 0.05)
            w.d.key(RIGHT)
            following = wait_for(lambda: c.focused_in_column() == TILES[1], 3, 0.05)
            went[name] = {"wrong": wrong, "at": at, "first": bool(first), "next": bool(following), **w.seen()}
            if name == "down":
                w.escape()
        check("bar-walk.column-goes-in", all(not g["wrong"] and g["at"] == CENTER and g["first"] and g["next"] and g["open"] == [CLOCK] for g in went.values()), went)
        inside = w.escape()

        on_the_way = {}
        for name, code in (("left", LEFT), ("escape", ESC)):
            wrong = w.start()
            w.d.key(LEFT)
            time.sleep(QUICK_S)
            w.d.key(code)
            wrong = wrong or (w.comes(SOUND) if code == LEFT else None if w.is_shut() else w.seen())
            on_the_way[name] = wrong
            if w.open():
                w.escape()
        check("bar-walk.on-the-way", not any(on_the_way.values()), on_the_way)

        left = {"from inside the column": inside}
        for stop in STOPS:
            wrong, before = w.to(stop), w.typed()
            shut = w.escape()
            w.d.key(KEY_A)
            left[stop] = not wrong and shut and bool(wait_for(lambda: w.typed() == before + "a", 3, 0.05))
        check("bar-walk.escape", all(left.values()), {**left, "field": w.typed()})

        c.press_clock()
        is_in = c.is_in()
        first = wait_for(lambda: c.focused_in_column() == TILES[0], 3, 0.05)
        check("bar-walk.pointer", is_in and bool(first), w.seen())
        w.escape()
        wrong = w.to(CLOCK)
        check("bar-walk.after-a-press", not wrong, {"wrong": wrong, **w.seen()})
        w.escape()

        pointer_stays_left(w)

        reader(w)

        ask_ok(c.d.ctl, {"cmd": "close", "id": c.windows()[0]["id"]})
        gone = bool(wait_for(lambda: c.d.node(NAME) is None, 5, 0.02))
        w.window = c.d.focused()
        check("bar-walk.no-window.set-up", gone and c.windows() == [], {"windows": c.windows()})
        goes_round(w, "bar-walk.no-window.right", RIGHT, [SOUND, CLOCK, SYSTEM])
        goes_round(w, "bar-walk.no-window.left", LEFT, [CLOCK, SOUND, SYSTEM])
    finally:
        if failures:
            print(c.d.text()[-3000:], flush=True)
        c.stop("bar-walk")


def main():
    if not os.access(column.COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("bar-walk.compositor", False, "no compositor, and this run must have one (arm64 in the workflow)")
        else:
            print("UNJUDGED bar-walk: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    try:
        run()
    except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
        check("bar-walk.ran-to-its-end", False, repr(e))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
