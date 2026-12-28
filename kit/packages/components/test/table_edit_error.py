#!/usr/bin/env python3
"""Why a name edited in its row is refused (`TableEdit.error`, cellField.tsx), in the table of
test/app/tableEdit.tsx, with the session's keyboard and pointer.

  - refused by Return: the reason is right under the field, from the field's side, inside the
    window; no row moves; the draft and the focus stay;
  - it goes as the draft changes, at Escape, and as the edit ends;
  - on the last row in view, with no room under it, it is above the field;
  - while the list glides it keeps its place at the field, in every reading; with the row out of view
    it is gone, and it is back with the row;
  - an assistive client hears the reason, and again when the same name is refused again; it hears
    nothing as the reason goes; it reads it as the field's description for as long as it is there.

The reason lets presses through, so it is not in the accessibility tree: where it is drawn is read
from pictures, by its warning sign and the field's border, the two things in the window in red.

Linux, in the headless session (tests/lib/session.sh). Not run on macOS.
  python3 table_edit_error.py [folder for pictures]"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from atspi import Client  # noqa: E402
from assistive import assistive  # noqa: E402
from caret import read_png  # noqa: E402
from kitapp import App, RUN  # noqa: E402
from behaviour import bounds, check, failures, focused, key, out, typed, wait_for, walk  # noqa: E402
from table_edit import FIELD, start, value  # noqa: E402

TEXT = "Name already in use."
SIZE = (600, 330)  # the table ends 22 pt above the window's end
GAP, HEIGHT = 4, 24
AWAY = GAP + HEIGHT / 2  # from the field's edge to the middle of the reason, and of its sign
PICTURES = sys.argv[1] if len(sys.argv) > 1 else RUN


def drawn(a, name="table-edit-error"):
    """The field and the sign as drawn: {"field": (top, bottom) or None, "sign": its middle or None}, in points."""
    path = os.path.join(PICTURES, f"{name}.png")
    a.inspect.snapshot(path)
    _, _, px = read_png(path)
    left = 29  # the field's side, and the reason's: the sign is 8 to 22 pt from it
    is_red = lambda p: p[0] - p[1] > 50 and p[0] - p[2] > 50 and p[1] - p[2] < 40
    runs = []
    for y, row in enumerate(px):
        if any(is_red(p) for p in row[left + 8:left + 22]):
            if runs and runs[-1][1] == y:
                runs[-1][1] = y + 1
            else:
                runs.append([y, y + 1])
    lines = [r for r in runs if r[1] - r[0] <= 3]
    signs = [r for r in runs if r[1] - r[0] >= 8]
    return {"field": (lines[0][0], lines[-1][1]) if len(lines) == 2 else None, "sign": sum(signs[0]) / 2 if len(signs) == 1 else None, "runs": runs}


def is_under(d):
    return bool(d["field"] and d["sign"]) and abs(d["sign"] - d["field"][1] - AWAY) <= 1.5


def is_above(d):
    return bool(d["field"] and d["sign"]) and abs(d["field"][0] - d["sign"] - AWAY) <= 1.5


def said(a):
    """The statuses that say something, but the app's readouts."""
    return [n["label"] for n in walk(a.tree()) if n.get("role") == "status" and n.get("label") and not (n.get("id") or "").startswith("out-")]


def refuse(a, row):
    """Opens a row's field and has a name refused in it."""
    start(a, row)
    typed("taken")
    n = out(a, "refusals")
    key("Return")
    wait_for(lambda: out(a, "refusals") != n)
    a.inspect.idle(5)


def heard(ev):
    """The announcements but those of the app's readouts."""
    return [l for l in ev.lines if "Announcement" in l and "out-" not in l]


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "tableEdit.mjs"), size=f"{SIZE[0]}x{SIZE[1]}")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        rows = {r: bounds(a, f"t-{r}") for r in ("r0", "r2", "r4", "r5", "r7")}

        refuse(a, "r3")
        d = drawn(a, "under")
        check("table-edit-error.under-the-field", is_under(d), d)
        now = {r: bounds(a, f"t-{r}") for r in rows}
        check("table-edit-error.moves-no-row", now == rows, {"before": rows, "after": now})
        check("table-edit-error.keeps-the-field", value(a) == "taken.txt" and focused(a) == [FIELD], {"value": value(a), "focused": focused(a)})
        check("table-edit-error.status", said(a) == [TEXT], said(a))

        typed("x")
        a.inspect.idle(5)
        d = drawn(a)
        check("table-edit-error.goes-with-the-draft", d["runs"] == [] and said(a) == [] and focused(a) == [FIELD], {**d, "said": said(a), "focused": focused(a)})
        key("BackSpace")
        key("Return")
        a.inspect.idle(5)
        back = drawn(a)
        key("Escape")
        wait_for(lambda: value(a) is None)
        a.inspect.idle(5)
        d = drawn(a)
        check("table-edit-error.goes-at-escape", is_under(back) and d["runs"] == [] and focused(a) == ["t"], {"before": back, "after": d, "focused": focused(a)})

        refuse(a, "r8")
        d = drawn(a, "above")
        check("table-edit-error.above-at-the-windows-end", is_above(d), d)
        key("Escape")
        wait_for(lambda: value(a) is None)

        # A glide of 72 pt that leaves the row in view, drawn as often as a picture can be taken.
        refuse(a, "r5")
        a.inspect.call("scroll", id="t-list", y=72, glide=1200)
        seen, until = [], time.monotonic() + 1.6
        while time.monotonic() < until:
            seen.append(drawn(a, f"glide-{len(seen)}"))
        places = {d["field"][0] for d in seen if d["field"]}
        off = [d for d in seen if not is_under(d)]
        check("table-edit-error.follows-its-row", len(places) >= 5 and not off, {"pictures": len(seen), "places": sorted(places), "off": off[:5]})
        # Just past the list's start, where the row is still laid out, and far from it. Row 5 is 128 to
        # 152 pt from the start.
        gone = {}
        for where, y in (("above", 156), ("far", 3000)):
            a.inspect.call("scroll", id="t-list", y=y)
            time.sleep(0.4)
            gone[where] = drawn(a, f"away-{where}")["runs"]
        check("table-edit-error.hides-with-its-row", gone == {"above": [], "far": []}, gone)
        a.inspect.call("scroll", id="t-list", y=0)
        time.sleep(0.4)
        d = drawn(a)
        check("table-edit-error.is-back-with-its-row", is_under(d) and value(a) == "taken.txt", {**d, "value": value(a)})
        key("Escape")
        wait_for(lambda: value(a) is None)
        # Just past its end: row 10 is 248 to 272 pt from the start, and the list shows 232.
        a.inspect.call("scroll", id="t-list", y=60)
        time.sleep(0.4)
        refuse(a, "r10")
        before = drawn(a, "last")
        a.inspect.call("scroll", id="t-list", y=0)
        time.sleep(0.4)
        d = drawn(a, "away-below")
        check("table-edit-error.hides-below-the-end", is_under(before) and d["runs"] == [], {"before": before, "after": d})
        key("Escape")
        wait_for(lambda: value(a) is None)

        # What an assistive client is told.
        c = Client(a.p.pid)
        time.sleep(1.0)
        start(a, "r2")
        typed("taken")
        told, read = [], []
        for what in (("Return",), ("Return",), ("x",)):
            with c.events() as ev:
                typed("x") if what == ("x",) else key(*what)
                time.sleep(0.5)
            told.append(heard(ev))
            read.append(sum(TEXT in c.prop(n["path"], "Accessible", "Description") for n in c.walk()))
        refusals = out(a, "refusals")
        check("table-edit-error.is-said", len(told[0]) == 1 and TEXT in told[0][0], told[0])
        check("table-edit-error.is-said-again", len(told[1]) == 1 and TEXT in told[1][0], {"told": told[1], "refusals": refusals})
        check("table-edit-error.its-end-is-silent", told[2] == [], told[2])
        check("table-edit-error.is-the-description", read == [1, 1, 0], read)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    assistive(True)
    try:
        n = main()
    finally:
        assistive(False)
    sys.exit(n)
