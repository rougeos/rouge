#!/usr/bin/env python3
"""A name edited in its row of a table (`Table`'s `edit`, T754), with the session's keyboard and
pointer in test/app/tableEdit.tsx, read from the accessibility tree and the app's readouts.

  - Return on a selected row opens the field with the name's stem selected; the letters typed go to
    it and select no other row; Return commits once, and the table has the focus again;
  - Escape cancels; neither key runs the window's command of the same key while the field is open;
  - a refused Return and a refused press on another row keep the draft, the caret and the focus, and
    the press selects nothing; an accepted press commits once and selects the row pressed;
  - the rows sorted, a row added, the row scrolled out of view, the window made inactive: the field
    stays with its row, its draft and the focus, and nothing is committed;
  - the edited row is in the accent in every frame, from Return to the frame after the field is gone,
    and a row pressed elsewhere is drawn in it at once: never the gray of a table without the focus;
  - started while the row is scrolled out of view: the row is brought back, with its field;
  - the row removed: the field goes, nothing is committed, and the table has the focus;
  - rows named by their names and sorted by them, as files are: after a name that moves the row, the
    row is selected in its new place, and the first Down or Up goes to its neighbor there (the
    list's cursor stayed on the old name, and the arrow went to the first or the last row).

Linux, in the headless session (tests/lib/session.sh). Not run on macOS.
  python3 table_edit.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, find, pointer, window_rect  # noqa: E402
from focus_at_start import Sway  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from rings import shades  # noqa: E402
from reading import bounds, focused, in_view, node, out, walk  # noqa: E402

FIELD = "t-edit"


def value(a):
    """The field's text; None without a field."""
    n = find(a.tree(), FIELD)
    for x in walk(n) if n else []:
        if "value" in x:
            return x["value"]
    return None


def state(a):
    return {k: out(a, k) for k in ("commits", "refusals", "cancels", "renames", "closes", "selected")}


def start(a, row):
    """Selects a row and opens its field."""
    click(a, f"t-{row}")
    key("Return")
    return wait_for(lambda: value(a) is not None and focused(a) == [FIELD])


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "tableEdit.mjs"), size="600x560", env={"KIT_WATCH_DRAWN": "t-r2,t-r3,t-r5"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)

        opened = start(a, "r3")
        check("table-edit.return.opens", bool(opened) and value(a) == "Item 3.txt", {"focused": focused(a), "value": value(a)})
        typed("Report")
        wait_for(lambda: value(a) == "Report.txt")
        s = state(a)
        check("table-edit.typing.replaces-the-stem", value(a) == "Report.txt", value(a))
        check("table-edit.typing.selects-no-row", s["selected"] == "r3", s)
        key("Return")
        wait_for(lambda: value(a) is None)
        s = state(a)
        check("table-edit.return.commits-once", value(a) is None and s["commits"] == "r3:Report.txt", s)
        check("table-edit.return.not-the-windows", s["renames"] == "1", s)
        check("table-edit.return.focus-is-the-tables", focused(a) == ["t"] and s["selected"] == "r3", {"focused": focused(a), **s})
        key("Down")
        check("table-edit.return.the-keyboard-goes-on", bool(wait_for(lambda: out(a, "selected") == "r4")), out(a, "selected"))

        before = state(a)
        start(a, "r5")
        typed("Never")
        key("Escape")
        wait_for(lambda: value(a) is None)
        s = state(a)
        check("table-edit.escape.cancels", value(a) is None and s["cancels"] == "1" and s["commits"] == before["commits"], s)
        check("table-edit.escape.not-the-windows", s["closes"] == "0", s)
        check("table-edit.escape.focus-is-the-tables", focused(a) == ["t"], focused(a))

        # Refused: the caret is after "take", with "n" and the ending behind it.
        before = state(a)
        start(a, "r5")
        typed("taken")
        key("Left")
        key("Return")
        wait_for(lambda: out(a, "refusals") == "1")
        typed("k")
        s = state(a)
        check("table-edit.refused-return.keeps-all", wait_for(lambda: value(a) == "takekn.txt") and focused(a) == [FIELD] and s["refusals"] == "1", {"value": value(a), "focused": focused(a), **s})
        key("BackSpace")
        click(a, "t-r2")
        wait_for(lambda: out(a, "refusals") == "2")
        time.sleep(0.4)
        s = state(a)
        check("table-edit.refused-press.selects-nothing", s["refusals"] == "2" and s["selected"] == "r5" and s["commits"] == before["commits"], s)
        typed("k")
        check("table-edit.refused-press.keeps-all", wait_for(lambda: value(a) == "takekn.txt") and focused(a) == [FIELD], {"value": value(a), "focused": focused(a)})
        click(a, "t-r2")
        wait_for(lambda: value(a) is None)
        s = state(a)
        check("table-edit.press.commits-once", value(a) is None and s["commits"] == before["commits"] + ",r5:takekn.txt", s)
        check("table-edit.press.selects-its-row", s["selected"] == "r2" and focused(a) == ["t"], {"focused": focused(a), **s})

        # What changes around the field while it is open.
        before = state(a)
        start(a, "r2")
        typed("Kept")
        y = bounds(a, FIELD)[1]
        a.inspect.act("do-add")
        wait_for(lambda: bounds(a, FIELD)[1] != y)
        moved = bounds(a, FIELD)[1] - y
        typed("A")
        check("table-edit.row-added.keeps-all", wait_for(lambda: value(a) == "KeptA.txt") and focused(a) == [FIELD] and moved > 0, {"value": value(a), "moved": moved, "focused": focused(a)})
        a.inspect.act("do-sort")
        time.sleep(0.4)
        typed("B")
        check("table-edit.sorted-away.keeps-all", wait_for(lambda: value(a) == "KeptAB.txt") and focused(a) == [FIELD], {"value": value(a), "focused": focused(a)})
        a.inspect.act("do-sort")
        time.sleep(0.4)
        a.inspect.call("scroll", id="t-list", y=3000)
        time.sleep(0.4)
        typed("C")
        time.sleep(0.4)
        a.inspect.call("scroll", id="t-list", y=0)
        check("table-edit.scrolled-away.keeps-all", wait_for(lambda: value(a) == "KeptABC.txt") and focused(a) == [FIELD], {"value": value(a), "focused": focused(a)})
        # A press on the desktop makes the window inactive; a press on the field makes it active.
        o = window_rect(a.p.pid)
        before = {**before, "active": Sway().active(a)}
        pointer("move", int(o["x"] + o["width"] + 60), int(o["y"] + o["height"] / 2))
        pointer("click")
        time.sleep(0.6)
        s = {**state(a), "active": Sway().active(a)}
        check("table-edit.inactive.is-inactive", before["active"] and not s["active"], [before["active"], s["active"]])
        check("table-edit.inactive.commits-nothing", value(a) == "KeptABC.txt" and s["commits"] == before["commits"] and s["cancels"] == before["cancels"], {"value": value(a), **s})
        click(a, FIELD)
        key("End")
        typed("D")
        check("table-edit.inactive.goes-on", wait_for(lambda: value(a) == "KeptABC.txtD") and focused(a) == [FIELD], {"value": value(a), "focused": focused(a)})

        a.inspect.act("do-remove")
        wait_for(lambda: value(a) is None)
        time.sleep(0.4)
        s = state(a)
        check("table-edit.row-removed.commits-nothing", value(a) is None and s["commits"] == before["commits"] and s["cancels"] == before["cancels"], s)
        check("table-edit.row-removed.focus-is-the-tables", focused(a) == ["t"], focused(a))
        check("table-edit.windows-keys-ran-only-to-start", state(a)["renames"] == "4" and state(a)["closes"] == "0", state(a))

        # The row's color in every frame drawn: through an edit that is committed, one that is canceled
        # and one that a press on another row commits.
        click(a, "t-r3")
        time.sleep(0.3)
        for how in ("Return", "Escape"):
            opening = shades(a, lambda: key("Return"), "t-r3")
            is_open = value(a) is not None
            ending = shades(a, lambda: key(how), "t-r3")
            check(f"table-edit.{how.lower()}.the-row-keeps-its-color", is_open and value(a) is None and len(opening) == 1 and ending == opening, {"opening": opening, "ending": ending})
        start(a, "r3")
        x, y = centre(a, "t-r5")
        pointer("move", int(x), int(y))
        time.sleep(0.2)
        pressed = shades(a, lambda: pointer("click"), "t-r5")
        check("table-edit.press.the-row-takes-the-color-at-once", value(a) is None and len(pressed) == 2 and pressed[1:] == opening, {"pressed": pressed, "the color": opening})

        # Started while the row is scrolled out of view: the row is brought back with its field.
        click(a, "t-r3")
        a.inspect.call("scroll", id="t-list", y=3000)
        time.sleep(0.4)
        away = in_view(a, "t", "t-r3")
        key("Return")
        wait_for(lambda: value(a) is not None and in_view(a, "t", "t-r3")[0])
        check("table-edit.started-away.opens-in-view", not away[0] and in_view(a, "t", "t-r3")[0] and focused(a) == [FIELD], {"before": away[1], "focused": focused(a), "value": value(a)})
        key("Escape")
        wait_for(lambda: value(a) is None)

        # A press on a row far from the edited one, with a name that is refused: the field comes back
        # into view with the focus.
        start(a, "r3")
        typed("taken")
        n = out(a, "refusals")
        a.inspect.call("scroll", id="t-list", y=3000)
        time.sleep(0.6)
        lb = bounds(a, "t-list")
        click(a, next(x["id"] for x in walk(a.tree()) if str(x.get("id", "")).startswith("t-r") and x.get("bounds") and lb[1] + 40 < x["bounds"][1] < lb[1] + lb[3] - 40))
        wait_for(lambda: out(a, "refusals") != n and focused(a) == [FIELD])
        time.sleep(0.3)
        s = {"refused": out(a, "refusals") != n, "focused": focused(a), "value": value(a), "in view": in_view(a, "t", "t-r3")[0]}
        check("table-edit.refused-press-far-away.comes-back", s == {"refused": True, "focused": [FIELD], "value": "taken.txt", "in view": True}, s)
        # A name that is kept: the same press commits it once and selects the row pressed.
        for _ in range(5):
            key("BackSpace")
        typed("other")
        n = out(a, "commits")
        a.inspect.call("scroll", id="t-list", y=3000)
        time.sleep(0.6)
        row = next(x["id"] for x in walk(a.tree()) if str(x.get("id", "")).startswith("t-r") and x.get("bounds") and lb[1] + 40 < x["bounds"][1] < lb[1] + lb[3] - 40)
        click(a, row)
        wait_for(lambda: out(a, "commits") != n)
        time.sleep(0.3)
        s = {"commits": out(a, "commits")[len(n):].lstrip(","), "selected": out(a, "selected"), "focused": focused(a), "value": value(a)}
        check("table-edit.press-far-away.commits-once-and-selects", s == {"commits": "r3:other.txt", "selected": row[2:], "focused": ["t"], "value": None}, s)

        # The new names are neither first nor last, and neither are the rows the arrows must reach.
        a.inspect.act("do-names")
        wait_for(lambda: node(a, "t-Apple.txt"))
        for old, new, arrow, neighbor in (("Apple.txt", "Kiwi", "Down", "Lemon.txt"), ("Peach.txt", "Lime", "Up", "Lemon.txt")):
            start(a, old)
            typed(new)
            key("Return")
            wait_for(lambda: out(a, "selected") == f"{new}.txt")
            s = {"focused": focused(a), "selected": out(a, "selected"), "value": value(a)}
            check(f"table-edit.renamed-elsewhere.stays-selected.{arrow.lower()}", s == {"focused": ["t"], "selected": f"{new}.txt", "value": None}, s)
            key(arrow)
            check(f"table-edit.renamed-elsewhere.{arrow.lower()}-goes-to-its-neighbor", bool(wait_for(lambda: out(a, "selected") == neighbor)), out(a, "selected"))
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
