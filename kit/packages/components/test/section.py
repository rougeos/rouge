#!/usr/bin/env python3
"""A section of rows (section.tsx, sectionRow.tsx; T1589), in test/app/section.tsx.

- `section.lines.*`: every row but the first has a 1 pt line above its 40 pt, the first has none,
  also after the row that was first is gone.
- `section.several.*`: rows that a component returns in SectionRows have their lines and only the
  panel's own corners, as the section's only child and between two other rows. `seam`: between
  two marked rows the tint goes on from edge to edge, with no panel showing.
- `section.press.*`: a row that opens is pressed at both ends of its whole width, on its picture
  and by its title; a row with nothing to press is not. `lines`: while it is pressed, the lines
  above and under it are not drawn, and the next one is; released, all are back.
- `section.read.*`: what assistive technology reads over AT-SPI: the section's group and name, a
  row that opens as one button with its name and description, and a switch's row's label once.
- `section.keys`: Tab stops at the switch and the rows that open, and nowhere else.
- `section.ring`: a click leaves no ring on a row; the keyboard draws one.
- `section.marked`: a marked row's texts and its neighbors stand where they stood, on a tint.

And in test/app/sectionParts.tsx (T1630):

- `section.part.lines`, `.inset`, `.corners`: a part that is no row has the line above it but the
  first, its content 12 pt inside the panel on every side, and the panel's corners where it is first
  or last.
- `section.action.*`: a row that acts ends where an opening row has its chevron, is read as a button
  and is pressed.
- `section.status.*`: what runs beside a status is not announced; the status that changes is
  announced once, in a detail and in a label alone; a line that comes in a switch's row is
  announced once, and its going is not; so is the section's note.

Linux, in the headless session: python3 section.py. Exit status: the number of failures."""
import os, subprocess, sys, time

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from description import linux_reader, until  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import focused, out  # noqa: E402
from atspi import Announced  # noqa: E402

BUTTON = "43"  # AT-SPI's number for the role


def drawn(a, id):
    return a.inspect.drawn(id)["bounds"]


def line(a, row):
    """The height of the line above a row, 0 where nothing of that name is drawn. The tree does not
    have it: it is what assistive technology reads, and a line says nothing there."""
    above = a.inspect.drawn(f"{row}-line")
    return above["bounds"][3] if above else 0


def lines(a, rows):
    """The height of the line above each row, and of what the row has beyond its 40 pt of content."""
    return {r: round(line(a, r) + drawn(a, r)[3] - drawn(a, f"{r}-content")[3], 2) for r in rows}


def picture(a, rect, name):
    """The part `rect` (in the window's points) of the window's own picture."""
    path = os.path.join(RUN, f"section-{name}.png")
    a.inspect.idle(5)
    a.inspect.snapshot(path)
    im = Image.open(path).convert("RGB")
    scale = im.width / a.tree()["bounds"][2]
    x, y, w, h = rect
    return im.crop([int(v * scale) for v in (x, y, x + w, y + h)]).tobytes()


def reading(is_on):
    """Whether apps started from now on keep a tree for assistive technology."""
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)


def parts(a):
    """What is no row, a row that acts and rows that say how something stands (T1630)."""
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    a.inspect.call("appearance", dark=False)

    names = ["first", "middle", "last", "only"]
    over = {p: round(line(a, p), 2) for p in names}
    check("section.part.lines", over == {"first": 0, "middle": 1, "last": 1, "only": 0}, over)

    def inset(part, panel):
        outer, inner, around = drawn(a, part), drawn(a, f"{part}-inside"), drawn(a, f"{panel}-panel")
        return [round(inner[0] - around[0], 2), round(around[0] + around[2] - inner[0] - inner[2], 2),
                round(inner[1] - outer[1], 2), round(outer[1] + outer[3] - inner[1] - inner[3], 2)]

    got = {p: inset(p, "one" if p == "only" else "parts") for p in names}
    check("section.part.inset", all(v == [12, 12, 12, 12] for v in got.values()), got)

    # The tint is see-through: over a rounded corner of the panel it looks other than over the panel
    # whether the part rounds its own corner or not. So a corner is told apart by both colors: the
    # page's beside the panel (nothing of the part is there) and the part's tint.
    def corners(part):
        x, y, w, h = drawn(a, part)
        px, py = drawn(a, f"{'one' if part == 'only' else 'parts'}-panel")[:2]
        tint, page = picture(a, (x + 4, y + h / 2, 1, 1), "tint"), picture(a, (px, py - 3, 1, 1), "page")
        return [{tint: "tinted", page: "page"}.get(picture(a, (x, at, 1, 1), "corner"), "other") for at in (y, y + h - 1)]

    got = {p: corners(p) for p in names}
    check("section.part.corners", got == {"first": ["page", "tinted"], "middle": ["tinted", "tinted"], "last": ["tinted", "page"], "only": ["page", "page"]}, got)

    def end(row):
        value, around = drawn(a, f"{row}-value"), drawn(a, "rows-panel")
        return round(around[0] + around[2] - value[0] - value[2], 2)

    got = {row: end(row) for row in ("acts", "opens")}
    check("section.action.no-chevron", got["acts"] == 12 and got["opens"] > 24, got)
    seen = until(linux_reader(a.p.pid), lambda s: any(e.name == "Join Harbor" for e in s))
    said = [(e.role, e.description) for e in seen if e.name == "Join Harbor"]
    check("section.action.read", said == [(BUTTON, "Saved")], said)
    a.action("acts")
    wait_for(lambda: int(out(a, "acted")) == 1)
    check("section.action.pressed", int(out(a, "acted")) == 1, out(a, "acted"))

    def announced(*ids):
        a.inspect.idle(5)
        time.sleep(1.5)  # what was on the screen as it came has been said
        with Announced() as heard:
            for id in ids:
                a.action(id)
                a.inspect.idle(5)
                time.sleep(0.3)
        return heard.count

    got = announced("step", "step", "step")
    check("section.status.quiet", got == 0, {"announced while the value ran": got})
    got = announced("state", "step")
    check("section.status.detail", got == 1, {"announced": got})
    got = announced("done")
    check("section.status.label", got == 1, {"announced": got})
    # A switch's row: its line comes (told once), stays through another reading (quiet) and goes
    # (quiet: the switch's own label is not a status).
    came, stayed, gone = announced("save"), announced("save", "step"), announced("saved")
    check("section.status.comes", (came, stayed, gone) == (1, 0, 0), {"came": came, "stayed": stayed, "gone": gone})
    # The section's note: it comes, changes, stays through another reading and goes.
    got = [announced("send"), announced("send", "step"), announced("refuse"), announced("clear")]
    check("section.status.note", got == [1, 0, 1, 0], {"came, stayed, changed, gone": got})


def main():
    reading(True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "section.mjs"), size="600x900")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        a.inspect.call("appearance", dark=False)

        got = lines(a, ["sometimes", "alpha", "beta", "gamma", "all"])
        check("section.lines.first-none", got == {"sometimes": 0, "alpha": 1, "beta": 1, "gamma": 1, "all": 1}, got)

        # Three rows of one component: a line where one is above, and the tint of each marked row
        # reaches its own corners but the panel's.
        # A corner of a marked row has the row's own tint where it is square, and not where the
        # panel rounds it.
        def corners(row):
            x, y, w, h = drawn(a, row)
            tint = picture(a, (x + 4, y + h / 2, 1, 1), "tint")
            return [picture(a, (x, at, 1, 1), "corner") == tint for at in (y, y + h - 1)]

        for where, first in (("alone", 0), ("between", 1)):
            rows = [f"{where}-{i}" for i in (1, 2, 3)]
            got = lines(a, rows)
            check(f"section.several.lines.{where}", got == {rows[0]: first, rows[1]: 1, rows[2]: 1}, got)
        tinted = {row: corners(row) for row in ("alone-1", "alone-2", "alone-3", "between-1", "between-3")}
        check("section.several.corners", tinted == {"alone-1": [False, True], "alone-2": [True, True], "alone-3": [True, False],
                                                    "between-1": [True, True], "between-3": [True, True]}, tinted)

        def seam(row):
            x, y, w, _ = drawn(a, row)
            tint = picture(a, (x + 4, y + 20, 1, 1), "tint")
            return [picture(a, (at, y - 1, 1, 1), "seam") == tint for at in (x + 2, x + w / 2, x + w - 3)]

        seams = {row: seam(row) for row in ("alone-2", "alone-3", "between-2", "between-3")}
        check("section.several.seam", all(all(s) for s in seams.values()), seams)

        # Read from outside, before anything moves.
        seen = until(linux_reader(a.p.pid), lambda s: any(e.name == "Gamma" for e in s))
        by_name = {}
        for e in seen:
            by_name.setdefault(e.name, []).append(e)
        said = {name: [(e.role, e.description) for e in by_name.get(name, [])] for name in ("Network", "Gamma", "Show All Apps", "Alpha", "Beta")}
        texts = [e.text for e in seen if e.text]
        # The group and its heading, both named by the title (AT-SPI's panel and heading).
        check("section.read.section", sorted(r for r, _ in said["Network"]) == ["39", "83"], said["Network"])
        check("section.read.opens", said["Gamma"] == [(BUTTON, "A line, 12 GB")] and [r for r, _ in said["Show All Apps"]] == [BUTTON], said)
        check("section.read.label-once", len(by_name.get("Alpha", [])) == 1 and "Alpha" not in texts, {"named": said["Alpha"], "texts": texts})
        check("section.read.plain", "Beta" in by_name or "Beta" in texts, {"named": said["Beta"], "texts": texts})

        origin = window_rect(a.p.pid)
        width, height = a.tree()["bounds"][2:]

        def click(x, y):
            assert 0 <= x < width and 0 <= y < height, ("outside the window", x, y)
            pointer("move", int(origin["x"] + x), int(origin["y"] + y))
            pointer("click")
            time.sleep(0.25)

        def count():
            return int(out(a, "pressed"))

        x, y, w, h = find(a.tree(), "gamma")["bounds"]
        panel = drawn(a, "net-panel")
        tile = drawn(a, "tile")
        places = {"start": (panel[0] + 3, y + h / 2), "end": (panel[0] + panel[2] - 3, y + h / 2),
                  "picture": (tile[0] + tile[2] / 2, tile[1] + tile[3] / 2), "title": (tile[0] + tile[2] + 20, y + h / 2)}
        for name, at in places.items():
            was = count()
            click(*at)
            wait_for(lambda: count() > was)
            check(f"section.press.{name}", count() == was + 1, {"at": at, "before": was, "after": count()})
        was = count()
        b = drawn(a, "beta")
        click(b[0] + b[2] / 2, b[1] + b[3] / 2)
        check("section.press.plain", count() == was, {"before": was, "after": count()})

        # A line is drawn where its middle differs from the panel beside its start, 12 pt in.
        ruled = {row: drawn(a, f"{row}-line") for row in ("beta", "gamma", "all")}

        def inked():
            return {row: picture(a, (lx + lw / 2, ly, 1, 1), "line") != picture(a, (panel[0] + 4, ly, 1, 1), "beside") for row, (lx, ly, lw, _) in ruled.items()}

        pointer("move", int(origin["x"] + x + w / 2), int(origin["y"] + y + h / 2))
        rested = inked()
        pointer("down")
        time.sleep(0.15)
        try:
            held = inked()
        finally:
            pointer("up")
        time.sleep(0.25)
        released = inked()
        every = {"beta": True, "gamma": True, "all": True}
        check("section.press.lines", rested == every and held == {"beta": True, "gamma": False, "all": False} and released == every,
              {"rested": rested, "held": held, "released": released})

        # A click leaves no ring; Tab draws one. The pointer is moved off the rows first.
        a.stop()
        a = App(bundle=os.path.join(HERE, "app", "dist", "section.mjs"), size="600x900")
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        a.inspect.call("appearance", dark=False)
        origin = window_rect(a.p.pid)
        row = find(a.tree(), "gamma")["bounds"]
        rest = picture(a, row, "rest")
        click(row[0] + row[2] / 2, row[1] + row[3] / 2)
        pointer("move", int(origin["x"] + width - 2), int(origin["y"] + height - 2))
        time.sleep(0.3)
        clicked = picture(a, row, "clicked")

        stops = []
        a.action("switch", "focus")
        for _ in range(3):
            stops.append(focused(a))
            key("Tab")
        check("section.keys", stops == [["switch"], ["gamma"], ["all"]] and focused(a) == ["take-first"],
              {"stops": stops, "then": focused(a)})
        a.action("switch", "focus")
        key("Tab")
        ringed = picture(a, row, "ringed")
        check("section.ring", rest == clicked and ringed != rest, {"same_after_click": rest == clicked, "differs_from_keyboard": ringed != rest, "focus": focused(a)})

        def places_of():
            return {id: [round(v, 2) for v in drawn(a, id)] for id in ("before-label", "sought", "sought-label", "sought-value", "after-label")}

        was, plain = places_of(), picture(a, drawn(a, "sought"), "unmarked")
        a.action("mark")
        a.inspect.idle(5)
        check("section.marked", places_of() == was and picture(a, drawn(a, "sought"), "marked") != plain, {"before": was, "after": places_of()})

        a.action("take-first")
        a.inspect.idle(5)
        got = lines(a, ["alpha", "beta", "gamma", "all"])
        check("section.lines.after-removal", got == {"alpha": 0, "beta": 1, "gamma": 1, "all": 1}, got)
        a.stop()
        a = App(bundle=os.path.join(HERE, "app", "dist", "sectionParts.mjs"), size="600x900")
        parts(a)
    finally:
        a.stop()
        reading(False)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
