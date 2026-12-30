#!/usr/bin/env python3
"""The segmented control's pill (T1893; src/segmentedPill.tsx; test/app/segmented.tsx), read from
every drawn frame (the backend's frame recorder, KIT_WATCH_DRAWN). Run in the session of
packages/components/test/behaviour.sh, part `segmented`.

- `segmented.chosen.*`: over AT-SPI (T2635): a chosen segment is told as checked, which the reader says
  itself, and nothing is announced; one the app does not take is not told.
- `segmented.told-once`: assistive technology is told the segments and nothing else of the control
  (the unseen row under them is hidden from it).
- `segmented.rest`: at rest every control's pill lies exactly over its chosen segment (equal and
  unequal widths, icons only, one beside a disabled segment).
- `segmented.first-draw`: a control mounted after the app's first frame, in an animated batch, has
  its pill over the chosen segment in every frame that draws it.
- `segmented.press.*`, `.back.*`, `.app.*`: from the first segment to the last and back, pressed,
  and chosen by the app: `.travels`, both edges are drawn on their way, never going back, and end
  at the new segment; `.stretches`, the edge ahead is further along than the edge behind, and the
  pill is wider than either segment on the way.
- `segmented.again`: a second press while the pill moves turns it around: no frame has an edge
  further from the frame before than the spring can have gone, and it never gets to the first
  place pressed.
- `segmented.reduced`: with reduced motion asked for, every frame has the pill over the old segment
  or over the new one, so it is never wider and never between.
- `segmented.disabled`, `.refused`: a press on a disabled segment, or one the app does not take,
  moves nothing.
- `segmented.given-up`: a choice the app takes and then gives up: the pill goes out and comes back
  the same way, with no jump.
- `segmented.options`: other options: the pill and the segments are drawn where they were or where
  they are now, never between.
- `segmented.settled`: after the moves, a control's picture is byte for byte the picture of the
  same control drawn anew.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, InspectError, find  # noqa: E402
from assistive import assistive  # noqa: E402
from atspi import Client, said  # noqa: E402
from checks import check, not_judged, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "segmented.mjs")
OUT = os.path.join(KIT, "tests", "results", "segmented")
CONTROLS = ("eq", "own", "icons", "off", "refuse", "back", "opts", "late")
CHOSEN = {"eq": "day", "own": "a", "icons": "clock", "off": "one", "refuse": "one", "back": "one", "opts": "two"}
# The fastest a spring of 0.2 s with no bounce goes, in ways per second (2π / 0.2 / e).
FASTEST = 11.6


def rect(a, id):
    """(left, right) of a node as drawn now."""
    b = a.inspect.call("drawn", ids=[id])[id]["bounds"]
    return b[0], b[0] + b[2]


def near(p, q, slack=0.6):
    return abs(p[0] - q[0]) <= slack and abs(p[1] - q[1]) <= slack


def record(a, act, span=0.8):
    """The frames drawn while `act` runs and `span` seconds more: (ms, nodes)."""
    a.inspect.idle(5)
    time.sleep(0.3)
    a.inspect.call("lists", record=True)
    act()
    time.sleep(span)
    a.inspect.idle(5)
    a.inspect.present()
    return [(f["at"], f["nodes"]) for f in a.inspect.call("lists", record=False).get("drawn") or []]


def edges(frames, id):
    """(ms, left, right) of `id` in each frame that draws it."""
    t0 = frames[0][0] if frames else 0
    return [(round(t - t0), round(n[id]["rect"][0], 1), round(n[id]["rect"][0] + n[id]["rect"][2], 1)) for t, n in frames if id in n]


def jumps(seen, way):
    """The frames where an edge is further from the frame before than a spring over `way` points
    can have gone in the time between them (at least a frame's, and half as much again)."""
    out = []
    for (t0, l0, r0), (t1, l1, r1) in zip(seen, seen[1:]):
        most = FASTEST * way * max(t1 - t0, 17) / 1000 * 1.5 + 2
        if max(abs(l1 - l0), abs(r1 - r0)) > most:
            out.append([t1, l0, r0, l1, r1, round(most, 1)])
    return out


def journey(a, name, act, start, end):
    """The pill of `eq` from the segment `start` to the segment `end`, by `act`."""
    old, new = rect(a, "eq-" + start), rect(a, "eq-" + end)
    frames = record(a, act)
    seen = edges(frames, "eq-pill")
    sign = 1 if new[0] > old[0] else -1
    way = abs(new[0] - old[0])
    share = [((l - old[0]) / (new[0] - old[0]), (r - old[1]) / (new[1] - old[1])) for _, l, r in seen]
    mid = [s for s in share if 0.05 < s[0] < 0.95 or 0.05 < s[1] < 0.95]
    goes_back = [(p, q) for p, q in zip(seen, seen[1:]) if (q[1] - p[1]) * sign < -0.6 or (q[2] - p[2]) * sign < -0.6]
    ends = bool(seen) and near(seen[-1][1:], new)
    left_on_way = {s[1] for s in seen if min(old[0], new[0]) + 2 < s[1] < max(old[0], new[0]) - 2}
    right_on_way = {s[2] for s in seen if min(old[1], new[1]) + 2 < s[2] < max(old[1], new[1]) - 2}
    check(f"segmented.{name}.travels", len(left_on_way) >= 2 and len(right_on_way) >= 2 and not goes_back and ends and not jumps(seen, way),
          {"old": old, "new": new, "frames": seen[:20], "back": goes_back[:3], "jumps": jumps(seen, way)[:3]})
    # Going right the right edge is ahead; going left, the left one.
    ahead = [(s[1] - s[0]) if sign > 0 else (s[0] - s[1]) for s in mid]
    widest = max((r - l for _, l, r in seen), default=0)
    segment = max(old[1] - old[0], new[1] - new[0])
    check(f"segmented.{name}.stretches", bool(ahead) and min(ahead) >= -0.01 and max(ahead) > 0.08 and widest > segment * 1.15,
          {"ahead by": [round(x, 2) for x in ahead[:12]], "widest": widest, "segment": segment})


def resting(a, controls):
    out = {}
    for c in controls:
        pill, segment = rect(a, c + "-pill"), rect(a, f"{c}-{CHOSEN[c]}")
        if not near(pill, segment):
            out[c] = {"pill": pill, "segment": segment}
    return out


def places(frames, id):
    """The different places `id` is drawn at."""
    return sorted({s[1:] for s in edges(frames, id)})


def press_if_taken(a, id):
    """A press on what may be disabled: the inspect interface refuses one that nothing takes."""
    try:
        a.action(id)
    except InspectError as e:
        if "declined" not in str(e):
            raise


def never_between(a, name, act, ids):
    """`act` moves what `ids` name by the layout alone: each frame has each of them where it was
    before or where it is after, and at least one has moved."""
    before = {id: rect(a, id) for id in ids}
    frames = record(a, act)
    after = {id: rect(a, id) for id in ids}
    bad = {id: [p for p in places(frames, id) if not (near(p, before[id]) or near(p, after[id]))] for id in ids}
    moved = [id for id in ids if not near(before[id], after[id], 2)]
    check(name, bool(moved) and not any(bad.values()), {"before": before, "after": after, "between": {id: p[:8] for id, p in bad.items() if p}})


def picture(a, id, name):
    path = os.path.join(OUT, name)
    a.inspect.call("snapshot", path=path, id=id)
    with open(path, "rb") as f:
        return f.read()


def chosen():
    assistive(True)
    a = App(bundle=BUNDLE, size="760x560")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)

        # What the reader is told: each segment that becomes checked, and no announcement beside it.
        names = {c.find(n)["path"]: n for n in ("week", "month", "year")}

        def told(name, want, *acts):
            with c.events() as heard:
                for act in acts:
                    a.action(act)
                    a.inspect.idle(5)
                    time.sleep(0.3)
            checked = [names.get(l.split(":")[0], l.split(":")[0]) for l in heard.lines if "StateChanged ('checked', 1," in l]
            check(f"segmented.chosen.{name}", (checked, said(heard.lines)) == (want, []), {"checked": checked, "want": want, "said": said(heard.lines)})

        told("a-pick", ["month"], "eq-month")
        told("each-pick", ["week", "month"], "eq-week", "eq-month")
        told("the-apps", ["year"], "choose")
        told("not-a-refused-one", [], "refuse-two")
    finally:
        a.stop()


def main():
    os.makedirs(OUT, exist_ok=True)
    a = App(bundle=BUNDLE, size="760x560", env={"KIT_WATCH_DRAWN": ",".join(c + "-*" for c in CONTROLS)})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.4)
        told = [(c.get("role"), c.get("label")) for c in find(a.tree(), "eq").get("children", [])]
        check("segmented.told-once", told == [("radio", v) for v in ("day", "week", "month", "quarter", "year")], told)
        wrong = resting(a, CHOSEN)
        check("segmented.rest", not wrong, wrong)
        a.inspect.call("snapshot", path=os.path.join(OUT, "rest.png"))

        frames = record(a, lambda: a.action("mount"))
        seen, segment = edges(frames, "late-pill"), rect(a, "late-c")
        check("segmented.first-draw", bool(seen) and all(near(s[1:], segment) for s in seen), {"segment": segment, "frames": seen[:8]})

        journey(a, "press", lambda: a.action("eq-year"), "day", "year")
        journey(a, "back", lambda: a.action("eq-day"), "year", "day")
        journey(a, "app", lambda: a.action("choose"), "day", "year")
        a.action("reset")
        time.sleep(0.6)

        day, week, year = rect(a, "eq-day"), rect(a, "eq-week"), rect(a, "eq-year")

        def twice():
            a.action("eq-year")
            time.sleep(0.06)
            a.action("eq-week")

        seen = edges(record(a, twice), "eq-pill")
        far = max((r for _, _, r in seen), default=0)
        told = {"frames": seen[:24], "furthest": far, "week": week, "year": year, "jumps": jumps(seen, year[0] - day[0])[:4]}
        if far >= year[1] - 2 and near(seen[-1][1:], week) and not told["jumps"]:
            not_judged("segmented.again", "the second press came after the pill had arrived", told)
        else:
            check("segmented.again", week[1] + 10 < far < year[1] - 2 and near(seen[-1][1:], week) and not told["jumps"], told)

        a.inspect.call("reduced_motion", on=True)
        try:
            a.inspect.idle(5)
            time.sleep(0.4)
            bad, all_seen = [], []
            for start, end in (("week", "year"), ("year", "day")):
                old, new = rect(a, "eq-" + start), rect(a, "eq-" + end)
                seen = edges(record(a, lambda: a.action("eq-" + end)), "eq-pill")
                all_seen.append(seen[:6])
                bad += [s for s in seen if not (near(s[1:], old) or near(s[1:], new))]
                if not seen or not near(seen[-1][1:], new):
                    bad.append(["did not arrive", end])
            check("segmented.reduced", not bad, {"elsewhere": bad[:8], "frames": all_seen})
        finally:
            a.inspect.call("reduced_motion", on=None)

        for name, id, control in (("disabled", "off-two", "off"), ("refused", "refuse-two", "refuse")):
            was = rect(a, control + "-pill")
            frames = record(a, lambda: press_if_taken(a, id))
            seen = places(frames, control + "-pill")
            told = {"was": was, "seen": seen, "now": rect(a, control + "-pill")}
            if name == "refused":
                told["asked"] = find(a.tree(), "asked")
            check(f"segmented.{name}", all(near(p, was) for p in seen) and near(told["now"], was)
                  and (name != "refused" or "asked: 1" in str(told["asked"])), told)

        one, two = rect(a, "back-one"), rect(a, "back-two")
        seen = edges(record(a, lambda: a.action("back-two")), "back-pill")
        furthest = max((l for _, l, _ in seen), default=0)
        way = two[0] - one[0]
        check("segmented.given-up", furthest > one[0] + 0.3 * way and near(seen[-1][1:], one) and not jumps(seen, way)
              and len({l for _, l, _ in seen if one[0] + 2 < l < two[0] - 2}) >= 3, {"one": one, "two": two, "frames": seen[:28], "jumps": jumps(seen, way)[:4]})

        never_between(a, "segmented.options", lambda: a.action("rename"), ["opts-pill", "opts-one", "opts-two"])
        a.action("eq-month")
        time.sleep(0.8)
        moved = picture(a, "eq", "moved.png")
        a.action("fresh")
        time.sleep(0.8)
        anew = picture(a, "eq", "anew.png")
        check("segmented.settled", moved == anew, {"bytes": [len(moved), len(anew)]})
    finally:
        a.stop()
    chosen()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
