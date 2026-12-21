#!/usr/bin/env python3
"""The animated number (src/animatedNumber.tsx; T283), read from drawn frames of
test/app/animatedNumber.tsx: two numbers on one value, between two words each.

Every frame the window draws records the digits, the number's row and its neighbors (the
backend's frame recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`). The checks:

- `animated-number.first-render`: a number mounted after the app's first frame, in an animated
  batch, is drawn at rest from its first frame: no digit moves, fades or leaves.
- `animated-number.roll-up`, `.roll-down`: a change rolls the changed digits (up as the value
  grows: the old digit leaves upward while the new one comes from below; down the other way), and
  a digit that did not change does not move.
- `animated-number.clipped`: in every frame of a roll, what is drawn of each digit lies inside the
  number's row (its line box); and a picture taken mid-roll has no ink above or below it.
- `animated-number.settled`: after a change has settled, the number's picture is byte for byte the
  picture of the same value drawn from nothing (9 to 10, 10 to 9, a jump of 1000, after the
  bursts).
- `animated-number.steady`: with steady width, the word after the number does not move while
  digits roll (and they did roll); `animated-number.slide`: without it, a change of width moves the word after it
  through frames between its two places (it slides, it does not jump).
- `animated-number.burst`, `.every-frame`: 200 changes in a second (one every 5 ms), and a count
  by one every 16 ms for a second: the last value is the one shown, the label says it, and once
  settled the same elements are drawn as before the burst, none of them leaving (nothing left
  behind). `.readable`: from the frame that shows the second value on (a change that comes while
  the last one rolls swaps at once), every place shows a digit at more than half its ink in every
  frame, and no place has more than two glyphs with ink (opacity above 0.05). `.resumes`: a
  change half a second after the stream rolls again. Also printed: the largest step a digit takes
  between two frames.
- `animated-number.reduced-motion`: with reduced motion asked for (the inspect request
  `reduced_motion`), a change moves no digit: no frame draws one anywhere but at its place, and the digits fade
  (what the product does: a short fade, no travel).
- `animated-number.exit-visible.first-render`, `.made-by-a-change`: the leaving digit is seen to
  roll out: it keeps at least half its ink until it has travelled a quarter of the line, and it is
  drawn for at least 40% of the roll (from the change until the entering digit is at its place);
  once for a digit of the first render, once for a digit a change made (which, until 2026-12-21,
  left at once). Timing: frames are read as drawn, so a loaded machine draws fewer of them but the
  shares hold.
- `animated-number.label`: assistive technology sees the number as one element named by its
  text, and no digit of it.
- `animated-number.blur.leaving`, `.entering`: the blur fade (the default, by size: 2 points for
  these digits). The leaving digit is drawn blurred in some frame, never by more than the radius,
  and not while it is still whole (the blur follows its fade); the entering one is drawn blurred
  while it fades in, and sharp once at its place. `.rest`: once settled, nothing is drawn
  blurred. `.reduced`: with reduced motion no frame is drawn blurred. The blur is read from the
  frame recorder (the radius each digit is drawn with). Also printed: the blur against the
  opacity, frame by frame.
- `blur-fade.in`, `.out`: the blur fade on things that are not digits (test/app/animatedNumber.tsx,
  "Faders"): a 300 by 200 point panel by size, a square at 4 points, a square with enter-blur
  (by size, 5 points) and a square with a plain fade. In every frame of the entrance and of the
  exit, each is drawn with the blur its radius gives at its opacity, R times (1 - opacity),
  within a quarter of a point (the blur follows the fade, on its curve); each blurs by at least
  a third of its radius in some frame and never by more than it; the plain one never blurs.
  Printed: the blur at fixed moments (opacity 0.25, 0.5, 0.75) for each. `.rest`: once settled,
  nothing is drawn blurred, and the faders' picture is byte for byte the picture of the same
  faders shown at once from nothing. `.reduced`: with reduced motion, they fade and no frame
  is drawn blurred.

Timing: the mid-roll picture is taken about 60 ms after the change; on a loaded machine it may
come after the roll has settled, and then that part prints UNJUDGED (not a pass).

    python3 animated_number.py   # in the headless session (tests/lib/session.sh). Linux only."""
import json, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from caret import read_png  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "animated-number")
# The units digit of each stream's second value (test/app/animatedNumber.tsx): 1000 + 7919 % 9000
# = 8919 for the burst, 1176 for the count.
SECOND = {"burst": "an-0-9", "every-frame": "an-0-6"}
failures = []


def check(name, ok, seen):
    print(("PASS " if ok else "FAIL ") + name + ("" if ok else f": {json.dumps(seen)[:1500]}"), flush=True)
    if not ok:
        failures.append(name)


def unjudged(name, why):
    print(f"UNJUDGED {name}: {why}", flush=True)


def record(a, act, settle=0.9):
    """The frames drawn while `act` runs and the motion settles: a list of {id: node} per frame."""
    a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(settle)
    a.inspect.idle(5)
    # One more frame, drawn even with nothing changed: the last frame is the settled one (an idle
    # window draws nothing of its own).
    a.inspect.present()
    run = a.inspect.call("lists", record=False)
    return [f["nodes"] for f in run.get("drawn") or []]


def record_timed(a, act, settle=0.9):
    """As `record`, each frame with the time it was drawn: a list of (ms, {id: node})."""
    a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(settle)
    a.inspect.idle(5)
    a.inspect.present()
    run = a.inspect.call("lists", record=False)
    return [(f["at"], f["nodes"]) for f in run.get("drawn") or []]


def exit_series(frames, row, old, new):
    """The leaving digit `old` and the entering `new` over a roll, from the first frame that draws
    the old one leaving: [ms, old opacity, old travel, old visible share, new opacity, new travel],
    travel as a share of the line (0 at rest, 1 a whole line away), visible share the part of the
    digit's height the line's clip leaves."""
    out, t0 = [], None
    for at, f in frames:
        r = f.get(row, {}).get("rect")
        o, n = f.get(old), f.get(new)
        if not r or not o or not o.get("exiting"):
            continue
        t0 = at if t0 is None else t0
        h = r[3] or 1
        vis = o.get("visible")
        out.append([round(at - t0, 1), round(o["opacity"], 2), round(abs(o["rect"][1] - r[1]) / h, 2),
                    round((vis[3] if vis else 0) / max(o["rect"][3], 1), 2),
                    round(n["opacity"], 2) if n else None, round(abs(n["rect"][1] - r[1]) / h, 2) if n else None])
    return out


def press(a, id):
    a.action(id, "press")


def digits(frame, prefix):
    """The digits of number `prefix` in a frame: {id: node}."""
    return {k: v for k, v in frame.items() if k.startswith(prefix + "-") and k.split("-")[1].isdigit()}


def bare(k):
    """A digit's id without the count of swaps at once (`an-0-4-s12` is `an-0-4`)."""
    return re.sub(r"-s\d+$", "", k)


def set_to(a, button):
    """Sets the value and waits until a next change rolls: a change less than 350 ms after the
    last swaps at once (animatedNumber.tsx)."""
    press(a, button)
    a.inspect.idle(5)
    time.sleep(0.45)


# What the leaving digit must show (animated-number.exit-visible): it keeps at least half its ink
# until it has travelled LEAVE_TRAVEL of the line, and it is drawn (any ink, some of it inside the
# line) for at least LEAVE_SHARE of the roll, the roll being the time from the change until the
# entering digit reaches its place.
LEAVE_FLOOR = 0.5
LEAVE_TRAVEL = 0.25
LEAVE_SHARE = 0.4


def leaving_seen(timed, row, old, new, name):
    """Checks that `old` rolls out visibly while `new` rolls in (timed: record_timed's frames)."""
    t0 = t_rest = None
    travel_whole, drawn_ms, last_drawn = 0.0, 0.0, None
    series = exit_series(timed, row, old, new)
    for at, f in timed:
        r, o, n = f.get(row, {}).get("rect"), f.get(old), f.get(new)
        if not r:
            continue
        if t0 is None and (o is None or o.get("exiting")) and n is not None:
            t0 = at
        if t0 is None:
            continue
        if n is not None and t_rest is None and abs(n["rect"][1] - r[1]) < 0.5:
            t_rest = at
        if o is not None and o.get("exiting"):
            share = abs(o["rect"][1] - r[1]) / r[3]
            vis = o.get("visible")
            if o["opacity"] >= LEAVE_FLOOR:
                travel_whole = max(travel_whole, share)
            if o["opacity"] > 0.05 and vis and vis[3] > 0:
                last_drawn = at
    roll_ms = (t_rest - t0) if t0 is not None and t_rest is not None else None
    drawn_ms = (last_drawn - t0) if last_drawn is not None and t0 is not None else 0.0
    print(f"MEASURE animated-number.exit-visible.{name}: roll {roll_ms} ms, drawn for {round(drawn_ms, 1)} ms, travelled {round(travel_whole, 2)} of the line at opacity {LEAVE_FLOOR} or more; [ms, old opacity, old travel, old visible, new opacity, new travel] {json.dumps(series)}", flush=True)
    ok = bool(roll_ms) and travel_whole >= LEAVE_TRAVEL and drawn_ms >= LEAVE_SHARE * roll_ms
    check(f"animated-number.exit-visible.{name}", ok, {"roll_ms": roll_ms, "drawn_ms": round(drawn_ms, 1), "travel_whole": round(travel_whole, 2), "frames": len(series)})


# The blur fade's radius by size for the test app's digits: an eighth of a digit's smaller side
# (its width, about 8 points) is under the floor of 2 points.
BLUR_RADIUS = 2.0


def blur_fades(timed, row, old, new):
    frames = [f for _, f in timed]
    gone = [f[old] for f in frames if old in f and f[old]["exiting"]]
    come = [f[new] for f in frames if new in f]
    print("MEASURE animated-number.blur: leaving " + " ".join(f"{o['opacity']:.2f}/{o.get('blur', 0):.2f}" for o in gone)
          + " | entering " + " ".join(f"{n['opacity']:.2f}/{n.get('blur', 0):.2f}" for n in come), flush=True)
    most = max((o.get("blur", 0) for o in gone), default=0)
    whole_blurred = [o.get("blur", 0) for o in gone if o["opacity"] > 0.999 and o.get("blur", 0) > 0.01]
    check("animated-number.blur.leaving", 0.3 < most <= BLUR_RADIUS + 0.01 and not whole_blurred,
          {"most": most, "blurred while whole": whole_blurred[:6], "frames": len(gone)})
    fading_in = [n.get("blur", 0) for n in come if n["opacity"] < 0.95]
    check("animated-number.blur.entering", any(b > 0.1 for b in fading_in) and bool(come) and come[-1].get("blur", 0) == 0,
          {"while fading in": fading_in[:8], "last": come[-1].get("blur") if come else None})
    last = frames[-1] if frames else {}
    blurred = {k: v.get("blur") for k, v in last.items() if isinstance(v, dict) and v.get("blur", 0) > 0}
    check("animated-number.blur.rest", bool(last) and not blurred, blurred)


# The faders and the radius each is drawn with at opacity 0 (test/app/animatedNumber.tsx).
FADERS = {"bf-panel": 12.0, "bf-box": 4.0, "bf-blur": 5.0, "bf-plain": 0.0}


def fader_frames(frames, id, leaving):
    return [f[id] for f in frames if id in f and bool(f[id]["exiting"]) == leaving and f[id]["opacity"] < 0.999]


def blur_follows_fade(frames, name, leaving):
    off, low, seen = {}, {}, {}
    for id, radius in FADERS.items():
        fs = fader_frames(frames, id, leaving)
        off[id] = [[round(n["opacity"], 3), round(n.get("blur", 0), 3)] for n in fs
                   if abs(n.get("blur", 0) - radius * (1 - n["opacity"])) > 0.25 or n.get("blur", 0) > radius + 0.01]
        most = max((n.get("blur", 0) for n in fs), default=0)
        if not fs or (radius > 0 and most < radius / 3):
            low[id] = [len(fs), most]
        at = lambda o: min(fs, key=lambda n: abs(n["opacity"] - o), default=None)
        seen[id] = {str(o): (lambda n: n and [round(n["opacity"], 2), round(n.get("blur", 0), 2)])(at(o)) for o in (0.25, 0.5, 0.75)}
    print(f"MEASURE blur-fade.{name}: [opacity, blur] at fixed moments {json.dumps(seen)}", flush=True)
    check(f"blur-fade.{name}", not any(off.values()) and not low, {"off": {k: v[:6] for k, v in off.items() if v}, "too little": low})


def snapshot_rect(a, rect, name):
    path = os.path.join(OUT, name)
    a.inspect.call("snapshot", path=path, rect=rect)
    with open(path, "rb") as f:
        return f.read()


def faders(a):
    frames = record(a, lambda: press(a, "bf-toggle"))
    blur_follows_fade(frames, "in", False)
    last = frames[-1] if frames else {}
    blurred = {k: v.get("blur") for k, v in last.items() if k in FADERS and v.get("blur", 0) > 0}
    p = find(a.tree(), "bf-panel")
    area = p and [p["bounds"][0], p["bounds"][1], 600, p["bounds"][3]]
    shown = area and snapshot_rect(a, area, "faders-shown.png")
    press(a, "bf-fresh")
    a.inspect.idle(5)
    time.sleep(0.3)
    fresh = area and snapshot_rect(a, area, "faders-fresh.png")
    check("blur-fade.rest", bool(last) and not blurred and bool(shown) and shown == fresh, {"blurred": blurred, "same picture": shown == fresh})
    frames = record(a, lambda: press(a, "bf-toggle"))
    blur_follows_fade(frames, "out", True)


def work(a, act, settle=0.9):
    """Each frame's own work while `act` runs and settles (update plus encode, ms), and the
    intervals between frames."""
    a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(settle)
    a.inspect.idle(5)
    run = a.inspect.call("lists", record=False)
    fs = [f for f in run.get("frames") or [] if f.get("update") is not None]
    own = sorted(f["update"] + f["encode"] for f in fs)
    ats = [f["at"] for f in fs]
    gaps = sorted(b - c for c, b in zip(ats, ats[1:]))
    mid = lambda v: v[len(v) // 2] if v else None
    return {"frames": len(fs), "work median": mid(own), "work max": own[-1] if own else None,
            "interval median": mid(gaps), "interval max": gaps[-1] if gaps else None}


def cost(a):
    """What a blur fade costs a frame, against a plain fade: the faders in and out, and a roll of
    the digits. A measurement, not a check: printed only."""
    seen = {}
    for kind in ("blur", "plain"):
        set_to(a, "b-nine")
        seen[f"{kind} faders in"] = work(a, lambda: press(a, "bf-toggle"))
        seen[f"{kind} faders out"] = work(a, lambda: press(a, "bf-toggle"))
        seen[f"{kind} roll"] = work(a, lambda: press(a, "b-jump"))
        press(a, "bf-no-blur")
    for k, v in seen.items():
        print(f"MEASURE blur-fade.cost {k}: {json.dumps(v)}", flush=True)


def snapshot(a, id, name):
    path = os.path.join(OUT, name)
    a.inspect.call("snapshot", path=path, id=id)
    with open(path, "rb") as f:
        return f.read()


def settled_equals_fresh(a, name):
    """The number's picture now, and after it is drawn again from nothing at its value."""
    a.inspect.idle(5)
    time.sleep(0.4)
    before = {n: snapshot(a, n, f"{name}-{n}-changed.png") for n in ("an", "as")}
    press(a, "b-fresh")
    a.inspect.idle(5)
    time.sleep(0.3)
    after = {n: snapshot(a, n, f"{name}-{n}-fresh.png") for n in ("an", "as")}
    check(f"animated-number.settled.{name}", before == after, {n: [len(before[n]), len(after[n])] for n in before if before[n] != after[n]})


def label_of(a, id):
    n = find(a.tree(), id)
    return n and n.get("label")


def main():
    os.makedirs(OUT, exist_ok=True)
    bundle = os.path.join(HERE, "app", "dist", "animatedNumber.mjs")
    a = App(bundle=bundle, size="720x680", env={"KIT_WATCH_DRAWN": "an,as,am,an-*,as-*,am-*,bf-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.4)
        if os.environ.get("AN_NO_BLUR"):  # DEBUG T283
            press(a, "bf-no-blur")
        if os.environ.get("AN_POINTS"):  # DEBUG T283
            press(a, "bf-points")

        # The first render: mounted in an animated batch, drawn at rest.
        frames = record(a, lambda: press(a, "am-show"), 0.6)
        am = [digits(f, "am") for f in frames if digits(f, "am")]
        ys = {k: {round(v["rect"][1], 2) for f in am for kk, v in f.items() if kk == k} for k in (am[-1] if am else {})}
        moved = {k: sorted(v) for k, v in ys.items() if len(v) > 1}
        faded = [v["opacity"] for f in am for v in f.values() if v["opacity"] < 0.999 or v["exiting"]]
        check("animated-number.first-render", bool(am) and not moved and not faded, {"frames": len(am), "moved": moved, "faded": faded[:10]})

        # 9 to 10: the units roll up, the tens come in from below; the label is the text.
        timed = record_timed(a, lambda: press(a, "b-inc"))
        frames = [f for _, f in timed]
        leaving_seen(timed, "an", "an-0-9", "an-0-0", "first-render")
        row = [f["an"]["rect"] for f in frames if "an" in f]
        rest = row[-1] if row else None
        old = [f["an-0-9"] for f in frames if "an-0-9" in f and f["an-0-9"]["exiting"]]
        new = [f["an-0-0"] for f in frames if "an-0-0" in f]
        up = rest and any(o["rect"][1] < rest[1] - 1 for o in old) and any(n["rect"][1] > rest[1] + 1 for n in new)
        check("animated-number.roll-up", bool(up), {"rest": rest, "old": [o["rect"] for o in old][:6], "new": [n["rect"] for n in new][:6]})
        # Clipped: what is drawn of each digit lies inside the row, in every frame.
        outside = []
        for f in frames:
            r = f.get("an", {}).get("rect")
            for k, v in digits(f, "an").items():
                vis = v.get("visible")
                if r and vis and vis[3] > 0 and (vis[1] < r[1] - 0.5 or vis[1] + vis[3] > r[1] + r[3] + 0.5):
                    outside.append([k, vis, r])
        check("animated-number.clipped.frames", bool(frames) and not outside, outside[:6])
        check("animated-number.label", label_of(a, "an") == "10" and not any(
            find(a.tree(), f"an-{p}-{d}") for p in (0, 1) for d in "01"), {"label": label_of(a, "an")})
        print("DEBUG after 9-to-10:", sorted((k, round(v["opacity"], 2), v["exiting"], round(v["rect"][1], 1)) for k, v in digits(frames[-1], "an").items()) if frames else None, flush=True)  # DEBUG T283
        settled_equals_fresh(a, "9-to-10")

        # 10 to 9: down; the tens leave.
        frames = record(a, lambda: press(a, "b-dec"))
        rest = next((f["an"]["rect"] for f in reversed(frames) if "an" in f), None)
        old = [f["an-0-0"] for f in frames if "an-0-0" in f and f["an-0-0"]["exiting"]]
        new = [f["an-0-9"] for f in frames if "an-0-9" in f and not f["an-0-9"]["exiting"]]
        down = rest and any(o["rect"][1] > rest[1] + 1 for o in old) and any(n["rect"][1] < rest[1] - 1 for n in new)
        print("DEBUG after 10-to-9:", sorted((k, round(v["opacity"], 2), v["exiting"], round(v["rect"][1], 1)) for k, v in digits(frames[-1], "an").items()) if frames else None, flush=True)  # DEBUG T283
        check("animated-number.roll-down", bool(down), {"rest": rest, "old": [o["rect"] for o in old][:6], "new": [n["rect"] for n in new][:6]})
        settled_equals_fresh(a, "10-to-9")

        # The leaving digit is seen to roll out, also when a change made it: 9 to 10 makes the
        # units' 0, and 10 to 11 takes it away. (The first-render digit above is not enough: a
        # digit that came in on a roll left at once, the fault the owner saw on 2026-12-21.)
        set_to(a, "b-inc")
        timed = record_timed(a, lambda: press(a, "b-inc"))
        leaving_seen(timed, "an", "an-0-0", "an-0-1", "made-by-a-change")
        blur_fades(timed, "an", "an-0-0", "an-0-1")

        # A picture mid-roll: no ink above or below the row.
        set_to(a, "b-thousand")
        r = find(a.tree(), "an")["bounds"]
        area = [r[0] - 4, r[1] - 12, r[2] + 8, r[3] + 24]
        still = os.path.join(OUT, "still.png")
        a.inspect.call("snapshot", path=still, rect=area)
        press(a, "b-inc")
        time.sleep(0.06)
        mid = os.path.join(OUT, "mid-roll.png")
        a.inspect.call("snapshot", path=mid, rect=area)
        a.inspect.idle(5)
        time.sleep(0.4)
        after = os.path.join(OUT, "after-roll.png")
        a.inspect.call("snapshot", path=after, rect=area)
        w, h, mpx = read_png(mid)
        _, _, spx = read_png(still)
        _, _, apx = read_png(after)
        scale = h / area[3]
        top, bottom = int(12 * scale), int((12 + r[3]) * scale)
        if mpx == spx or mpx == apx:
            unjudged("animated-number.clipped.picture", "the picture was not taken mid-roll (a loaded machine)")
        else:
            inked = [(x, y) for y in list(range(0, top)) + list(range(bottom, h)) for x in range(w) if mpx[y][x][:3] != (255, 255, 255)]
            check("animated-number.clipped.picture", not inked, {"inked": inked[:10], "line": [top, bottom], "size": [w, h]})

        # Steady width: the word after does not move; without it, a change of width slides it.
        set_to(a, "b-thousand")
        frames = record(a, lambda: press(a, "b-inc"))
        xs = sorted({round(f["as-after"]["rect"][0], 2) for f in frames if "as-after" in f})
        rest = next((f["as"]["rect"] for f in reversed(frames) if "as" in f), None)
        rolled = rest and any(abs(v["rect"][1] - rest[1]) > 1 for f in frames for v in digits(f, "as").values())
        check("animated-number.steady", len(xs) == 1 and bool(rolled), {"after": xs, "rolled": bool(rolled)})
        set_to(a, "b-nine")
        frames = record(a, lambda: press(a, "b-jump"))
        xs = [f["an-after"]["rect"][0] for f in frames if "an-after" in f]
        lo, hi = (xs[0], xs[-1]) if xs else (0, 0)
        between = [x for x in xs if min(lo, hi) + 0.5 < x < max(lo, hi) - 0.5]
        check("animated-number.slide", abs(hi - lo) > 4 and len(between) >= 2, {"from": lo, "to": hi, "between": len(between), "frames": len(xs)})
        settled_equals_fresh(a, "jump")

        # Two presses at a human pace: which of them roll (1234 -> 1235 -> 1236).
        pace = {}
        for gap in (0.2, 0.3, 0.45, 0.7):
            set_to(a, "b-thousand")
            frames = record(a, lambda: (press(a, "b-inc"), time.sleep(gap), press(a, "b-inc")), 1.0)
            # Each leaving digit: the most it travelled (share of the line) and its opacity then.
            rolled = {}
            for f in frames:
                r = f.get("an", {}).get("rect")
                for k, v in digits(f, "an").items():
                    if r and v["exiting"]:
                        share = round(abs(v["rect"][1] - r[1]) / r[3], 2)
                        if share >= rolled.get(k, [0])[0]:
                            rolled[k] = [share, round(v["opacity"], 2)]
            pace[f"{int(gap * 1000)} ms"] = rolled
        print("MEASURE animated-number.pace: two presses apart by each gap, each leaving digit's most travel (share of the line) and its opacity then: " + json.dumps(pace), flush=True)

        # Bursts: the latest value wins, nothing is left behind.
        for name, button in (("burst", "b-burst"), ("every-frame", "b-frames")):
            press(a, "b-thousand")
            a.inspect.idle(5)
            time.sleep(0.4)
            before = record(a, lambda: None, 0.1)
            frames = record(a, lambda: press(a, button), 1.8)
            ids_before = sorted(bare(k) for k in (before[-1] if before else {}) if not before[-1][k]["exiting"])
            last = frames[-1] if frames else {}
            ids_after = sorted(bare(k) for k in last)
            leaving = [k for k, v in last.items() if v["exiting"]]
            # The most glyphs with ink in one place in one frame, and the largest step of a digit.
            # And the frames in which a place shows no digit at more than half its ink: a place
            # whose digit changes again before its roll has shown it.
            # Counted from the first frame that shows the second value: the first change of a
            # stream is an ordinary roll, whose old and new digits are never both at full ink.
            second = SECOND[name]
            start = next((i for i, f in enumerate(frames) if any(bare(k) == second and not v["exiting"] and v["opacity"] > 0.5 for k, v in f.items())), len(frames))
            most, step, blank, seen = 0, 0.0, 0, []
            prev = {}
            for n, f in enumerate(frames[start:]):
                places, shown = {}, set()
                for k, v in digits(f, "an").items():
                    place = k.split("-")[1]
                    places.setdefault(place, 0)
                    if v["opacity"] > 0.05:
                        places[place] += 1
                    if v["opacity"] > 0.5:
                        shown.add(place)
                    if k in prev and not v["exiting"]:
                        step = max(step, abs(v["rect"][1] - prev[k]["rect"][1]))
                most = max([most] + list(places.values()))
                if any(p not in shown for p in places):
                    blank += 1
                    seen.append([start + n, {k: [round(v["opacity"], 2), v["exiting"], round(v["rect"][1], 1)] for k, v in digits(f, "an").items()}])
                prev = digits(f, "an")
            print(f"MEASURE animated-number.{name}: frames {len(frames)} ({len(frames) - start} from the second value on), most glyphs with ink in one place {most}, frames with a place at under half its ink {blank}, largest vertical step {step:.2f} pt", flush=True)
            check(f"animated-number.{name}", label_of(a, "an") == "1,234" and ids_after == ids_before and not leaving,
                  {"label": label_of(a, "an"), "before": ids_before, "after": ids_after, "leaving": leaving})
            # Every value readable in the frame it arrives: no place without a digit at full ink.
            check(f"animated-number.{name}.readable", start < len(frames) and blank == 0 and most <= 2, {"from": start, "frames": len(frames), "blank": blank, "most": most, "seen": seen[:4]})
            settled_equals_fresh(a, name)
            # Rolling resumes once changes slow down.
            time.sleep(0.5)
            frames = record(a, lambda: press(a, "b-inc"))
            rest = next((f["an"]["rect"] for f in reversed(frames) if "an" in f), None)
            new = [f["an-0-5"] for f in frames if "an-0-5" in f and not f["an-0-5"]["exiting"]]
            check(f"animated-number.{name}.resumes", bool(rest) and any(n["rect"][1] > rest[1] + 1 for n in new), [n["rect"] for n in new][:6])

        faders(a)

        # Reduced motion: no travel.
        a.inspect.call("reduced_motion", on=True)
        try:
            set_to(a, "b-thousand")
            frames = record(a, lambda: press(a, "b-inc"))
            rest = next((f["an"]["rect"] for f in reversed(frames) if "an" in f), None)
            travel = [[k, v["rect"][1]] for f in frames for k, v in digits(f, "an").items() if rest and abs(v["rect"][1] - rest[1]) > 0.5]
            fades = sorted({round(v["opacity"], 2) for f in frames for v in digits(f, "an").values() if v["opacity"] < 0.999})
            print(f"MEASURE animated-number.reduced-motion: frames {len(frames)}, opacities seen {fades[:12]}", flush=True)
            # What the product does: a short fade, and no travel.
            check("animated-number.reduced-motion", bool(frames) and not travel and any(0.05 < o < 0.95 for o in fades), {"travel": travel[:8], "fades": fades[:12]})
            blurred = sorted({round(v.get("blur", 0), 2) for f in frames for v in digits(f, "an").values() if v.get("blur", 0) > 0})
            check("animated-number.blur.reduced", bool(frames) and not blurred, blurred[:12])
            frames = record(a, lambda: press(a, "bf-toggle"))
            seen = [[k, round(v["opacity"], 2), v.get("blur", 0)] for f in frames for k, v in f.items() if k in FADERS and v["opacity"] < 0.999]
            check("blur-fade.reduced", any(0.05 < o < 0.95 for _, o, _ in seen) and not any(b > 0 for _, _, b in seen), [s for s in seen if s[2] > 0][:8] or seen[:4])
        finally:
            a.inspect.call("reduced_motion", on=None)
        press(a, "bf-toggle")
        cost(a)
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
