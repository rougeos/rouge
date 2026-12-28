#!/usr/bin/env python3
"""What gives way in a sidebar's row whose name and word do not both fit (T1974): the sidebars of
160 and 420 points of test/app/badgeSidebar.tsx, read from the tree.

- `sidebar-badge.fits`: with room, the word is on the name's line, after it;
- `sidebar-badge.left-out`: without, the word is on a line of its own, which the row clips, and the
  name has the width it has with room;
- `sidebar-badge.count`: a count stays on the name's line beside a long name, also written as text;
- `sidebar-badge.chevron`: a row that expands keeps its chevron on the name's line;
- `sidebar-badge.action`: every row's button ends inside the row;
- `sidebar-badge.said`: a row's name has its word, or `badgeLabel` in its place, and no count.

Linux, in the headless session. Exit status: the number of failures."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from reading import bounds, walk  # noqa: E402

LONG = "Quarterly Reports and Budgets"


def text(a, row, value):
    """The bounds of the text `value` drawn in the row, or None."""
    for n in walk(find(a.tree(), row) or {}):
        if n.get("id") != row and n.get("label") == value and n.get("bounds"):
            return n["bounds"]
    return None


def same_line(a, b):
    return bool(a and b) and abs(a[1] - b[1]) < 2


def run(a):
    wide = {"vault": ("Vault", "Nicht verfügbar"), "long": (LONG, "Away")}
    for row, (name, word) in wide.items():
        n, w = text(a, f"sb420-{row}", name), text(a, f"sb420-{row}", word)
        check(f"sidebar-badge.fits.{row}", same_line(n, w) and w[0] >= n[0] + n[2], {"name": n, "word": w})
    n, w = text(a, "sb160-vault", "Vault"), text(a, "sb160-vault", "Nicht verfügbar")
    full = text(a, "sb420-vault", "Vault")
    check("sidebar-badge.left-out", bool(n and full) and (w is None or w[1] >= n[1] + n[3] - 1) and abs(n[2] - full[2]) < 0.6,
          {"name": n, "word": w, "with room": full})
    for row, name, count in (("count", LONG, "12"), ("digits", "Inbox", "1,204")):
        n, c = text(a, f"sb160-{row}", name), text(a, f"sb160-{row}", count)
        check(f"sidebar-badge.count.{row}", same_line(n, c) and c[2] > 8, {"name": n, "count": c})
    for width in (160, 420):
        row = bounds(a, f"sb{width}-open")
        button = next((m for m in walk(find(a.tree(), f"sb{width}-open") or {})
                       if m.get("role") == "button" and str(m.get("label", "")).startswith("Expand")), None)
        chevron = button and button.get("bounds")
        check(f"sidebar-badge.chevron.{width}", bool(chevron) and chevron[2] > 0 and chevron[1] >= row[1] and chevron[1] + chevron[3] <= row[1] + row[3]
              and chevron[0] + chevron[2] <= row[0] + row[2], {"row": row, "chevron": chevron})
    for id in ("vault", "long", "count", "digits", "open"):
        row, button = bounds(a, f"sb160-{id}"), bounds(a, f"sb160-{id}-remove")
        check(f"sidebar-badge.action.{id}", bool(row and button) and button[2] > 0 and button[0] + button[2] <= row[0] + row[2] + 0.5,
              {"row": row, "button": button})
    said = {id: (find(a.tree(), f"sb160-{id}") or {}).get("label") for id in ("vault", "count", "digits", "open")}
    check("sidebar-badge.said", said == {"vault": "Vault, Nicht verfügbar", "count": LONG, "digits": "Inbox", "open": f"{LONG}, Not connected"}, said)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "badgeSidebar.mjs"), size="640x300", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
