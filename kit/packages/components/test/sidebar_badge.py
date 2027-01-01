#!/usr/bin/env python3
"""What gives way in a sidebar's row whose name and word do not both fit (T1974): the sidebars of
160 and 420 points of test/app/badgeSidebar.tsx, read from the tree.

- `sidebar-badge.fits`: with room, something is drawn after the name, on its line: the word;
- `sidebar-badge.left-out`: without, nothing is drawn there, and the name has the width it has with
  room;
- `sidebar-badge.not-read`: the word is no node of its own for a screen reader, which has it in the
  row's name;
- `sidebar-badge.short`: a row with a shorter word (`shortBadge`) draws the whole one with room, the
  shorter one where only that fits (as wide as the same word as a badge), and nothing where neither
  does; its name stays whole;
- `sidebar-badge.count`: a count stays on the name's line beside a long name, also written as text,
  and is whole where the name is cut;
- `sidebar-badge.chevron`: a row that expands keeps its chevron on the name's line;
- `sidebar-badge.action`: every row's button ends inside the row;
- `sidebar-badge.said`: a row's name has its word, or `badgeLabel` in its place, and no count.

Linux, in the headless session. Exit status: the number of failures."""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, find, screenshot, window_rect  # noqa: E402
import png  # noqa: E402
from pixels import near  # noqa: E402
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


def drawn_after(a, rows, scale, row, name):
    """How many pixels between the name's end and the row's button, on the name's line, are not the
    ground's."""
    n, button = text(a, row, name), bounds(a, f"{row}-remove")
    if not (n and button):
        return None
    xs = range(int((n[0] + n[2] + 2) * scale), int((button[0] - 2) * scale))
    ys = range(int(n[1] * scale), int((n[1] + n[3]) * scale))
    if not xs:
        return 0
    ground = rows[ys[0]][xs[0]]
    return sum(not near(rows[y][x], ground, 12) for y in ys for x in xs)


def reach(a, rows, scale, row, name):
    """How far in points the drawn pixels after the name go back from the row's button: the width of
    what is at the row's end; 0 where nothing is drawn."""
    n, button = text(a, row, name), bounds(a, f"{row}-remove")
    if not (n and button):
        return None
    start, end = int((n[0] + n[2] + 2) * scale), int((button[0] - 2) * scale)
    ys = range(int(n[1] * scale), int((n[1] + n[3]) * scale))
    if end <= start:
        return 0
    ground = rows[ys[0]][start]
    first = next((x for x in range(start, end) if any(not near(rows[y][x], ground, 12) for y in ys)), None)
    return 0 if first is None else round((end - first) / scale, 1)


def run(a, folder):
    time.sleep(0.5)
    path = os.path.join(folder, "rows.png")
    screenshot(a, path)
    width, _, rows = png.read(path)
    scale = width / window_rect(a.p.pid)["width"]
    for row, name in (("vault", "Vault"), ("long", LONG)):
        ink = drawn_after(a, rows, scale, f"sb420-{row}", name)
        check(f"sidebar-badge.fits.{row}", bool(ink) and ink > 20, {"pixels after the name": ink})
    n, full = text(a, "sb160-vault", "Vault"), text(a, "sb420-vault", "Vault")
    ink = drawn_after(a, rows, scale, "sb160-vault", "Vault")
    check("sidebar-badge.left-out", bool(n and full) and ink == 0 and abs(n[2] - full[2]) < 0.6,
          {"name": n, "pixels after it": ink, "with room": full})
    wide = {row: reach(a, rows, scale, f"sb420-{row}", "Vault") for row in ("vault", "pair", "neither")}
    narrow = {row: reach(a, rows, scale, f"sb160-{row}", "Vault") for row in ("pair", "neither")}
    # The word "Away" alone, as a row of its own draws it: the Vault row's name beside a shorter badge
    # leaves the same room.
    check("sidebar-badge.short.whole", all(wide.values()) and abs(wide["pair"] - wide["vault"]) < 3 and abs(wide["neither"] - wide["vault"]) < 3, wide)
    check("sidebar-badge.short.shorter", bool(narrow["pair"] and wide["vault"]) and 10 < narrow["pair"] < wide["vault"] / 2 + 8,
          {"short": narrow["pair"], "whole": wide["vault"]})
    names = {row: text(a, f"sb160-{row}", "Vault") for row in ("vault", "pair", "neither")}
    check("sidebar-badge.short.neither", narrow["neither"] == 0 and all(names.values())
          and all(abs(n[2] - names["vault"][2]) < 0.6 for n in names.values()), {"reach": narrow["neither"], "names": names})
    words = [(f"sb{width}-{row}", word) for width in (160, 420) for row, word in (("vault", "Nicht verfügbar"), ("long", "Away"), ("open", "Away"),
                                                                                  ("pair", "Nicht verfügbar"), ("pair", "Away"), ("neither", "Not connected"))]
    read = [(row, word) for row, word in words if text(a, row, word)]
    check("sidebar-badge.not-read", not read and all(find(a.tree(), row) for row, _ in words), read)
    for row, name, count in (("count", LONG, "12"), ("digits", LONG, "1,204")):
        n, c = text(a, f"sb160-{row}", name), text(a, f"sb160-{row}", count)
        check(f"sidebar-badge.count.{row}", same_line(n, c) and c[2] > 8, {"name": n, "count": c})
        # A count is whole, as wide beside a cut name as with room; the name gives way.
        roomy, full = text(a, f"sb420-{row}", count), text(a, f"sb420-{row}", name)
        check(f"sidebar-badge.count.whole.{row}", bool(c and roomy and n and full) and abs(c[2] - roomy[2]) < 0.6 and n[2] < full[2] - 1,
              {"count": c, "with room": roomy, "name": n, "name with room": full})
    for width in (160, 420):
        row = bounds(a, f"sb{width}-open")
        button = next((m for m in walk(find(a.tree(), f"sb{width}-open") or {})
                       if m.get("role") == "button" and str(m.get("label", "")).startswith("Expand")), None)
        chevron = button and button.get("bounds")
        check(f"sidebar-badge.chevron.{width}", bool(chevron) and chevron[2] > 0 and chevron[1] >= row[1] and chevron[1] + chevron[3] <= row[1] + row[3]
              and chevron[0] + chevron[2] <= row[0] + row[2], {"row": row, "chevron": chevron})
    for id in ("vault", "long", "count", "digits", "open", "pair", "neither"):
        row, button = bounds(a, f"sb160-{id}"), bounds(a, f"sb160-{id}-remove")
        check(f"sidebar-badge.action.{id}", bool(row and button) and button[2] > 0 and button[0] + button[2] <= row[0] + row[2] + 0.5,
              {"row": row, "button": button})
    said = {id: (find(a.tree(), f"sb160-{id}") or {}).get("label") for id in ("vault", "count", "digits", "open", "pair", "neither")}
    check("sidebar-badge.said", said == {"vault": "Vault, Nicht verfügbar", "count": LONG, "digits": LONG, "open": f"{LONG}, Not connected",
                                        "pair": "Vault, Nicht verfügbar", "neither": "Vault, Nicht verfügbar"}, said)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "badgeSidebar.mjs"), size="640x360", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        with tempfile.TemporaryDirectory() as folder:
            run(a, folder)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
