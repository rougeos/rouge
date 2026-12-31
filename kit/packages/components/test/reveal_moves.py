#!/usr/bin/env python3
"""What moves as a program brings it into view, and what is there at once (T2842;
kit/docs/scrolling.md, "Bringing into view"), judged on the drawn frames of app/revealMoves.tsx:
for the scroll area, the list, the table, the icon grid and the strip of thumbnails,

- `reveal-moves.PART.program`: asked for more than a second after a press, the view passes through
  places on the way, never turning back, and ends at the row;
- `reveal-moves.PART.press`: asked for in the press's own handler, it is there in one step;
- `reveal-moves.PART.far`: a row many views away is travelled to from two views off at most;
- `reveal-moves.PART.new`, `.fed`: built already showing a row, or given its rows with the row,
  every frame that has rows has them in place;
- `reveal-moves.PART.reduced-motion`: one step;
- `reveal-moves.PART.second`: asked for another row while it moves, it goes on to that one, with no
  step back and no jump.

On the scroll area and the list: `.keys` (the arrows move at once), and `.wheel` and `.pointer` (a
wheel, and a press, taking over while it moves). The area is moved by `native.reveal`;
`reveal-moves.nest.pointer` is the same for an element inside a strip inside the area. Those need the session's input: Linux only.

`reveal-moves.strip.program` is the strip that scrolls sideways, which the renderer only jumps: it
is KNOWN until the renderer has our patch (patches/rune/proposed/sideways-reveal-glides.patch).

Exit status: the number of failures."""
import os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, known_or_check, not_judged  # noqa: E402
from kitapp import App, centre, pointer  # noqa: E402

# Half a point, what the display's pixels may round.
NEAR = 0.6
# The view's height (width, for the strip).
VIEW = 240
# Each part: its rows' testIDs, the element that stands still around them, the axis. The digits
# after the part's name count the mounts.
PARTS = {
    "area": (r"area\d+-r(\d+)", r"area\d+", 1),
    "list": (r"list\d+-r(\d+)", r"list\d+", 1),
    "table": (r"table\d+-r(\d+)", r"table\d+", 1),
    "grid": (r"grid\d+-r(\d+)", r"grid\d+", 1),
    "thumbs": (r"thumbs\d+-thumbnail-(\d+)", r"thumbs\d+-thumbnails", 1),
    "strip": (r"strip\d+-r(\d+)", r"strip\d+", 0),
    "nest": (r"nest\d+-r(\d+)", r"nest\d+", 1),
}
# Long enough for a move asked for 1.2 s after its press to have ended.
WAIT = 2.4


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "revealMoves.mjs"), size="640x420",
            painter="shipped" if sys.platform == "darwin" else "cpu",
            env={"KIT_WATCH_DRAWN": "area*,list*,table*,grid*,thumbs*,strip*,nest*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


class Part:
    """One part, shown anew and at rest: how far a frame has it scrolled, from any row it drew."""

    def __init__(self, a, name):
        rows_id, area_id, self.axis = PARTS[name]
        self.name, self.rows_id, self.area_id = name, re.compile(rows_id), re.compile(area_id)
        a.action(f"show-{name}")
        time.sleep(0.6)
        a.inspect.idle(5)
        # At the start: the first row, and how far the next line of rows is from it.
        rows, area = self.read(a)
        if not rows or area is None:
            raise RuntimeError(f"{name}: no rows: {sorted(ids(a.tree()))[:80]}")
        starts = sorted({rows[n] for n in rows})
        self.first = min(rows)
        self.across = sum(1 for n in rows if abs(rows[n] - starts[0]) < NEAR)
        self.pitch = starts[1] - starts[0]
        self.lead = rows[self.first] - area - (self.first // self.across) * self.pitch

    def number(self, id):
        found = self.rows_id.fullmatch(id)
        return int(found[1]) - (1 if self.name == "thumbs" else 0) if found else None

    def read(self, a):
        """The rows in the tree now, number to place, and the area's place."""
        rows, area = {}, None
        for n in nodes(a.tree()):
            id, b = n.get("id") or "", n.get("bounds")
            if b and self.area_id.fullmatch(id):
                area = b[self.axis]
            if b and self.number(id) is not None:
                rows[self.number(id)] = b[self.axis]
        return rows, area

    def offset(self, frame):
        """How far a drawn frame has it scrolled; None for a frame with no row of it."""
        area = next((v for id, v in frame.items() if self.area_id.fullmatch(id)), None)
        rows = sorted((self.number(id), v["rect"][self.axis]) for id, v in frame.items() if self.number(id) is not None)
        if not area or not rows:
            return None
        number, place = rows[len(rows) // 2]
        return round(self.lead + (number // self.across) * self.pitch - (place - area["rect"][self.axis]), 1)

    def now(self, a):
        """How far the tree has it scrolled now."""
        rows, area = self.read(a)
        if not rows or area is None:
            return None
        number = sorted(rows)[len(rows) // 2]
        return self.lead + (number // self.across) * self.pitch - (rows[number] - area)

    def element(self, a):
        """The testID of the element that stands still, as mounted now."""
        return next(n["id"] for n in nodes(a.tree()) if self.area_id.fullmatch(n.get("id") or ""))


def nodes(tree):
    stack = [tree]
    while stack:
        n = stack.pop()
        for c in n if isinstance(n, list) else [n]:
            yield c
            stack.append(c.get("children") or [])


def ids(tree):
    return [n["id"] for n in nodes(tree) if n.get("id")]


def travel(a, part, act, wait=WAIT):
    """The places the frames drawn while `act` runs have it at, each once, in order."""
    a.inspect.call("lists", record=True)
    act()
    time.sleep(wait)
    a.inspect.idle(5)
    drawn = a.inspect.call("lists", record=False).get("drawn") or []
    out = []
    for f in drawn:
        o = part.offset(f["nodes"])
        if o is not None and (not out or abs(out[-1] - o) > NEAR):
            out.append(o)
    return out


def between(places, start=0.0):
    """The places on the way: neither where it started nor where it ended."""
    return [p for p in places if abs(p - start) > NEAR and abs(p - places[-1]) > NEAR] if places else []


def is_one_way(places):
    steps = [b - a for a, b in zip(places, places[1:])]
    return all(s >= -NEAR for s in steps) or all(s <= NEAR for s in steps)


def moved(a, name, places, is_known=False):
    seen = {"places": places[:40], "frames_between": len(between(places))}
    ok = len(places) > 1 and len(between(places)) >= 2 and is_one_way(places) and places[-1] > NEAR
    if is_known:
        known_or_check(name, ok, seen, "T2842: the renderer only jumps sideways (patches/rune/proposed/sideways-reveal-glides.patch)")
    else:
        check(name, ok, seen)


def at_once(name, places):
    """There in one step: no place between where it was and where it ended."""
    check(name, bool(places) and not between(places) and places[-1] > NEAR, {"places": places[:40]})


def run(a):
    for name in ("area", "list", "table", "grid", "thumbs"):
        part = Part(a, name)
        places = travel(a, part, lambda: a.action("later-near"))
        moved(a, f"reveal-moves.{name}.program", places)

        part = Part(a, name)
        at_once(f"reveal-moves.{name}.press", travel(a, part, lambda: a.action("now"), 0.8))

        part = Part(a, name)
        places = travel(a, part, lambda: a.action("later-far"))
        way = between(places)
        check(f"reveal-moves.{name}.far", len(places) > 1 and len(way) >= 2 and is_one_way(places) and places[-1] - min(way, default=0) <= 2 * VIEW + NEAR,
              {"places": places[:40]})

        part = Part(a, name)
        places = travel(a, part, lambda: a.action("later-two"))
        # A step as long as the view is only the cut to two views from the new target.
        end = places[-1] if places else 0
        # (The first step is the first target's own cut, judged by `.far`.)
        jumps = [y for x, y in zip(places[1:], places[2:]) if abs(y - x) >= VIEW and abs(end - y - 2 * VIEW) > 30]
        check(f"reveal-moves.{name}.second", len(between(places)) >= 3 and is_one_way(places) and not jumps,
              {"places": places[:60], "jumps": jumps})

        for how in ("new", "fed"):
            part = Part(a, name)
            places = travel(a, part, lambda: a.action(f"later-{how}"))
            # The first place of `new` is the one before it is replaced, at the start.
            rest = places[1:] if places and abs(places[0]) <= NEAR else places
            check(f"reveal-moves.{name}.{how}", len(rest) == 1 and rest[0] > VIEW, {"places": places[:40]})

        part = Part(a, name)
        a.inspect.call("reduced_motion", on=True)
        try:
            places = travel(a, part, lambda: a.action("later-near"))
        finally:
            a.inspect.call("reduced_motion", on=None)
        at_once(f"reveal-moves.{name}.reduced-motion", places)

    part = Part(a, "strip")
    moved(a, "reveal-moves.strip.program", travel(a, part, lambda: a.action("later-near")), is_known=True)
    part = Part(a, "strip")
    at_once("reveal-moves.strip.press", travel(a, part, lambda: a.action("now"), 0.8))

    if sys.platform != "darwin":
        keys(a)
        for name in ("area", "list"):
            takes_over(a, name)
        # `native.reveal` of an element whose nearest area is not the one that moves.
        takes_over(a, "nest", ("pointer",))


def keys(a):
    """The arrows walk the list past its end: each step is there at once."""
    import rings

    part = Part(a, "list")
    x, y = centre(a, next(id for id in ids(a.tree()) if part.number(id) == 1))
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(1.3)

    def walk():
        for _ in range(12):
            rings.key("Down")
    places = travel(a, part, walk, 0.5)
    steps = [b - a for a, b in zip(places, places[1:])]
    # Past the view's end each key scrolls by a row: a move with places between has smaller steps.
    check("reveal-moves.list.keys", len(places) > 2 and all(s >= part.pitch - NEAR for s in steps[1:]) and len(places) <= 13,
          {"places": places, "row": part.pitch})


def takes_over(a, name, inputs=("wheel", "pointer")):
    """A wheel, and a press, while the program's move to the far row is under way."""
    for how in inputs:
        part = Part(a, name)
        x, y = centre(a, part.element(a))
        pointer("move", int(x), int(y))
        a.inspect.call("lists", record=True)
        a.action("later-far")
        deadline, started = time.time() + 3, False
        while time.time() < deadline and not started:
            at = part.now(a)
            started = at is not None and at > part.pitch
        if how == "wheel":
            pointer("scroll", -30)
        else:
            pointer("click")
        time.sleep(0.8)
        a.inspect.idle(5)
        drawn = a.inspect.call("lists", record=False).get("drawn") or []
        places = [o for o in (part.offset(f["nodes"]) for f in drawn) if o is not None]
        end = part.now(a)
        time.sleep(0.3)
        target = 80 * part.pitch - VIEW
        seen = {"ended_at": round(end, 1), "row_80_would_be_about": target, "last_places": places[-5:]}
        if not started:
            not_judged(f"reveal-moves.{name}.{how}", "the move was not seen to start", seen)
        elif abs(end - target) < 3 * part.pitch and len(between(places)) < 2:
            not_judged(f"reveal-moves.{name}.{how}", "the move had ended before the input", seen)
        else:
            check(f"reveal-moves.{name}.{how}", abs(end - target) > 3 * part.pitch and abs(part.now(a) - end) < NEAR, seen)


if __name__ == "__main__":
    sys.exit(main())
