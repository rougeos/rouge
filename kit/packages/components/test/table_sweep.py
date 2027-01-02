#!/usr/bin/env python3
"""Selecting by dragging in a table (src/table.tsx, src/useSweep.ts; T3181), in a window under our
compositor, in test/app/tableSweep.tsx. As the Finder's list, with no rectangle:

- a press past a row's icon and name that travels, up, down or sideways first, sweeps the rows; so does
  one below the rows; a press that does not travel is a press;
- an unselected row's icon and name drag it alone, a selected row drags every selected one from
  anywhere, and one that offers nothing is swept from anywhere;
- Shift adds, Command turns, Escape gives back; a disabled row is left out; where one row alone can be
  chosen nothing sweeps;
- of ten thousand rows, the list scrolls while the pointer is held at its bottom, and no row is passed
  over.

Linux, in the shard's session:

    python3 packages/components/test/table_sweep.py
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
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from icon_grid import DOWN, ESCAPE, LOGO, SHIFT, Person  # noqa: E402
from kitapp import App  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "tableSweep.mjs")


def key_of(n):
    return f"n{n:05d}"


class Reader(Person):
    def is_selected(self, name, *want):
        wait_for(lambda: self.selected() == list(want), 3)
        got = self.selected()
        check(f"table-sweep.{name}", got == list(want), {"selected": got, "wanted": list(want), "told": self.told()})

    def offered(self):
        return [int(k[1:]) for k in (out(self.app, "offered") or "").split(",") if k]

    def row(self, n):
        return self.rect(f"table-{key_of(n)}")

    def name_of(self, n):
        x, y, w, h = self.row(n)
        return (x + 36, y + h / 2)

    def rest(self, n):
        x, y, w, h = self.row(n)
        return (x + w * 0.55, y + h / 2)

    def below(self):
        x, y, w, h = self.row(8)
        return (x + w * 0.55, y + h + 60)

    def reset(self, set_name="few"):
        time.sleep(0.3)
        self.app.inspect.act("do-many" if set_name != "many" else "do-few")
        self.settle()
        self.app.inspect.act(f"do-{set_name}")
        self.settle()
        wait_for(lambda: self.selected() == [] and self.told() == "", 5)

    def drag_away(self, start, to):
        """A drag that leaves the window's own content: what it offered, and let go."""
        self.press_at(start)
        self.drag_to(start, to, steps=8)
        time.sleep(0.4)
        got = self.offered()
        self.ask(cmd="test_key", code=ESCAPE)
        self.button(*to, "release")
        self.settle()
        return got


def sweeping(p):
    p.reset()
    p.press_at(p.rest(2))
    p.drag_to(p.rest(2), p.rest(4))
    p.is_selected("from-the-rest-of-a-row.sweeps-while-held", 2, 3, 4)
    check("table-sweep.from-the-rest-of-a-row.the-changes-are-not-final", set(p.told()) == {"s"}, p.told())
    p.drag_to(p.rest(4), p.rest(1))
    p.is_selected("goes-back-past-its-start", 1, 2)
    p.button(*p.rest(1), "release")
    p.settle()
    p.is_selected("stays-after-the-release", 1, 2)
    check("table-sweep.the-release-is-told-as-final-once", p.told().endswith("F") and p.told().count("F") == 1, p.told())
    check("table-sweep.a-sweep-drags-nothing", p.offered() == [], p.offered())
    p.key(DOWN)
    p.is_selected("the-keyboard-goes-on-from-its-end", 2)
    p.sweep(p.rest(5), p.rest(5))
    p.is_selected("a-press-that-does-not-travel-is-a-press", 5)
    p.sweep(p.rest(4), p.rest(4), held=LOGO)
    p.is_selected("a-command-press-turns-once", 4, 5)
    p.reset()
    p.press_at(p.below())
    p.drag_to(p.below(), p.rest(6))
    p.is_selected("from-below-the-rows", 6, 8)
    p.button(*p.rest(6), "release")
    p.settle()
    p.sweep(p.below(), p.below())
    p.is_selected("a-press-below-the-rows-clears")
    x, y = p.rest(2)
    p.press_at((x, y))
    p.drag_to((x, y), (x + 40, y))
    p.drag_to((x + 40, y), (x + 40, p.rest(4)[1]))
    p.is_selected("sideways-first", 2, 3, 4)
    p.button(x + 40, p.rest(4)[1], "release")
    p.settle()


def modifiers(p):
    p.reset()
    p.sweep(p.rest(1), p.rest(1))
    p.sweep(p.rest(4), p.rest(5), held=SHIFT)
    p.is_selected("with-shift-adds", 1, 4, 5)
    p.sweep(p.below(), p.rest(5), held=LOGO)
    # Rows 5, 6 and 8 under it: 5 goes, 6 and 8 come; 7 cannot be chosen.
    p.is_selected("with-command-turns-and-leaves-a-disabled-row", 1, 4, 6, 8)
    p.press_at(p.below())
    p.drag_to(p.below(), p.rest(2))
    p.is_selected("escape.input-arrives", 2, 3, 4, 5, 6, 8)
    p.ask(cmd="test_key", code=ESCAPE)
    p.settle()
    p.is_selected("escape-gives-back", 1, 4, 6, 8)
    p.button(*p.rest(2), "release")
    p.settle()
    p.is_selected("escape.the-release-changes-nothing", 1, 4, 6, 8)


def dragging(p):
    p.reset()
    away = p.below()
    got = p.drag_away(p.name_of(2), away)
    check("table-sweep.an-unselected-row's-name-drags-it-alone", got == [2] and p.selected() == [], [got, p.selected()])
    p.reset()
    p.sweep(p.rest(4), p.rest(5))
    p.is_selected("two-chosen", 4, 5)
    got = p.drag_away(p.name_of(4), away)
    check("table-sweep.a-selected-row's-name-drags-all", got == [4, 5] and p.selected() == [4, 5], [got, p.selected()])
    p.reset()
    p.sweep(p.rest(4), p.rest(5))
    got = p.drag_away(p.rest(5), away)
    check("table-sweep.a-selected-row-drags-all-from-its-rest", got == [4, 5] and p.selected() == [4, 5], [got, p.selected()])
    p.reset()
    p.press_at(p.name_of(3))
    p.drag_to(p.name_of(3), p.name_of(5))
    p.is_selected("one-that-offers-nothing-is-swept-from-its-name", 3, 4, 5)
    p.button(*p.name_of(5), "release")
    p.settle()
    check("table-sweep.and-drags-nothing", p.offered() == [], p.offered())


def single(p):
    p.reset("one")
    p.press_at(p.rest(2))
    p.drag_to(p.rest(2), p.rest(4))
    check("table-sweep.one-row-alone.nothing-sweeps", p.selected() in ([], [2]) and "s" not in p.told(), [p.selected(), p.told()])
    p.button(*p.rest(4), "release")
    p.settle()


def far(p):
    p.reset("many")
    x, y, w, h = p.rect("table")
    start = p.rest(2)
    bottom = (start[0], y + h - 2)
    p.press_at(start)
    p.drag_to(start, bottom)
    first = p.selected()
    time.sleep(2.0)
    p.settle()
    later = p.selected()
    check("table-sweep.far.held-at-the-bottom-it-scrolls-and-selects-on", len(later) > len(first) + 20, [len(first), len(later)])
    want = [n for n in range(2, max(later) + 1) if n != 7] if later else []
    check("table-sweep.far.no-row-is-passed-over", later == want, {"got": len(later), "wanted": len(want), "missing": sorted(set(want) - set(later))[:8]})
    p.button(*bottom, "release")
    p.settle()
    # How evenly the changes come while the edge scrolls: one a row, so at best a row's height over the
    # scroll's speed apart; a stall is a 95th far above the median.
    print(f"PACE table, 10,000 rows, ms between a sweep's changes (median, 95th, count): {out(p.app, 'pace')}", flush=True)


def main():
    if not os.path.exists(BUNDLE):
        check("table-sweep.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED table-sweep: no compositor at {COMPOSITOR}", flush=True)
        return 0
    place = tempfile.mkdtemp(prefix="ts-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    env.pop("XKB_DEFAULT_LAYOUT", None)
    log = open(os.path.join(place, "compositor.log"), "w")
    compositor = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", "1100x800", "--renderer", "pixman", "--socket", "table-sweep", "--control",
         "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
    app = None
    try:
        control = os.path.join(place, "table-sweep.control")
        wait_for(lambda: os.path.exists(control))
        app = App(bundle=BUNDLE, size="700x560", n=0, painter="cpu", cwd=KIT,
                  env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "table-sweep", "XDG_CURRENT_DESKTOP": "Rouge"})
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        person = Reader(app, control)
        for part in (sweeping, modifiers, dragging, single, far):
            try:
                part(person)
            except Exception as e:  # noqa: BLE001
                check(f"table-sweep.{part.__name__}", False, {"error": repr(e)[:800]})
    finally:
        if app:
            app.stop()
        compositor.send_signal(signal.SIGTERM)
        compositor.wait(10)
        log.close()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
