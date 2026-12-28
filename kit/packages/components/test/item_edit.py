#!/usr/bin/env python3
"""A name edited in its place (`edit` of `IconGrid` and `List`, cellField.tsx; T2382), under our
compositor with its pointer and keyboard, in test/app/itemEdit.tsx. The grid and the list alike,
and do what the table does (table_edit.py):

  - Return on a selected item opens the field with the name's stem selected, in the name's place,
    and nothing moves; the letters and spaces typed go to it, select nothing else and run no
    command; Return commits once, and the control has the focus again; Escape cancels;
  - a refused Return and a refused press, on another item or on the empty ground, keep the draft,
    the focus and the selection, with the reason drawn under the field; an accepted press commits
    once; Tab commits once;
  - the item moved by others, to another line or far out of view, the list scrolled and the window
    made narrower: the field stays with its item, with its draft and the focus, and nothing is
    committed; the reason hides while the item is out of view;
  - an item out of view is brought into view as its edit starts;
  - a press on another item or on the empty ground with the edited item far out of view ends the
    edit as it does in view: the name is kept, or refused and brought back with its reason;
  - the item removed: the field goes, nothing is committed, and the control has the focus;
  - items named by their names, as files are: after a new name the item is selected in its new
    place and the arrows go on from there.

Linux, in the shard's session:

    python3 packages/components/test/item_edit.py
"""
import os
import signal
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import caret as C  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from icon_grid import DOWN, END, LETTERS, LOGO, PAGEDOWN, RIGHT, SHIFT, TAB, UP, Person  # noqa: E402
from kitapp import App, find  # noqa: E402
from reading import bounds, focused, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "itemEdit.mjs")
SHOTS = os.path.join(KIT, "tests", "results", "item-edit")
RETURN, ESCAPE, BACKSPACE, DOT = 28, 1, 14, 52
KEYS = LETTERS | {".": DOT}
SIZE = (700, 560)


class Editor:
    """The person, at the view named `c`: "grid", "list" or "rows"."""

    def __init__(self, person):
        self.p, self.a, self.c = person, person.app, "grid"

    def check(self, name, cond, detail=None):
        check(f"item-edit.{self.c}.{name}", cond, detail)

    def show(self, view, *then):
        self.c = view
        for button in (f"do-{view}", *then):
            self.a.inspect.act(button)
            self.p.settle()
        wait_for(lambda: bounds(self.a, self.item(1)) or bounds(self.a, f"{view}-apple.txt"), 5)
        time.sleep(0.3)

    def item(self, n):
        return f"{self.c}-n{n:02d}"

    def field(self):
        return f"{self.c}-edit"

    def value(self):
        """The field's text; None without a field."""
        n = find(self.a.tree(), self.field())
        for x in walk(n) if n else []:
            if "value" in x:
                return x["value"]
        return None

    def state(self):
        return {k: out(self.a, k) for k in ("commits", "refusals", "cancels", "renames", "closes", "looks", "selected")}

    def has_focus(self):
        return focused(self.a) == [self.c]

    def keeps(self, want):
        """The field with this draft and the focus."""
        return bool(wait_for(lambda: self.value() == want, 3)) and focused(self.a) == [self.field()]

    def seen(self):
        return {"value": self.value(), "focused": focused(self.a), **self.state()}

    def typed(self, text):
        for ch in text:
            self.p.ask(cmd="test_key", code=KEYS[ch])
            time.sleep(0.05)
        self.p.settle()

    def click(self, id, times=1):
        x, y, w, h = self.p.rect(id)
        # An item of the grid is pressed on its icon, anything else in its middle.
        self.p.click_at(x + w / 2, y + (30 if id.startswith("grid-") and h > 60 else h / 2), times=times)

    def start(self, id):
        self.click(id)
        self.p.key(RETURN)
        wait_for(lambda: self.value() is not None and focused(self.a) == [self.field()], 3)

    def end(self, code=RETURN):
        self.p.key(code)
        wait_for(lambda: self.value() is None, 3)

    def inside(self, inner, outer, slack=1.0):
        a, b = bounds(self.a, inner), bounds(self.a, outer)
        return bool(a and b and a[0] >= b[0] - slack and a[0] + a[2] <= b[0] + b[2] + slack and a[1] >= b[1] - slack and a[1] + a[3] <= b[1] + b[3] + slack), [a, b]

    def scroll(self, y):
        self.a.inspect.call("scroll", id=f"{self.c}-list", y=y)
        time.sleep(0.5)

    def in_view(self, id):
        a, v = bounds(self.a, id), bounds(self.a, self.c)
        return bool(a and v and a[1] >= v[1] - 0.5 and a[1] + a[3] <= v[1] + v[3] + 0.5), [a, v]

    def red(self, name):
        """The danger color in a picture of the window, in points: every pixel of it."""
        path = os.path.join(SHOTS, f"{self.c}-{name}.png")
        self.p.point(2, 2)
        time.sleep(0.3)
        self.a.inspect.snapshot(path)
        width, _, px = C.read_png(path)
        scale = width / SIZE[0]
        return [(x / scale, y / scale) for y, row in enumerate(px) for x, p in enumerate(row)
                if p[0] - p[1] > 50 and p[0] - p[2] > 50 and p[1] - p[2] < 40]

    def icon(self, name):
        """The pixels of the second item's icon."""
        path = os.path.join(SHOTS, f"{self.c}-icon-{name}.png")
        self.p.point(2, 2)
        time.sleep(0.3)
        self.a.inspect.call("snapshot", path=path, id=self.item(2))
        width, height, px = C.read_png(path)
        scale = width / bounds(self.a, self.item(2))[2]
        if self.c == "grid":
            left, right, bottom = width // 2 - int(30 * scale), width // 2 + int(30 * scale), int(70 * scale)
        else:
            left, right, bottom = 0, int(22 * scale), height
        return [tuple(p) for row in px[:bottom] for p in row[left:right]]

    def said(self):
        return [n["label"] for n in walk(self.a.tree()) if n.get("role") == "status" and n.get("label") and not (n.get("id") or "").startswith("out-")]


def by_keys(e, view):
    e.show(view)
    c = view
    others = [e.item(n) for n in (1, 4, 8)]
    e.click(e.item(2))
    e.check("input-arrives", wait_for(lambda: out(e.a, "selected") == "n02", 3) and e.has_focus(), e.seen())
    was = [bounds(e.a, i) for i in others]
    drawn = e.icon("closed")
    e.p.key(RETURN)
    wait_for(lambda: e.value() is not None, 3)
    e.check("return.opens", e.value() == "item 2.txt" and focused(e.a) == [e.field()], e.seen())
    e.check("open.nothing-moves", [bounds(e.a, i) for i in others] == was, [was, [bounds(e.a, i) for i in others]])
    ok, at = e.inside(e.field(), e.item(2), 4)
    e.check("open.the-field-is-in-the-item", ok, at)
    # The folder's drawing has no name in the tree: its place is read from pictures.
    now = e.icon("open")
    e.check("open.the-drawn-icon-stays", len(set(drawn)) > 20 and len(set(now)) > 20, {"colors": [len(set(drawn)), len(set(now))], "changed": sum(x != y for x, y in zip(drawn, now))})
    e.typed("report")
    e.check("typing.replaces-the-stem", e.keeps("report.txt"), e.seen())
    e.typed(" item 9")
    s = e.state()
    e.check("typing.selects-nothing-and-runs-nothing", e.keeps("report item 9.txt") and s["selected"] == "n02" and s["looks"] == "0" and s["renames"] == "1", e.seen())
    for code, held in ((UP, None), (DOWN, None), (PAGEDOWN, None), (DOWN, SHIFT), (DOWN, LOGO), (UP, LOGO)):
        e.p.key(code, held)
    e.check("typing.moving-keys-stay-in-the-field", e.keeps("report item 9.txt") and e.state()["selected"] == "n02", e.seen())
    e.end()
    s = e.state()
    e.check("return.commits-once", e.value() is None and s["commits"] == "n02:report item 9.txt" and s["renames"] == "1", s)
    e.check("return.focus-is-the-controls", e.has_focus() and s["selected"] == "n02", e.seen())
    e.p.key(RIGHT if c == "grid" else DOWN)
    e.check("return.the-keyboard-goes-on", bool(wait_for(lambda: out(e.a, "selected") == "n03", 3)), out(e.a, "selected"))

    e.start(e.item(5))
    e.typed("never")
    e.end(ESCAPE)
    s = e.state()
    e.check("escape.cancels", e.value() is None and s["cancels"] == "1" and s["commits"] == "n02:report item 9.txt" and s["closes"] == "0", s)
    e.check("escape.focus-and-selection-stay", e.has_focus() and s["selected"] == "n05", e.seen())

    e.start(e.item(5))
    e.typed("kept")
    x, y, w, h = e.p.rect(e.field())
    e.p.click_at(x + w - 3, y + h / 2)
    time.sleep(0.4)
    s = e.state()
    e.check("press-in-the-field.keeps-it", e.value() == "kept.txt" and focused(e.a) == [e.field()] and s["selected"] == "n05" and s["commits"] == "n02:report item 9.txt", e.seen())
    e.p.key(TAB)
    wait_for(lambda: e.value() is None, 3)
    s = e.state()
    e.check("tab.commits-once", e.value() is None and s["commits"] == "n02:report item 9.txt,n05:kept.txt" and s["selected"] == "n05", e.seen())


def refused(e, view):
    e.show(view)
    e.start(e.item(5))
    check_quiet = e.red("no-reason")
    e.typed("taken")
    e.p.key(RETURN)
    wait_for(lambda: out(e.a, "refusals") == "1", 3)
    e.check("refused-return.keeps-all", e.keeps("taken.txt") and e.state()["selected"] == "n05" and e.state()["commits"] == "", e.seen())
    x, y, w, h = e.p.rect(e.field())
    red = e.red("reason")
    under = [(px, py) for px, py in red if y + h + 3 < py < y + h + 40]
    # The sign: under the field, at its start in a list and left of its middle under a centered name.
    left = min((px for px, _ in under), default=None)
    ok = left is not None and (x - 8 <= left <= x + 40 if view != "grid" else x + w / 2 - 150 <= left < x + w / 2)
    e.check("refused.the-reason-is-under-the-field", not check_quiet and len(under) > 10 and ok, {"quiet": len(check_quiet), "under": len(under), "sign": left, "field": [x, y, w, h]})
    e.check("refused.the-reason-is-said", "Name already in use." in e.said(), e.said())
    # Just out of view, where the row and its field are still built.
    ix, iy, iw, ih = e.p.rect(e.item(5))
    e.scroll(iy - e.p.rect(view)[1] + ih + 3)
    built = bounds(e.a, e.field())
    gone = e.red("refused-just-out")
    e.check("refused.the-reason-hides-just-out-of-view", bool(built) and not gone, {"field": built, "red": len(gone)})
    e.scroll(0)
    e.click(e.item(9))
    wait_for(lambda: out(e.a, "refusals") == "2", 3)
    time.sleep(0.4)
    s = e.state()
    e.check("refused-press.selects-nothing", s["refusals"] == "2" and s["selected"] == "n05" and e.keeps("taken.txt"), e.seen())
    e.typed("k")
    e.check("refused.typing-takes-the-reason-away", e.keeps("takenk.txt") and not [n for n in e.said() if n == "Name already in use."] and not [p for p in e.red("typed") if p[1] > y + h + 3], e.seen())
    for _ in range(6):
        e.p.key(BACKSPACE)
    e.typed("other")
    e.click(e.item(9))
    wait_for(lambda: e.value() is None, 3)
    s = e.state()
    e.check("press.commits-once", e.value() is None and s["commits"] == "n05:other.txt", e.seen())
    e.check("press.selects-its-item", s["selected"] == "n09" and e.has_focus(), e.seen())


def empty_ground(e, view):
    e.show(view, "do-few")
    e.start(e.item(2))
    v = e.p.rect(view)
    low = max(y + h for x, y, w, h in (e.p.rect(e.item(n)) for n in range(1, 7)))
    ground = (v[0] + v[2] / 2, (low + v[1] + v[3]) / 2)
    e.check("empty.there-is-ground-below", v[1] + v[3] - low > 40, [low, v])
    e.typed("taken")
    e.p.click_at(*ground)
    wait_for(lambda: out(e.a, "refusals") == "1", 3)
    time.sleep(0.4)
    s = e.state()
    e.check("empty.refused-press-keeps-all", s["refusals"] == "1" and s["selected"] == "n02" and e.keeps("taken.txt"), e.seen())
    for _ in range(5):
        e.p.key(BACKSPACE)
    e.typed("below")
    e.p.click_at(*ground)
    wait_for(lambda: e.value() is None, 3)
    time.sleep(0.4)
    s = e.state()
    # A press on the grid's empty ground clears its selection; a list's does nothing.
    e.check("empty.press-commits-once", e.value() is None and s["commits"] == "n02:below.txt" and s["selected"] == ("" if view == "grid" else "n02") and e.has_focus(), e.seen())


def moved(e, view):
    e.show(view)
    # In the grid, the last item of the first line: one added before it takes it to the next.
    tops = [bounds(e.a, e.item(n))[1] for n in range(1, 13) if bounds(e.a, e.item(n))]
    n = sum(abs(t - tops[0]) < 1 for t in tops) if view == "grid" else 4
    e.start(e.item(n))
    e.typed("kept")
    was = bounds(e.a, e.field())
    e.a.inspect.act("do-add")
    e.p.settle()
    wait_for(lambda: bounds(e.a, e.field()) != was, 3)
    now = bounds(e.a, e.field())
    e.typed("a")
    e.check("added-before.keeps-all", e.keeps("kepta.txt") and bool(now) and now[1] > was[1] and e.state()["commits"] == "", {"was": was, "now": now, **e.seen()})
    ok, at = e.inside(e.field(), e.item(n), 4)
    e.check("added-before.the-field-is-with-its-item", ok, at)
    e.p.resize(-260)
    e.typed("b")
    ok, at = e.inside(e.field(), e.item(n), 4)
    e.check("narrower.keeps-all", e.keeps("keptab.txt") and ok, {"at": at, **e.seen()})
    e.p.resize(260)
    e.typed("c")
    ok, at = e.inside(e.field(), e.item(n), 4)
    e.check("wider.keeps-all", e.keeps("keptabc.txt") and ok, {"at": at, **e.seen()})
    e.a.inspect.act("do-reverse")
    e.p.settle()
    time.sleep(0.3)
    e.typed("d")
    time.sleep(0.3)
    e.check("moved-far.keeps-all", e.keeps("keptabcd.txt") and e.state()["commits"] == "" and e.state()["cancels"] == "0", e.seen())
    e.scroll(100000)
    e.scroll(0)
    e.typed("e")
    e.check("scrolled.keeps-all", e.keeps("keptabcde.txt") and e.state()["commits"] == "", e.seen())
    e.scroll(100000)
    ok, at = e.in_view(e.item(n))
    e.typed("f")
    e.check("scrolled-to.the-field-is-with-its-item", ok and e.keeps("keptabcdef.txt") and e.inside(e.field(), e.item(n), 4)[0], {"at": at, **e.seen()})

    # A refused name and the item out of view.
    for _ in range(14):
        e.p.key(BACKSPACE)
    e.typed("taken")
    e.p.key(RETURN)
    wait_for(lambda: out(e.a, "refusals") == "1", 3)
    time.sleep(0.3)
    shown = len(e.red("refused-in-view"))
    e.scroll(0)
    gone = len(e.red("refused-away"))
    e.check("refused.the-reason-hides-with-its-item", shown > 10 and gone == 0, {"in view": shown, "away": gone, **e.seen()})
    e.scroll(100000)
    back = len(e.red("refused-back"))
    e.check("refused.the-reason-comes-back", back > 10 and e.keeps("taken.txt"), {"back": back, **e.seen()})

    # A press on another item while the field's own is away: refused, and the field is back with
    # the focus.
    e.scroll(0)
    e.click(e.item(38))
    wait_for(lambda: out(e.a, "refusals") == "2", 3)
    time.sleep(0.4)
    s = e.state()
    e.check("refused-press-while-away.keeps-all", s["refusals"] == "2" and s["commits"] == "" and s["selected"] == f"n{n:02d}" and e.keeps("taken.txt") and e.in_view(e.item(n))[0], e.seen())

    # A name that is kept, and the same press far away: on another item, or in the grid on the ground
    # between two items, which also clears the selection.
    for _ in range(5):
        e.p.key(BACKSPACE)
    e.typed("other")
    e.scroll(0)
    if view == "grid":
        a, b = e.p.rect(e.item(40)), e.p.rect(e.item(39))
        e.p.click_at((a[0] + a[2] + b[0]) / 2, a[1] + 30)
    else:
        e.click(e.item(38))
    wait_for(lambda: out(e.a, "commits") != "", 3)
    time.sleep(0.4)
    s = e.state()
    want = {"commits": f"n{n:02d}:other.txt", "selected": "" if view == "grid" else "n38", "refusals": "2"}
    e.check("press-while-away.commits-once-and-acts", {k: s[k] for k in want} == want and e.has_focus() and e.value() is None, e.seen())
    e.scroll(100000)
    e.start(e.item(n))
    e.typed("taken")
    e.p.key(RETURN)
    wait_for(lambda: out(e.a, "refusals") == "3", 3)

    commits = e.state()["commits"]
    e.a.inspect.act("do-remove")
    e.p.settle()
    wait_for(lambda: e.value() is None, 3)
    time.sleep(0.4)
    s = e.state()
    e.check("removed.commits-nothing", e.value() is None and s["commits"] == commits and s["cancels"] == "0", e.seen())
    e.check("removed.focus-is-the-controls", e.has_focus() and not e.red("removed"), e.seen())
    was = out(e.a, "selected")
    e.p.key(DOWN)
    e.check("removed.the-arrows-move-the-selection", bool(wait_for(lambda: out(e.a, "selected") != was, 3)), [was, out(e.a, "selected")])


def far_away(e, view):
    # Far enough that the edited row is not drawn, in a list as in a grid: its field hears nothing.
    e.show(view, "do-many")
    e.start(e.item(2))
    e.typed("taken")
    e.scroll(100000)
    e.check("far-away.it-is-away", not e.in_view(e.item(2))[0], e.in_view(e.item(2)))
    e.click(e.item(198))
    wait_for(lambda: out(e.a, "refusals") == "1" and e.in_view(e.item(2))[0], 3)
    time.sleep(0.4)
    s = e.state()
    e.check("far-away.refused-press-comes-back", s["refusals"] == "1" and s["commits"] == "" and s["selected"] == "n02" and e.keeps("taken.txt") and e.in_view(e.item(2))[0], e.seen())
    for _ in range(5):
        e.p.key(BACKSPACE)
    e.typed("other")
    e.scroll(100000)
    e.click(e.item(198))
    wait_for(lambda: out(e.a, "commits") != "", 3)
    time.sleep(0.4)
    s = e.state()
    want = {"commits": "n02:other.txt", "selected": "n198", "refusals": "1"}
    e.check("far-away.press-commits-once-and-acts", {k: s[k] for k in want} == want and e.has_focus() and e.value() is None, e.seen())


def from_away(e, view):
    e.show(view)
    e.click(e.item(2))
    e.scroll(100000)
    ok, at = e.in_view(e.item(2))
    e.check("start-from-away.input-arrives", not ok and e.has_focus(), {"at": at, **e.seen()})
    e.p.key(RETURN)
    wait_for(lambda: e.value() is not None and e.in_view(e.item(2))[0], 3)
    ok, at = e.in_view(e.item(2))
    e.check("start-from-away.brought-into-view", ok and e.value() == "item 2.txt" and focused(e.a) == [e.field()], {"at": at, **e.seen()})
    # Removed while out of view: nothing on the screen had the focus to hand back.
    e.scroll(100000)
    e.check("removed-while-away.it-is-away", not e.in_view(e.item(2))[0], e.in_view(e.item(2)))
    e.a.inspect.act("do-remove")
    e.p.settle()
    wait_for(e.has_focus, 3)
    time.sleep(0.3)
    e.check("removed-while-away.focus-is-the-controls", e.has_focus() and e.value() is None and e.state()["commits"] == "", e.seen())
    was = out(e.a, "selected")
    e.p.key(DOWN)
    e.check("removed-while-away.the-arrows-move-the-selection", bool(wait_for(lambda: out(e.a, "selected") != was, 3)), [was, out(e.a, "selected")])


def long_name(e, view):
    e.show(view)
    e.start(e.item(3))
    ok, at = e.inside(e.field(), e.item(3), 4)
    e.check("long-name.the-field-is-no-wider-than-the-item", ok and str(e.value()).startswith("quarterly") and str(e.value()).endswith("version 3.txt"), {"at": at, "value": e.value()})
    e.typed("short")
    e.check("long-name.the-stem-is-replaced-whole", e.keeps("short.txt"), e.seen())
    e.end(ESCAPE)


def renamed_elsewhere(e, view):
    e.show(view, "do-names")
    e.start(f"{view}-apple.txt")
    e.typed("kiwi")
    e.end()
    wait_for(lambda: out(e.a, "selected") == "kiwi.txt", 3)
    s = {"focused": focused(e.a), "selected": out(e.a, "selected"), "value": e.value()}
    e.check("renamed-elsewhere.stays-selected", s == {"focused": [view], "selected": "kiwi.txt", "value": None}, s)
    e.p.key(RIGHT if view == "grid" else DOWN)
    e.check("renamed-elsewhere.the-arrows-go-on-from-there", bool(wait_for(lambda: out(e.a, "selected") == "lemon.txt", 3)), out(e.a, "selected"))


def sidebar(e, view):
    e.show(view)
    e.click(e.item(2))
    others = [e.item(n) for n in (1, 3)]
    was = [bounds(e.a, i) for i in [e.item(2), *others]]
    e.p.key(RETURN)
    wait_for(lambda: e.value() is not None, 3)
    now = [bounds(e.a, i) for i in [e.item(2), *others]]
    e.check("return.opens-and-nothing-moves", e.value() == "item 2.txt" and focused(e.a) == [e.field()] and was == now, {"was": was, "now": now, **e.seen()})
    ok, at = e.inside(e.field(), e.item(2), 4)
    e.check("open.the-field-is-in-the-item", ok, at)
    e.typed("side")
    e.end()
    e.check("return.commits-once", e.state()["commits"] == "n02:side.txt" and e.has_focus(), e.seen())


def main():
    if not os.path.exists(BUNDLE):
        check("item-edit.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED item-edit: no compositor at {COMPOSITOR}", flush=True)
        return 0
    os.makedirs(SHOTS, exist_ok=True)
    place = tempfile.mkdtemp(prefix="ie-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    env.pop("XKB_DEFAULT_LAYOUT", None)
    log = open(os.path.join(place, "compositor.log"), "w")
    compositor = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", "1100x800", "--renderer", "pixman", "--socket", "item-edit", "--control",
         "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
    app = None
    try:
        control = os.path.join(place, "item-edit.control")
        wait_for(lambda: os.path.exists(control))
        app = App(bundle=BUNDLE, size=f"{SIZE[0]}x{SIZE[1]}", n=0, painter="cpu", cwd=KIT,
                  env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "item-edit", "XDG_CURRENT_DESKTOP": "Rouge"})
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        editor = Editor(Person(app, control))
        rounds = [(part, view) for view in ("grid", "list") for part in (by_keys, refused, empty_ground, moved, far_away, from_away, long_name, renamed_elsewhere)]
        for part, view in [*rounds, (sidebar, "rows")]:
            try:
                part(editor, view)
            except Exception as error:  # noqa: BLE001
                check(f"item-edit.{view}.{part.__name__}", False, {"error": repr(error)[:800]})
    finally:
        if app:
            app.stop()
        compositor.send_signal(signal.SIGTERM)
        compositor.wait(10)
        log.close()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
