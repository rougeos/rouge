#!/usr/bin/env python3
"""The icon grid (src/iconGrid.tsx, T777) in a window under our compositor, with its pointer and
keyboard, in test/app/iconGrid.tsx. Command is the logo key there.

- the arrows go by one across a line and by a line up and down, into a shorter last line too, pass
  over a disabled item and keep the keyboard's item in view; Shift extends, Command adds;
- typing selects by name, a space typed with it; Space alone goes on to the window's command;
  Home, End and the page keys scroll and leave the selection;
- a press selects, a second opens what `isOpenable` allows, a press on a disabled item does nothing; a press on the empty
  ground clears, unless Command is held, and gives the grid the focus;
- the first frame of a grid, and each frame of a window made narrower or wider, has every item in view
  in the place that the grid's own width in that frame gives it, with the keyboard's item, or else the
  first one shown, still in view, and a name's field that is open from the start in its item; in a room narrower than one item, the item stands
  at the start and is cut at the grid's edge;
- a long name is cut in its middle and shown whole in a tooltip; a picture keeps its shape, and an
  item whose picture is missing shows its icon;
- of ten thousand items only those near the view are built, and a resize changes no record;
- a press on the empty ground that travels draws a rectangle and selects what it touches, live, the app
  told which change is the last; Shift adds, Command turns, Escape gives back; none from an item; the
  grid scrolls while the pointer is held at its top or bottom, or past them (T3181);
- in Arabic the left arrow goes on. The items still stand from the left there: the framework does not
  mirror a window yet (Q86);
- a screen reader hears a list of named options, each with its place among all of them, which are
  selected, shut and opened, over AT-SPI; the list says which is selected as it is entered and tells
  that another one is at each arrow (T2607). An item with a `description` (an app that is not
  installed) has it as the option's description, which follows the item, and another has none
  (T3248).

Linux, in the shard's session:

    python3 packages/components/test/icon_grid.py
"""
import os
import re
import signal
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
import caret as C  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find, ids  # noqa: E402
from reading import node, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "iconGrid.mjs")
SHOTS = os.path.join(KIT, "tests", "results", "icon-grid")
ACTION = "org.a11y.atspi.Action"
# The kernel's numbers of the keys.
CTRL, TAB, SHIFT, SPACE, LOGO = 29, 15, 42, 57, 125
ESCAPE = 1
HOME, UP, PAGEUP, LEFT, RIGHT, END, DOWN, PAGEDOWN = 102, 103, 104, 105, 106, 107, 108, 109
LETTERS = dict(zip("qwertyuiop", range(16, 26))) | dict(zip("asdfghjkl", range(30, 39))) | dict(zip("zxcvbnm", range(44, 51)))
LETTERS |= dict(zip("1234567890", range(2, 12))) | {" ": SPACE}
ENABLED, FOCUSED, SELECTED = 8, 12, 23
SELECTION = "org.a11y.atspi.Selection"
# An item of 64 points, and the grid's inset around the items (src/iconGrid.tsx).
WIDTH, INSET = 128, 8


def key_of(n):
    return f"n{n:05d}"


class Person:
    def __init__(self, app, control):
        self.app, self.control = app, control

    def ask(self, **request):
        reply = ask(self.control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")
        return reply

    def settle(self):
        self.app.inspect.idle(5)
        time.sleep(0.15)

    def key(self, code, held=None):
        if held:
            self.ask(cmd="test_key", code=held, state="press")
        self.ask(cmd="test_key", code=code)
        if held:
            self.ask(cmd="test_key", code=held, state="release")
        self.settle()

    def typed(self, text):
        time.sleep(1.2)  # past the time in which letters belong together
        for c in text:
            self.ask(cmd="test_key", code=LETTERS[c])
            time.sleep(0.05)
        self.settle()

    def window(self):
        return next(w for w in self.ask(cmd="windows")["windows"] if w["mapped"])

    def click_at(self, x, y, held=None, times=1):
        """At a point of the window's, past the time of a double press."""
        time.sleep(0.7)
        w = self.window()
        if held:
            self.ask(cmd="test_key", code=held, state="press")
        for _ in range(times):
            self.ask(cmd="test_click", x=int(w["x"] + x), y=int(w["y"] + y))
            time.sleep(0.05)
        if held:
            self.ask(cmd="test_key", code=held, state="release")
        self.settle()

    def rect(self, id):
        for _ in range(20):
            found = find(self.app.tree(), id)
            if found and found.get("bounds"):
                return found["bounds"]
            time.sleep(0.1)
        raise RuntimeError(f"no {id} in the tree")

    def click(self, n, held=None, times=1):
        x, y, w, h = self.rect(f"grid-{key_of(n)}")
        v = self.rect("grid")
        if not (y >= v[1] - 0.5 and y + h <= v[1] + v[3] + 0.5):
            raise RuntimeError(f"item {n} is not wholly in view: {[y, h]} in {v}")
        self.click_at(x + w / 2, y + 40, held, times)

    def point(self, x, y):
        w = self.window()
        self.ask(cmd="test_motion", x=int(w["x"] + x), y=int(w["y"] + y))

    def app_name(self, n):
        return node(self.app, f"grid-{key_of(n)}").get("label")

    def selected(self):
        return [int(k[1:]) for k in (out(self.app, "selected") or "").split(",") if k]

    def opened(self):
        return [int(k[1:]) for k in (out(self.app, "opened") or "").split(",") if k]

    def looks(self):
        return int(out(self.app, "looks"))

    def is_selected(self, name, *want):
        wait_for(lambda: self.selected() == list(want), 3)
        got = self.selected()
        check(f"icon-grid.{name}", got == list(want), {"selected": got, "wanted": list(want)})

    def items(self):
        """The built items by number: their bounds."""
        return {int(n["id"][6:]): n["bounds"] for n in walk(self.app.tree())
                if re.fullmatch(r"grid-n\d{5}", str(n.get("id"))) and n.get("bounds")}

    def shown(self):
        """The items wholly in view, in order."""
        v = self.rect("grid")
        return sorted(n for n, (x, y, w, h) in self.items().items() if y >= v[1] - 0.5 and y + h <= v[1] + v[3] + 0.5)

    def columns(self):
        items = self.items()
        top = min(b[1] for b in items.values())
        return sum(abs(b[1] - top) < 1 for b in items.values())

    def frames(self, act, of, line, is_new=False):
        """What each frame drawn from `act` on shows of a grid of `of` items in lines `line` points
        high: the grid's width, how many items a line has by that width, which items lie in view,
        and what is not where that width puts it. A grid that is new (`is_new`) is judged from the first
        frame that does not show the one before."""
        before = {n - 1 for n in self.items()} if is_new else None
        self.app.inspect.call("lists", record=True)
        act()
        self.settle()
        out = []
        for frame in self.app.inspect.call("lists", record=False)["drawn"]:
            nodes = frame["nodes"]
            items = {int(k[6:]) - 1: n["rect"] for k, n in nodes.items() if re.fullmatch(r"grid-n\d{5}", k) and not n["exiting"]}
            if set(items) == before:
                continue
            before = None
            if "grid-list" not in nodes:
                out.append({"width": 0, "columns": 0, "seen": [], "wrong": ["no grid"]})
                continue
            left, top, w, h = nodes["grid-list"]["rect"]
            columns = max(1, int((w - 2 * INSET) / WIDTH))
            share = (w - 2 * INSET) / columns
            wrong = []
            seen = []
            if items:
                # Where the list is scrolled to, from any one item: all the others follow.
                at = min(items)
                start = items[at][1] - at // columns * line
                for i in range(of):
                    y = start + i // columns * line
                    if y >= top + h or y + line - 8 <= top:
                        continue
                    x = left + INSET + i % columns * share + max(0, share - WIDTH) / 2
                    seen.append(i + 1)
                    is_there = i in items and abs(items[i][0] - x) <= 1 and abs(items[i][1] - y) <= 1
                    if not is_there:
                        wrong.append({"item": i + 1, "at": items.get(i, [None] * 2)[:2], "and not": [round(x, 1), round(y, 1)]})
            if not seen:
                wrong.append("no item in view")
            out.append({"width": w, "columns": columns, "seen": seen, "wrong": wrong, "field": nodes.get("grid-edit", {}).get("rect"), "items": items})
        return out

    def line(self):
        """How far one line is from the next."""
        return self.rect(f"grid-{key_of(1 + self.columns())}")[1] - self.rect(f"grid-{key_of(1)}")[1]

    def reset(self, set_name="base"):
        time.sleep(0.3)
        self.app.inspect.act("do-few")
        self.settle()
        if set_name != "few":
            self.app.inspect.act(f"do-{set_name}")
        self.settle()
        wait_for(lambda: self.items() and self.selected() == [], 5)

    def resize(self, by):
        """The window's width changed by `by` points, dragged at its corner with the desktop's
        keys held."""
        w = self.window()
        for code in (CTRL, LOGO):
            self.ask(cmd="test_key", code=code, state="press")
        x, y = w["x"] + w["width"] - 3, w["y"] + w["height"] - 3
        self.ask(cmd="test_button", x=x, y=y, state="press")
        for part in range(1, 9):
            self.ask(cmd="test_motion", x=x + by * part // 8, y=y)
            wait_for(lambda: self.window()["width"] == w["width"] + by * part // 8, 5)
        self.ask(cmd="test_button", x=x + by, y=y, state="release")
        for code in (CTRL, LOGO):
            self.ask(cmd="test_key", code=code, state="release")

    def button(self, x, y, state):
        """The pointer's button at a point of the window's."""
        w = self.window()
        self.ask(cmd="test_button", x=int(w["x"] + x), y=int(w["y"] + y), state=state)

    def told(self):
        return out(self.app, "told") or ""

    def sweep_box(self):
        # Read as drawn: the rectangle is no node of the accessibility tree.
        found = self.app.inspect.call("drawn", id="grid-sweep")
        return found and found.get("bounds")

    def press_at(self, at):
        time.sleep(0.7)  # past the time of a double press
        self.button(*at, "press")
        time.sleep(0.05)

    def drag_to(self, start, end, steps=6):
        for i in range(1, steps + 1):
            self.point(start[0] + (end[0] - start[0]) * i / steps, start[1] + (end[1] - start[1]) * i / steps)
            time.sleep(0.02)
        self.settle()

    def sweep(self, start, end, held=None, steps=6):
        """A press at `start` taken to `end` and let go."""
        if held:
            self.ask(cmd="test_key", code=held, state="press")
        self.press_at(start)
        self.drag_to(start, end, steps)
        self.button(*end, "release")
        if held:
            self.ask(cmd="test_key", code=held, state="release")
        self.settle()


def arrows(p):
    p.reset()
    cols = p.columns()
    check("icon-grid.lines.several-and-the-last-shorter", cols >= 3 and 38 % cols not in (0, cols - 1), {"columns": cols})
    p.click(1)
    p.is_selected("input-arrives.a-press-selects", 1)
    p.key(RIGHT)
    p.is_selected("arrows.across.right", 2)
    p.key(LEFT)
    p.is_selected("arrows.across.left", 1)
    p.key(DOWN)
    p.is_selected("arrows.down-a-line", 1 + cols)
    p.key(UP)
    p.is_selected("arrows.up-a-line", 1)
    p.click(cols)
    p.key(RIGHT)
    p.is_selected("arrows.across-the-end-of-a-line", cols + 1)
    p.click(6)
    p.key(RIGHT)
    p.is_selected("arrows.over-a-disabled-item", 8)
    for _ in range(38 // cols + 1):
        p.key(DOWN)
    bottom = p.selected()
    wait_for(lambda: bottom and bottom[0] in p.shown(), 3)
    check("icon-grid.arrows.the-item-stays-in-view", bool(bottom) and bottom[0] in p.shown(), {"selected": bottom, "shown": p.shown()})
    p.reset()
    p.typed("meadow")
    # From the fifth line down the shorter last line: under its missing places is its last item.
    lines = (38 - 1) // cols
    target = lines * cols  # the last place of the line before the last one, counted from 1
    # Bounded: with arrows that do not move, the check below says so and the part goes on.
    for key, short_of in ((DOWN, target - cols), (RIGHT, target)):
        for _ in range(40):
            at = p.selected()
            if not at or at[0] >= short_of:
                break
            p.key(key)
    p.is_selected("arrows.the-line-above-the-last", target)
    p.key(DOWN)
    p.is_selected("arrows.into-a-shorter-last-line", 38)


def modifiers(p):
    p.reset()
    cols = p.columns()
    p.click(1)
    p.key(DOWN, SHIFT)
    p.is_selected("shift.down-takes-a-line-in-reading-order", *range(1, 2 + cols))
    p.key(UP, SHIFT)
    p.is_selected("shift.back", 1)
    p.key(RIGHT, SHIFT)
    p.is_selected("shift.right", 1, 2)
    p.click(1)
    p.click(3, SHIFT)
    p.is_selected("shift.a-press-takes-the-range", 1, 2, 3)
    p.click(1)
    p.click(3, LOGO)
    p.is_selected("command.a-press-adds", 1, 3)
    p.click(3, LOGO)
    p.is_selected("command.a-press-takes-away", 1)


def typing(p):
    p.reset()
    p.typed("mea")
    p.is_selected("type.selects-by-name", 21)
    wait_for(lambda: 21 in p.shown(), 3)
    check("icon-grid.type.brings-it-into-view", 21 in p.shown(), p.shown())
    looks = p.looks()
    p.typed("item 22")
    p.is_selected("type.a-space-is-part-of-the-name", 22)
    check("icon-grid.type.a-space-in-a-name-is-no-command", p.looks() == looks, [looks, p.looks()])
    time.sleep(1.2)
    p.key(SPACE)
    wait_for(lambda: p.looks() == looks + 1, 3)
    check("icon-grid.space.reaches-the-window's-command", p.looks() == looks + 1 and p.selected() == [22], [p.looks(), p.selected()])


def scrolling(p):
    p.reset()
    p.click(1)
    first = p.shown()
    p.key(END)
    wait_for(lambda: 38 in p.shown(), 3)
    check("icon-grid.scroll.end", 38 in p.shown() and 1 not in p.shown() and p.selected() == [1], {"shown": p.shown(), "selected": p.selected()})
    p.key(HOME)
    wait_for(lambda: p.shown() == first, 3)
    check("icon-grid.scroll.home", p.shown() == first and p.selected() == [1], {"shown": p.shown(), "first": first})
    p.key(PAGEDOWN)
    wait_for(lambda: p.shown() != first, 3)
    down = p.shown()
    check("icon-grid.scroll.page-down", bool(down) and first[0] < down[0] <= first[-1] + p.columns() and p.selected() == [1], {"first": first, "then": down})
    p.key(PAGEUP)
    wait_for(lambda: p.shown() == first, 3)
    check("icon-grid.scroll.page-up", p.shown() == first and p.selected() == [1], {"shown": p.shown(), "first": first})


def presses(p):
    p.reset()
    p.click(2)
    p.is_selected("press.selects", 2)
    check("icon-grid.press.once-opens-nothing", p.opened() == [], p.opened())
    p.click(3, times=2)
    wait_for(lambda: p.opened() == [3], 3)
    check("icon-grid.press.twice-opens", p.opened() == [3] and p.selected() == [3], [p.opened(), p.selected()])
    p.click(11, times=2)
    p.is_selected("press.twice-on-one-that-opens-nothing-selects", 11)
    check("icon-grid.press.twice-on-one-that-opens-nothing", p.opened() == [3], p.opened())
    p.click(2, times=4)
    wait_for(lambda: p.opened() == [3, 2], 3)
    time.sleep(0.5)
    check("icon-grid.press.four-quick-presses-open-once", p.opened() == [3, 2], p.opened())
    p.click(3)
    p.click(7)
    p.is_selected("press.a-disabled-item-does-nothing", 3)
    a, b = p.rect(f"grid-{key_of(1)}"), p.rect(f"grid-{key_of(2)}")
    between = ((a[0] + a[2] + b[0]) / 2, a[1] + 40)
    check("icon-grid.empty.there-is-ground-between-two-items", b[0] - a[0] - a[2] >= 2, [a, b])
    p.click_at(*between, LOGO)
    p.is_selected("empty.with-command-keeps", 3)
    p.click_at(*between, SHIFT)
    p.is_selected("empty.with-shift-keeps", 3)
    p.click_at(*between)
    p.is_selected("empty.between-items-clears")
    p.click(2)
    p.key(TAB)
    p.key(RIGHT)
    p.is_selected("empty.tab-leaves-the-grid", 2)
    p.click_at(*between)
    p.key(RIGHT)
    p.is_selected("empty.gives-the-grid-the-focus", 1)
    p.reset("few")
    p.click(2)
    p.is_selected("empty.few.input-arrives", 2)
    v = p.rect("grid")
    low = max(y + h for x, y, w, h in p.items().values())
    check("icon-grid.empty.there-is-ground-below-the-lines", v[1] + v[3] - low > 40, [low, v])
    p.click_at(v[0] + v[2] / 2, (low + v[1] + v[3]) / 2)
    p.is_selected("empty.below-the-lines-clears")


def middle(b):
    return (b[0] + b[2] / 2, b[1] + 40)


def sweeping(p):
    p.reset("few")
    v = p.rect("grid")
    items = {n: p.rect(f"grid-{key_of(n)}") for n in range(1, 7)}
    cols = p.columns()
    # The ground below the second line, at the grid's end side; from there up and toward the start.
    ground = (v[0] + v[2] - 4, max(y + h for x, y, w, h in items.values()) + 60)
    check("icon-grid.sweep.there-is-ground-to-start-on", cols == 5 and ground[1] < v[1] + v[3], {"ground": ground, "grid": v, "columns": cols})
    p.press_at(ground)
    p.drag_to(ground, middle(items[4]))
    p.is_selected("sweep.selects-what-it-touches-while-held", 4, 5)
    box = p.sweep_box()
    at = middle(items[4])
    want = [at[0], at[1], ground[0] - at[0], ground[1] - at[1]]
    check("icon-grid.sweep.the-rectangle-goes-from-the-press-to-the-pointer", bool(box) and all(abs(a - b) <= 2 for a, b in zip(box, want)), {"drawn": box, "wanted": want})
    os.makedirs(SHOTS, exist_ok=True)
    p.app.inspect.call("snapshot", path=os.path.join(SHOTS, "sweep.png"))
    check("icon-grid.sweep.the-app-hears-each-change-as-not-final", set(p.told()) == {"s"}, p.told())
    p.drag_to(middle(items[4]), middle(items[1]))
    p.is_selected("sweep.grows-with-the-pointer", 1, 2, 3, 4, 5, 6)
    p.drag_to(middle(items[1]), middle(items[3]))
    p.is_selected("sweep.shrinks-with-it", 3, 4, 5)
    p.button(*middle(items[3]), "release")
    p.settle()
    check("icon-grid.sweep.the-release-is-told-as-final-once", p.told().endswith("F") and p.told().count("F") == 1, p.told())
    check("icon-grid.sweep.the-rectangle-goes-at-the-release", not p.sweep_box(), p.sweep_box())
    p.is_selected("sweep.stays-after-the-release", 3, 4, 5)
    # The keyboard goes on from the end of the sweep: upward, so from its first item. The arrow that
    # goes back is the other one in a language written from the right.
    p.key(RIGHT if p.language == "ar" else LEFT)
    p.is_selected("sweep.the-keyboard-goes-on-from-its-end", 2)

    p.click(1)
    p.sweep(ground, middle(items[4]), held=SHIFT)
    p.is_selected("sweep.with-shift-adds", 1, 4, 5)
    p.sweep(ground, middle(items[4]), held=LOGO)
    p.is_selected("sweep.with-command-takes-away", 1)
    p.sweep(ground, middle(items[4]), held=LOGO)
    p.is_selected("sweep.with-command-adds", 1, 4, 5)
    p.sweep(ground, middle(items[5]))
    p.is_selected("sweep.without-a-key-takes-its-own-alone", 5)

    p.click(2)
    p.press_at(ground)
    p.drag_to(ground, middle(items[3]))
    p.is_selected("sweep.escape.input-arrives", 3, 4, 5)
    p.ask(cmd="test_key", code=ESCAPE)
    p.settle()
    p.is_selected("sweep.escape-gives-back-what-was-selected", 2)
    check("icon-grid.sweep.escape.is-told-as-final", p.told().endswith("F") and not p.sweep_box(), [p.told(), p.sweep_box()])
    p.point(ground[0] - 100, ground[1])
    p.settle()
    p.button(ground[0] - 100, ground[1], "release")
    p.settle()
    p.is_selected("sweep.escape.the-release-changes-nothing", 2)

    # From an item it is that item's drag, not a sweep.
    p.click(6)
    p.press_at(middle(items[1]))
    p.drag_to(middle(items[1]), ground)
    check("icon-grid.sweep.none-from-an-item", not p.sweep_box() and set(p.selected()) <= {1, 6}, [p.sweep_box(), p.selected()])
    p.button(*ground, "release")
    p.settle()

    # Past the grid's own edge the rectangle stops at it.
    p.press_at(ground)
    p.drag_to(ground, (v[0] - 60, v[1] - 60))
    box = p.sweep_box()
    check("icon-grid.sweep.the-rectangle-stops-at-the-grid's-edge", bool(box) and box[0] >= v[0] - 1 and box[1] >= v[1] - 1, {"box": box, "grid": v})
    p.button(v[0], v[1], "release")
    p.settle()
    p.is_selected("sweep.over-everything", 1, 2, 3, 4, 5, 6)


def sweeping_disabled(p):
    p.reset()
    a, b = p.rect(f"grid-{key_of(6)}"), p.rect(f"grid-{key_of(8)}")
    p.press_at((p.rect("grid")[0] + 4, a[1] + 40))
    p.drag_to(middle(a), middle(b))
    p.button(*middle(b), "release")
    p.settle()
    got = p.selected()
    check("icon-grid.sweep.leaves-a-disabled-item-out", 6 in got and 8 in got and 7 not in got, got)


def sweeping_far(p):
    p.reset("many")
    cols, line = p.columns(), p.line()
    v = p.rect("grid")
    a, b = p.rect(f"grid-{key_of(1)}"), p.rect(f"grid-{key_of(2)}")
    start = ((a[0] + a[2] + b[0]) / 2, a[1] + 40)
    bottom = (v[0] + v[2] - 4, v[1] + v[3] - 2)
    p.click_at(*start)
    p.press_at(start)
    p.drag_to(start, bottom)
    first = p.selected()
    time.sleep(1.5)
    p.settle()
    later = p.selected()
    check("icon-grid.sweep.held-at-the-bottom-it-scrolls-and-selects-on", len(later) > len(first) + 3 * (cols - 1) and 1 not in p.shown(),
          {"at first": len(first), "later": len(later), "shown": p.shown()[:3]})
    # Every line passed is in it, in its columns: nothing was skipped.
    want = [n for n in range(1, max(later) + 1) if (n - 1) % cols >= 1 and n != 7]
    check("icon-grid.sweep.no-item-is-passed-over", later == want, {"got": len(later), "wanted": len(want), "missing": sorted(set(want) - set(later))[:8]})
    top = (bottom[0], v[1] + 2)
    p.drag_to(bottom, top)
    time.sleep(2.5)
    p.settle()
    check("icon-grid.sweep.held-at-the-top-it-scrolls-back", 1 in p.shown() and len(p.selected()) <= 2 * (cols - 1), {"selected": len(p.selected()), "shown": p.shown()[:3]})
    # Past the bottom, outside the window's own grid, as fast as at its edge.
    p.drag_to(top, (bottom[0], v[1] + v[3] + 80))
    time.sleep(1.0)
    p.button(bottom[0], v[1] + v[3] + 80, "release")
    p.settle()
    # How evenly the changes come while the edge scrolls: one a line, so at best a line's height over the
    # scroll's speed apart; a stall is a 95th far above the median.
    print(f"PACE icon grid, 10,000 items, ms between a sweep's changes (median, 95th, count): {out(p.app, 'pace')}", flush=True)
    after = p.shown()
    time.sleep(0.8)
    check("icon-grid.sweep.past-the-edge-scrolls-and-the-release-stops-it", after and after[0] > 5 * cols and p.shown() == after, {"shown": after[:3], "then": p.shown()[:3]})


def check_frames(name, frames, least, of_widths):
    """Every frame has its items in place; `of_widths` different widths at least were drawn."""
    wrong = [f for f in frames if f["wrong"]]
    check(f"icon-grid.{name}", len(frames) >= least and len({f["width"] for f in frames}) >= of_widths and not wrong,
          {"frames": len(frames), "widths": sorted({f["width"] for f in frames}), "columns": sorted({f["columns"] for f in frames}),
           "wrong frames": len(wrong), "first": wrong and {**wrong[0], "wrong": wrong[0]["wrong"][:3]}})


def first_frame(p):
    p.reset()
    line = p.line()
    for by in (0, -260):
        if by:
            p.resize(by)
        for name, of in (("few", 6), ("base", 38), ("many", 10000)):
            p.reset("many" if name == "few" else "few")
            frames = p.frames(lambda: p.app.inspect.act(f"do-{name}"), of, line, is_new=True)
            check_frames(f"first-frame.{name}-at-{int(p.rect('grid')[2])}", frames, 1, 1)
    p.resize(260)


def narrow(p):
    p.reset()
    frames = p.frames(lambda: p.app.inspect.act("do-narrow"), 6, p.line(), is_new=True)
    check_frames("narrow.first-frame", frames, 1, 1)
    # Selected, the long name's shape is as wide as the item, and so crosses the edge.
    p.click(3)
    p.is_selected("narrow.a-press-selects", 3)
    p.point(2, 2)
    path = os.path.join(SHOTS, "narrow.png")
    p.app.inspect.call("snapshot", path=path)
    w, h, rows = C.read_png(path)
    scale = w / p.window()["width"]
    left, _, wide, _ = p.rect("grid")
    x, y, across, high = p.rect(f"grid-{key_of(3)}")
    edge, ground = left + wide, rows[round((y + high / 2) * scale)][round((left + wide + 80) * scale)]

    def drawn(a, b):
        return sum(max(abs(px[i] - ground[i]) for i in range(3)) > 8 for r in rows[round(y * scale):round((y + high) * scale)] for px in r[round(a * scale):round(b * scale)])

    check("icon-grid.narrow.cut-at-the-edge", x + WIDTH > edge + 20 and drawn(edge - 4, edge - 1) > 20 and drawn(edge, edge + 60) == 0,
          {"item": [x, across], "edge": edge, "inside": drawn(edge - 4, edge - 1), "outside": drawn(edge, edge + 60)})


def width(p):
    p.reset()
    cols, line = p.columns(), p.line()
    p.typed("meadow")
    wait_for(lambda: 21 in p.shown(), 3)
    for name, by in (("narrower", -260), ("wider", 260)):
        was = p.columns()
        frames = p.frames(lambda: p.resize(by), 38, line)
        # Asked as soon as the resize is drawn: a grid that learned its columns late would go by the old line.
        p.key(DOWN)
        now = p.columns()
        check(f"icon-grid.width.{name}.other-lines", now != was, [was, now])
        p.is_selected(f"width.{name}.the-arrows-go-by-the-new-line", 21 + now)
        check_frames(f"width.{name}.each-frame-has-its-own-lines", frames, 8, 8)
        without = [f["width"] for f in frames if 21 not in f["seen"]]
        check(f"icon-grid.width.{name}.the-cursor-is-in-view-in-each-frame", bool(frames) and not without, {"frames": len(frames), "without it at": without})
        p.key(UP)
        p.is_selected(f"width.{name}.and-back", 21)
    check("icon-grid.width.back-to-the-first-lines", p.columns() == cols, [cols, p.columns()])
    # All six are in view at both widths: only the number in a line changes.
    p.reset("few")
    p.click(1)
    p.resize(-260)
    p.key(DOWN)
    p.is_selected("width.all-in-view.the-arrows-go-by-the-new-line", 1 + p.columns())
    p.resize(260)
    # Without a keyboard's item in view, what was first in view stays.
    p.reset()
    p.app.inspect.call("scroll", id="grid-list", y=430)
    time.sleep(0.5)
    v = p.rect("grid")
    first = min(n for n, (x, y, w, h) in p.items().items() if y + h > v[1] + 1)
    frames = p.frames(lambda: p.resize(-260), 38, line)
    without = [f["width"] for f in frames if first not in f["seen"]]
    check("icon-grid.width.the-first-shown-is-in-view-in-each-frame", first > 12 and len(frames) >= 8 and not without, {"first": first, "frames": len(frames), "without it at": without})
    p.resize(260)


def edited(p):
    p.reset()
    line = p.line()
    p.reset("few")
    frames = p.frames(lambda: p.app.inspect.act("do-edit"), 38, line, is_new=True)
    check_frames("edit.first-frame", frames, 1, 1)

    def has_field(f):
        item, field = f["items"].get(19), f["field"]
        return 20 in f["seen"] and bool(item and field) and all(item[i] - 4 <= field[i] and field[i] + field[i + 2] <= item[i] + item[i + 2] + 4 for i in (0, 1))

    without = [[f["items"].get(19), f["field"]] for f in frames if not has_field(f)]
    check("icon-grid.edit.first-frame.the-field-is-in-its-item", bool(frames) and not without, {"frames": len(frames), "not so": len(without), "first": without[:1]})


def names_and_pictures(p):
    p.reset()
    p.point(2, 2)

    def shot(n):
        path = os.path.join(SHOTS, f"item-{n}.png")
        p.app.inspect.call("snapshot", path=path, id=f"grid-{key_of(n)}")
        return C.read_png(path)

    # Two names that differ in their last figure alone, one under the other: cut at the end, they
    # would be drawn alike.
    cols = p.columns()
    three, other = shot(3), shot(3 + 2 * cols)
    apart = sum(max(abs(x[i] - y[i]) for i in range(3)) > 8 for r, s in zip(three[2], other[2]) for x, y in zip(r, s))
    check("icon-grid.name.cut-in-the-middle", cols == 5 and three[:2] == other[:2] and apart > 3, {"pixels_apart": apart, "columns": cols})
    x, y, w, h = p.rect(f"grid-{key_of(3)}")
    p.point(x + w / 2, y + h - 20)
    want = "Quarterly Figures and Forecast for the Northern Region, Final Version 3.xlsx"
    wait_for(lambda: node(p.app, "grid-tip").get("label") == want, 4)
    check("icon-grid.name.tooltip-shows-it-whole", node(p.app, "grid-tip").get("label") == want, node(p.app, "grid-tip"))
    p.point(2, 2)
    x, y, w, h = p.rect(f"grid-{key_of(2)}")
    p.point(x + w / 2, y + 90)
    time.sleep(1.5)
    check("icon-grid.name.no-tooltip-for-a-whole-one", not node(p.app, "grid-tip"), node(p.app, "grid-tip"))
    p.point(2, 2)

    # The picture is one red, which nothing else of an item is: its box is where the red is.
    def red(pic):
        return [(x, y) for y, r in enumerate(pic[2]) for x, px in enumerate(r) if px[0] > 170 and px[1] < 90 and px[2] < 90]

    scale = shot(8)[0] / p.rect(f"grid-{key_of(8)}")[2]
    at = red(shot(8))
    size = [(max(v) - min(v) + 1) / scale for v in zip(*at)] if at else [0, 0]
    check("icon-grid.picture.keeps-its-shape", 60 <= size[0] <= 64 and 28 <= size[1] <= 32, {"points": size})
    pic = shot(9)
    box = [r[round((pic[0] / scale - 64) / 2 * scale):round((pic[0] / scale + 64) / 2 * scale)] for r in pic[2][round(8 * scale):round(72 * scale)]]
    ground = box[0][0]
    inked = sum(max(abs(px[i] - ground[i]) for i in range(4)) > 40 for r in box for px in r)
    check("icon-grid.picture.missing-shows-its-icon", inked > 100 and not red(pic), {"pixels_inked": inked, "red": len(red(pic))})


def large(p):
    p.reset("many")
    cols, line = p.columns(), p.line()
    built = len(p.items())
    check("icon-grid.many.only-near-the-view-is-built", 0 < built < 100, {"built": built, "of": 10000})
    p.click(1)
    p.key(END)
    wait_for(lambda: 10000 in p.shown(), 5)
    built = len(p.items())
    check("icon-grid.many.end-reaches-the-last", 10000 in p.shown() and built < 100, {"built": built, "shown": p.shown(), "columns": cols})
    # The lines in view, and at most two more.
    p.app.inspect.call("scroll", id="grid-list", y=60000)
    p.settle()

    def told():
        n, first = out(p.app, "view").split(":")
        return list(range(int(first[1:]), int(first[1:]) + int(n))) if first else []

    wait_for(lambda: set(p.shown()) <= set(told()), 3)
    shown = p.shown()
    check("icon-grid.many.the-app-hears-what-is-in-view", bool(shown) and shown[0] > 1000 and set(shown) <= set(told()) and len(told()) <= len(shown) + 4 * cols,
          {"shown": [shown[0], shown[-1]], "told": out(p.app, "view")})

    def keys_read():
        return next(n["keys"] for n in p.app.inspect.call("lists")["lists"] if n["id"] == "grid-list")

    # The core reads every item's key again when a record changes.
    before = keys_read()
    frames = p.frames(lambda: p.resize(-260), 10000, line)
    check_frames("many.each-frame-has-its-own-lines", frames, 8, 8)
    after, built = keys_read(), len(p.items())
    check("icon-grid.many.a-resize-changes-no-record", before > 0 and after - before < 10000 and 0 < built < 100, {"keys read": [before, after], "built": built})
    p.resize(260)


def right_to_left(p):
    p.reset()
    p.click(1)
    p.key(LEFT)
    p.is_selected("rtl.left-goes-on", 2)


def reader(p):
    p.reset()
    p.click(2)
    c = Client(p.app.p.pid)
    time.sleep(1.0)

    def names(n):
        return re.findall(r"\('([^']*)', '[^']*', '[^']*'\)", c.call(n["path"], f"{ACTION}.GetActions"))

    def cell(name):
        found = [n for n in c.walk() if n["name"] == name]
        return found[0] if found else None

    grid = cell("Files")
    one, two, locked = cell("Item 1"), cell("Item 2"), cell("Locked")
    said = [n and {k: n[k] for k in ("role", "name", "states")} for n in (grid, one, two, locked)]
    # AT-SPI's numbers for a list box and a list's item.
    check("icon-grid.reader.a-list-of-named-options", bool(grid and one and two) and [grid["role"], one["role"]] == ["98", "32"], said)
    # "13 of 38", from the options themselves, also of those a list of ten thousand never builds.
    def places(n=13, of=38):
        item = cell(p.app_name(n))
        said = item and dict(re.findall(r"'(posinset|setsize)': '(\d+)'", c.call(item["path"], "org.a11y.atspi.Accessible.GetAttributes")))
        return said == {"posinset": str(n), "setsize": str(of)}, {"said": said}

    check("icon-grid.reader.an-option-says-its-place", *places())
    p.resize(-260)
    p.settle()
    check("icon-grid.reader.and-the-same-after-a-resize", *places())
    p.resize(260)
    p.settle()

    def selected():
        count = int(re.findall(r"<(?:int32 )?(\d+)>", c.prop(grid["path"], "Selection", "NSelectedChildren"))[0])
        paths = [re.findall(r"'(/[^']*)'", c.call(grid["path"], f"{SELECTION}.GetSelectedChild", str(i)))[0] for i in range(count)]
        return [n["name"] for path in paths for n in c.walk() if n["path"] == path]

    def told(name, act):
        with c.events() as heard:
            act()
        lines = [l for l in heard.lines if l.startswith(grid["path"] + ":") and "SelectionChanged" in l]
        return bool(lines) and selected() == [name], {"selected": selected(), "told": lines}

    # Orca asks the list that has the focus what is selected in it.
    p.key(TAB)
    p.key(TAB, SHIFT)
    check("icon-grid.reader.entry-finds-the-selected-item", FOCUSED in cell("Files")["states"] and selected() == ["Item 2"], selected())
    check("icon-grid.reader.right-tells-the-next-item", *told(p.app_name(3), lambda: p.key(RIGHT)))
    check("icon-grid.reader.left-tells-it-too", *told("Item 2", lambda: p.key(LEFT)))
    check("icon-grid.reader.selected-is-said", bool(one and two) and SELECTED in two["states"] and SELECTED not in one["states"], said)
    check("icon-grid.reader.a-disabled-one-is-said", bool(locked and one) and ENABLED not in locked["states"] and ENABLED in one["states"], said)
    plain = cell("Read me.txt")
    check("icon-grid.reader.open-is-not-offered-for-what-opens-nothing", bool(plain) and "Open" not in names(plain), plain and names(plain))
    offered = names(one) if one else []
    check("icon-grid.reader.open-is-offered", "Open" in offered, offered)
    if "Open" in offered:
        c.call(one["path"], f"{ACTION}.DoAction", str(offered.index("Open")))
    wait_for(lambda: p.opened() == [1], 3)
    check("icon-grid.reader.open-opens-and-selects", p.opened() == [1] and p.selected() == [1], [p.opened(), p.selected()])
    p.app.inspect.act("do-edit")
    p.settle()
    check("icon-grid.reader.one-whose-name-is-edited-says-its-place-too", *places(20))
    p.reset("many")
    time.sleep(0.5)
    check("icon-grid.reader.a-list-of-many-says-them-all", *places(2, 10000))
    described(p, c)


def described(p, c):
    """An app that is not installed: its words are the option's description, after its name (T3248)."""
    p.app.inspect.act("do-apps")
    p.settle()

    def heard(name):
        for _ in range(20):
            found = [n for n in c.walk() if n["name"] == name]
            if found:
                return c.prop(found[0]["path"], "Accessible", "Description")
            time.sleep(0.1)
        return None

    def both(name, writer, sketch):
        wait_for(lambda: p.app.tree() and [heard("Writer"), heard("Sketch")] == [writer, sketch], 3)
        said = {"Writer": heard("Writer"), "Sketch": heard("Sketch")}
        check(f"icon-grid.reader.{name}", said == {"Writer": writer, "Sketch": sketch}, said)

    # gdbus prints the property as a variant.
    both("an-absent-app-is-described-and-no-other", "(<''>,)", "(<'Uninstalled, data kept'>,)")
    p.app.inspect.act("do-install")
    p.settle()
    both("the-description-follows-the-item", "(<'Installing'>,)", "(<''>,)")


def main():
    if not os.path.exists(BUNDLE):
        check("icon-grid.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED icon-grid: no compositor at {COMPOSITOR}", flush=True)
        return 0
    os.makedirs(SHOTS, exist_ok=True)
    assistive(True)
    place = tempfile.mkdtemp(prefix="ig-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    env.pop("XKB_DEFAULT_LAYOUT", None)
    log_path = os.path.join(place, "compositor.log")
    log = open(log_path, "w")
    compositor = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", "1100x800", "--renderer", "pixman", "--socket", "icon-grid", "--control",
         "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
    app = None
    try:
        control = os.path.join(place, "icon-grid.control")
        wait_for(lambda: os.path.exists(control))
        # A language is taken only with a catalog beside the bundle; an empty one keeps the English words.
        locales = os.path.splitext(BUNDLE)[0] + ".locales"
        os.makedirs(locales, exist_ok=True)
        with open(os.path.join(locales, "ar.json"), "w") as f:
            f.write('{"messages":{}}')
        for language, parts in (("en", (arrows, modifiers, typing, scrolling, presses, sweeping, sweeping_disabled, sweeping_far, first_frame, narrow, width, edited, names_and_pictures, large, reader)), ("ar", (right_to_left, sweeping))):
            app = App(bundle=BUNDLE, size="700x560", n=0, painter="cpu", cwd=KIT,
                      env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "icon-grid", "XDG_CURRENT_DESKTOP": "Rouge", "KIT_LANG": language,
                           "KIT_WATCH_DRAWN": "grid-list,grid-n*,grid-edit,grid-sweep"})
            app.wait_first_frame(30)
            app.wait_sockets()
            app.inspect.idle(5)
            person = Person(app, control)
            person.language = language
            for part in parts:
                try:
                    part(person)
                except Exception as e:  # noqa: BLE001
                    check(f"icon-grid.{part.__name__}", False, {"error": repr(e)[:800]})
            app.stop()
            app = None
    finally:
        if app:
            app.stop()
        compositor.send_signal(signal.SIGTERM)
        compositor.wait(10)
        log.close()
        assistive(False)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
