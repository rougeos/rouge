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
    nothing as the reason goes.

Linux, in the headless session (tests/lib/session.sh). Not run on macOS.
  python3 table_edit_error.py [folder for pictures]"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from atspi import Client  # noqa: E402
from assistive import assistive  # noqa: E402
from kitapp import App, find  # noqa: E402
from behaviour import bounds, check, failures, focused, key, node, out, typed, wait_for  # noqa: E402
from table_edit import FIELD, start, value  # noqa: E402

REASON, STATUS, TEXT = "t-edit-error", "t-edit-status", "Name already in use."
SIZE = (600, 330)  # the table ends 22 pt above the window's end
GAP = 4
PICTURES = sys.argv[1] if len(sys.argv) > 1 else None


def picture(a, name):
    if PICTURES:
        a.inspect.snapshot(os.path.join(PICTURES, f"{name}.png"))


def shown(a):
    return bool(find(a.tree(), REASON))


def said(a):
    n = find(a.tree(), STATUS)
    return n and n.get("label") or ""


def refuse(a, row):
    """Opens a row's field and has a name refused in it."""
    start(a, row)
    typed("taken")
    key("Return")
    return bool(wait_for(lambda: shown(a)))


def place(a):
    """Where the reason is from the field: how far under it, and from its side."""
    t = a.tree()
    f, r = find(t, FIELD), find(t, REASON)
    if not f or not r:
        return None
    f, r = f["bounds"], r["bounds"]
    return {"under": round(r[1] - f[1] - f[3], 2), "above": round(f[1] - r[1] - r[3], 2), "side": round(r[0] - f[0], 2), "ends": [r[0] + r[2], r[1] + r[3]]}


def heard(ev):
    return [l for l in ev.lines if "Announcement" in l]


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "tableEdit.mjs"), size=f"{SIZE[0]}x{SIZE[1]}")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        rows = {r: bounds(a, f"t-{r}") for r in ("r0", "r2", "r4", "r5", "r7")}

        is_shown = refuse(a, "r3")
        p = place(a)
        picture(a, "under")
        check("table-edit-error.under-the-field", is_shown and p["under"] == GAP and p["side"] == 0 and p["ends"][0] <= SIZE[0] and p["ends"][1] <= SIZE[1], p)
        now = {r: bounds(a, f"t-{r}") for r in rows}
        check("table-edit-error.moves-no-row", now == rows, {"before": rows, "after": now})
        check("table-edit-error.keeps-the-field", value(a) == "taken.txt" and focused(a) == [FIELD], {"value": value(a), "focused": focused(a)})
        check("table-edit-error.status", said(a) == TEXT, said(a))

        typed("x")
        gone = wait_for(lambda: not shown(a))
        check("table-edit-error.goes-with-the-draft", bool(gone) and said(a) == "" and focused(a) == [FIELD], {"shown": shown(a), "said": said(a)})
        key("BackSpace")
        key("Return")
        wait_for(lambda: shown(a))
        key("Escape")
        check("table-edit-error.goes-at-escape", bool(wait_for(lambda: not shown(a) and value(a) is None)) and focused(a) == ["t"], {"shown": shown(a), "focused": focused(a)})

        refuse(a, "r8")
        p = place(a)
        picture(a, "above")
        check("table-edit-error.above-at-the-windows-end", bool(p) and p["above"] == GAP and p["side"] == 0, p)
        key("Escape")
        wait_for(lambda: value(a) is None)

        # A glide of 72 pt that leaves the row in view, read as often as the tree can be.
        refuse(a, "r5")
        a.inspect.call("scroll", id="t-list", y=72, glide=1200)
        seen, until = [], time.monotonic() + 1.6
        while time.monotonic() < until:
            seen.append((round(bounds(a, FIELD)[1], 2), place(a)))
            if len(seen) in (4, 9):
                picture(a, f"glide-{len(seen)}")
        places = {round(y) for y, _ in seen}
        off = [(y, q) for y, q in seen if not q or q["under"] != GAP or q["side"] != 0]
        check("table-edit-error.follows-its-row", len(places) >= 5 and not off, {"readings": len(seen), "places": len(places), "off": off[:5]})
        a.inspect.call("scroll", id="t-list", y=3000)
        away = wait_for(lambda: not shown(a))
        check("table-edit-error.hides-with-its-row", bool(away) and focused(a) == [FIELD], {"shown": shown(a), "focused": focused(a)})
        a.inspect.call("scroll", id="t-list", y=0)
        check("table-edit-error.is-back-with-its-row", bool(wait_for(lambda: shown(a))) and place(a)["under"] == GAP and value(a) == "taken.txt", place(a))
        key("Escape")
        wait_for(lambda: value(a) is None)

        # What an assistive client is told.
        c = Client(a.p.pid)
        time.sleep(1.0)
        start(a, "r2")
        typed("taken")
        told = []
        for what in (("Return",), ("Return",), ("x",)):
            with c.events() as ev:
                typed("x") if what == ("x",) else key(*what)
                time.sleep(0.5)
            told.append(heard(ev))
        refusals = out(a, "refusals")
        check("table-edit-error.is-said", len(told[0]) == 1 and TEXT in told[0][0], told[0])
        check("table-edit-error.is-said-again", len(told[1]) == 1 and TEXT in told[1][0], {"told": told[1], "refusals": refusals})
        check("table-edit-error.its-end-is-silent", told[2] == [], told[2])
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
