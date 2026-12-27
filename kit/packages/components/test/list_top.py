#!/usr/bin/env python3
"""A list shown with one row first in view (T874): `{ top: key }` in `native.show` and in
`initialScroll`. The app (app/listTop.tsx) has lists of 300 rows in three heights (28, 48 and 80 pt,
told as 28), with a padding of 12 pt above the rows.

A row's place is its top's distance from its list's, in points, in every frame drawn from the first
one that moved (the frame recorder) and at rest.

- `list-top.plain`: 0 in a list with no fade: a row far down, not built before; one back up; one that
  was already in view.
- `.fade`: 40 in a list that fades, the most its fade can be, for the same two moves.
- `.inset`: 8, asked for, in the list that fades.
- `.first`: the list's first row: 0 in a list with no fade, the padding scrolled past as for any
  other row; 12 in a list that fades, which cannot scroll back past its start.
- `.last`: the last row, the list at its end: the row's foot on the list's.
- `.no-such-row`: a key no item has moves nothing.
- `.with-new-rows`: 60 rows added above in the same commit: no frame draws the new list elsewhere.
- `.opens`: a list built there, with the window and later: the later one from its first frame.

It goes through the inspect interface alone. Exit status: the number of failures."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from scroll_into_view import near, places, press  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "listTop.mjs")
PADDING, FADE, INSET = 12, 40, 8


def main():
    if not os.path.exists(BUNDLE):
        check("list-top.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="700x460", painter="cpu", env={"KIT_WATCH_DRAWN": "count,plain,faded,opened,p-*,f-*,o-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


def top(frame, row, area):
    """How far the row's top is below its list's; None when the frame does not draw it."""
    if row not in frame or area not in frame:
        return None
    return round(frame[row]["rect"][1] - frame[area]["rect"][1], 2)


def rows(frame, prefix, area):
    return {id: top(frame, id, area) for id in frame if id.startswith(prefix)}


def shown(a, button, area, row, want):
    """Whether every frame from the first that moved has the row at `want`, and what they had."""
    prefix = row[:2]
    before = rows(places(a), prefix, area)
    frames, after = press(a, button)
    moved = [top(f, row, area) for f in frames if any(before.get(id, at) != at for id, at in rows(f, prefix, area).items()) or not before.keys() & f.keys()]
    rest = top(after, row, area)
    is_right = bool(moved) and all(at is not None and near(at, want) for at in [*moved, rest])
    return is_right, {"row": row, "want": want, "moved": moved[:5], "at_rest": rest, "before": before.get(row), "frames": len(frames)}


def run(a):
    built = top(places(a), "b-k90", "built")

    cases = [shown(a, "plain-far", "plain", "p-k120", 0), shown(a, "plain-back", "plain", "p-k30", 0)]
    in_view = shown(a, "plain-in-view", "plain", "p-k32", 0)
    # Judged only for a row that was in view and not at the top.
    was = in_view[1]["before"]
    cases.append((in_view[0] and was is not None and 0 < was < 300, in_view[1]))
    check("list-top.plain", all(ok for ok, _ in cases), [seen for _, seen in cases])

    frames, after = press(a, "plain-last")
    foot = after["p-k299"]["rect"] if "p-k299" in after else None
    area = after["plain"]["rect"]
    left = None if foot is None else round(area[1] + area[3] - foot[1] - foot[3], 2)
    check("list-top.last", left is not None and near(left), {"below_the_row": left, "frames": len(frames)})

    before = rows(after, "p-", "plain")
    frames, after = press(a, "plain-none")
    check("list-top.no-such-row", bool(before) and all(rows(f, "p-", "plain") == before for f in [*frames, after]), {"frames": len(frames), "rows": len(before)})

    cases = [shown(a, "faded-far", "faded", "f-k120", FADE), shown(a, "faded-back", "faded", "f-k30", FADE)]
    check("list-top.fade", all(ok for ok, _ in cases), [seen for _, seen in cases])
    ok, seen = shown(a, "faded-inset", "faded", "f-k50", INSET)
    check("list-top.inset", ok, seen)

    cases = [shown(a, "plain-first", "plain", "p-k0", 0), shown(a, "faded-first", "faded", "f-k0", PADDING)]
    check("list-top.first", all(ok for ok, _ in cases), [seen for _, seen in cases])

    # 60 rows above, in the commit that asks for the row.
    frames, after = press(a, "add")
    new = [top(f, "f-k30", "faded") for f in frames if (f.get("count") or {}).get("label") == "360"]
    rest = top(after, "f-k30", "faded")
    check("list-top.with-new-rows", bool(new) and all(at is not None and near(at, FADE) for at in [*new, rest]),
          {"frames": len(frames), "with_the_rows": new[:5], "at_rest": rest})

    frames, after = press(a, "open")
    drawn = [top(f, "o-k90", "opened") for f in frames if "opened" in f]
    rest = top(after, "o-k90", "opened")
    check("list-top.opens", built is not None and near(built, FADE) and bool(drawn) and all(at is not None and near(at, FADE) for at in [*drawn, rest]),
          {"with_the_window": built, "later": drawn[:5], "at_rest": rest})


if __name__ == "__main__":
    sys.exit(main())
