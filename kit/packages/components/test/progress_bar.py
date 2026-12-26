#!/usr/bin/env python3
"""The progress bar in motion (src/progressBar.tsx; T804), read from drawn frames of
test/app/progressBar.tsx: a 400 point bar (`bar`), and a marker (`said`) as wide as the share the
app has given, so each frame says both what was measured and what is drawn (the backend's frame
recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`).

Shares, with one more each second (0.1 to 0.6), then nothing:

- `progress-bar.share.first`: the first share is drawn at once;
- `.even`: from the second share until the last is reached, the fill has moved on in every tenth of
  a second: it does not stand still between two updates;
- `.never-above`: no frame draws more than the share given by then;
- `.stops`: after the updates stop it reaches the last share and stays;
- `.done`: the whole share is reached within 300 ms, and on the way, not in a jump;
- `.down`: a share that goes down is set at once;
- `.reduced`: with reduced motion the fill is the share in every frame.

The total not known, over 4 s in which the app renders again every 300 ms:

- `progress-bar.unknown.never-empty`: the track is never without 16 points of segment for more than
  150 ms;
- `.goes-on`: the segments only go forward, no faster than the loop, two periods or more: nothing
  starts them again;
- `.one-speed`: in every fifth of a second they travel at the loop's speed, within 15%;
- `.rounded`: while a segment is at an end of the track, nothing is drawn outside its round end;
- `.reduced`: with reduced motion both segments are outside the track and stay there.

And what assistive technology is told: `progress-bar.role.share` (a progress bar, its name and the
share in whole percents), `.role.unknown` (a progress bar with no value).

    python3 progress_bar.py   # in the headless session (tests/lib/session.sh). Linux only."""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
import caret as C  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "progress-bar")
WIDTH = 400
# A segment's width, what it travels in a period, the period and so the loop's speed, in points a
# second.
SEGMENT, TRAVEL, PERIOD = 160, 560, 1.5
SPEED = TRAVEL / PERIOD
failures = []


def check(name, ok, seen):
    print(("PASS " if ok else "FAIL ") + "progress-bar." + name + ("" if ok else f": {json.dumps(seen)[:1500]}"), flush=True)
    if not ok:
        failures.append(name)


def record(a, act, span, is_looping=False):
    """The frames drawn over `span` seconds from `act`: (ms, {id: rect}). A loop never comes to
    rest, so while one runs there is no idle to wait for."""
    if not is_looping:
        a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    act()
    time.sleep(span)
    a.inspect.present()
    drawn = a.inspect.call("lists", record=False).get("drawn") or []
    return [(f["at"], {k: v["rect"] for k, v in f["nodes"].items()}) for f in drawn]


def widths(frames):
    """(ms, fill, said) of each frame."""
    w = lambda n, id: round(n[id][2], 2) if id in n else 0
    return [(t, w(n, "bar-fill"), w(n, "said")) for t, n in frames]


def at(series, t):
    """The fill drawn at time `t`: the last frame's up to then."""
    return next((fill for u, fill, _ in reversed(series) if u <= t), 0)


def longest(frames, is_so):
    """The longest time, in ms, for which `is_so` held from frame to frame."""
    most, since = 0, None
    for t, n in frames:
        if not is_so(n):
            since = None
        else:
            since = t if since is None else since
            most = max(most, t - since)
    return most


def told(a):
    """What assistive technology is told of the bar."""
    n = find(a.tree(), "bar") or {}
    return {k: n.get(k) for k in ("role", "label", "value")}


def shares(a):
    frames = record(a, lambda: a.action("run"), 7.5)
    s = widths(frames)
    updates = []
    for t, _, said in s:
        if said and (not updates or said != updates[-1][1]):
            updates.append((t, said))
    print(f"MEASURE progress-bar.share: {len(s)} frames; updates (ms, share in pt) {[(round(t - updates[0][0]), w) for t, w in updates] if updates else updates}", flush=True)
    if [w for _, w in updates] != [40, 80, 120, 160, 200, 240]:
        check("share.even", False, {"updates seen": updates})
        return
    first = at(s, updates[0][0] + 40)
    check("share.first", first == 40, {"fill 40 ms after": first})
    start, end = updates[1][0] + 50, updates[-1][0] + 800
    gains = [(round(t - updates[0][0]), round(at(s, t + 100) - at(s, t), 2)) for t in range(int(start), int(end), 25)]
    least = min(g for _, g in gains)
    print(f"MEASURE progress-bar.share.even: least gain in 100 ms {least} pt, over {len(gains)} spans; fill when each share came {[at(s, t - 1) for t, _ in updates]}", flush=True)
    check("share.even", least >= 1.5, {"(ms, pt gained in the 100 ms after)": [g for g in gains if g[1] < 1.5][:12]})
    above = [(round(t - updates[0][0]), fill, said) for t, fill, said in s if fill > max(said, 6) + 0.5]
    check("share.never-above", not above, above[:8])
    moved = [t for (t, fill, _), (_, before, _) in zip(s[1:], s) if fill != before]
    after = (moved[-1] - updates[-1][0]) if moved else None
    print(f"MEASURE progress-bar.share.stops: last movement {after} ms after the last share, at {s[-1][1]} pt", flush=True)
    check("share.stops", s[-1][1] == 240 and after is not None and after <= 1500, {"fill": s[-1][1], "ms": after})

    node = told(a)
    check("role.share", node["role"] == "progressbar" and str(node["label"]).startswith("Copying") and node["value"] == "60", node)

    s = widths(record(a, lambda: a.action("done"), 1.0))
    said = next((t for t, _, w in s if w == WIDTH), None)
    full = next((t for t, fill, _ in s if fill >= WIDTH - 0.5), None)
    between = [fill for _, fill, _ in s if 241 < fill < WIDTH - 1]
    took = None if said is None or full is None else full - said
    print(f"MEASURE progress-bar.share.done: {took} ms, {len(between)} frames on the way", flush=True)
    check("share.done", took is not None and took <= 300 and len(between) >= 3, {"ms": took, "on the way": between[:8]})

    s = widths(record(a, lambda: a.action("back"), 1.0))
    seen = sorted({fill for _, fill, said in s if said == 80})
    check("share.down", seen == [80], {"fills drawn once the share was 80": seen[:12]})

    a.inspect.call("reduced_motion", on=True)
    try:
        s = widths(record(a, lambda: a.action("run"), 4.5))
        off = [(fill, said) for _, fill, said in s if said and abs(fill - said) > 0.5]
        seen = sorted({said for _, _, said in s})
        check("share.reduced", not off and len(seen) >= 4, {"(fill, share)": off[:8], "shares": seen})
    finally:
        a.inspect.call("reduced_motion", on=None)
    # The run ends before the next case starts.
    time.sleep(2.5)


def segments(n):
    """The segments' starts, from the track's."""
    return [rect[0] - n["bar"][0] for part in ("bar-first", "bar-second") for id, rect in n.items() if id.startswith(part)]


def visible(n):
    return sum(max(0, min(WIDTH, x + SEGMENT) - max(0, x)) for x in segments(n))


def outside_ends(a, name):
    """Pixels beside and at the corners of the track's round ends that are more than the white
    around it and the soft edge of the track's own tint (blue 244 at a corner; a segment drawn
    there, unclipped, has none or little)."""
    path = os.path.join(OUT, name)
    a.inspect.call("snapshot", path=path)
    rows = C.read_png(path)[2]
    x, y, w, h = a.inspect.drawn("bar")["bounds"]
    s = 1  # the session's scale
    points = [(x - 2, y + 3), (x + w + 1, y + 3), (x, y), (x, y + h - 1), (x + w - 1, y), (x + w - 1, y + h - 1)]
    return [(px, py, list(rows[int(py * s)][int(px * s)][:3])) for px, py in points if min(rows[int(py * s)][int(px * s)][:3]) < 225]


def unknown(a):
    a.action("unknown")
    time.sleep(0.5)
    node = told(a)
    check("role.unknown", node["role"] == "progressbar" and node["value"] is None, node)
    frames = record(a, lambda: None, 4.0, is_looping=True)
    frames = [(t, n) for t, n in frames if "bar" in n and segments(n)]
    span = (frames[-1][0] - frames[0][0]) if frames else 0
    empty = longest(frames, lambda n: visible(n) < 16)
    print(f"MEASURE progress-bar.unknown: {len(frames)} frames over {round(span)} ms; under 16 pt of segment for at most {round(empty)} ms; least {round(min((visible(n) for _, n in frames), default=0), 1)} pt", flush=True)
    check("unknown.never-empty", span > 3000 and empty <= 150, {"ms under 16 pt": empty, "span": span})
    total, jumps = 0, []
    way = [(frames[0][0], 0)] if frames else []
    for (t0, p), (t1, n) in zip(frames, frames[1:]):
        d = (segments(n)[0] - segments(p)[0]) % TRAVEL
        if d > TRAVEL - 1:  # a hair backwards is rounding
            d -= TRAVEL
        if d > SPEED * (t1 - t0) / 1000 * 1.3 + 4:
            jumps.append((round(t1 - frames[0][0]), round(t1 - t0), round(d, 1)))
        total += d
        way.append((t1, total))
    speeds = []
    for i, (t, x) in enumerate(way):
        later = next(((u, y) for u, y in way[i:] if u - t >= 200), None)
        if later:
            speeds.append((later[1] - x) / (later[0] - t) * 1000)
    low, high = (min(speeds), max(speeds)) if speeds else (0, 0)
    print(f"MEASURE progress-bar.unknown.one-speed: {round(low)} to {round(high)} pt/s over fifths of a second, the loop's {round(SPEED)}", flush=True)
    check("unknown.one-speed", bool(speeds) and low >= SPEED * 0.85 and high <= SPEED * 1.15, {"slowest": low, "fastest": high, "loop": SPEED})
    print(f"MEASURE progress-bar.unknown.goes-on: {round(total)} pt travelled, {len(jumps)} jumps", flush=True)
    check("unknown.goes-on", not jumps and total >= 2 * TRAVEL, {"(ms, ms since the frame before, pt)": jumps[:8], "travelled": total})

    drawn_outside = []
    for i in range(12):
        drawn_outside += outside_ends(a, f"end-{i}.png")
        time.sleep(0.13)
    check("unknown.rounded", not drawn_outside, drawn_outside[:8])

    a.inspect.call("reduced_motion", on=True)
    try:
        time.sleep(1.0)
        a.inspect.present()
        seen = []
        for _ in range(4):
            seen.append([round(a.inspect.drawn(id)["bounds"][0] - a.inspect.drawn("bar")["bounds"][0], 1) for id in ("bar-first", "bar-second") if a.inspect.drawn(id)])
            time.sleep(0.3)
        check("unknown.reduced", all(s == seen[0] and all(x + SEGMENT <= 0.5 or x >= WIDTH - 0.5 for x in s) for s in seen), {"starts": seen})
    finally:
        a.inspect.call("reduced_motion", on=None)


def main():
    os.makedirs(OUT, exist_ok=True)
    bundle = os.path.join(HERE, "app", "dist", "progressBar.mjs")
    a = App(bundle=bundle, size="460x200", n=0, env={"KIT_WATCH_DRAWN": "bar*,said"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        shares(a)
        unknown(a)
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
