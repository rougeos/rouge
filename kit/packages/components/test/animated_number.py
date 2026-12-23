#!/usr/bin/env python3
"""The animated number (src/animatedNumber.tsx; T283), read from drawn frames of
test/app/animatedNumber.tsx: three numbers on one value, between two words each.

Every frame the window draws records the digits, the number's row and its neighbors (the
backend's frame recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`). A digit's
element is `<number>-<place>-r<n>`, a new one for each roll; the recorder names it by its text.
The checks:

- `animated-number.first-render`: a number mounted after the app's first frame, in an animated
  batch, is drawn at rest from its first frame: no digit moves, fades or leaves.
- `animated-number.roll-up`, `.roll-down`: a change rolls the changed digits (up as the value
  grows: the old digit leaves upward while the new one comes from below; down the other way), and
  a digit that did not change does not move.
- `animated-number.unclipped`: by default the roll is not clipped: in some frame a rolling digit
  is drawn beyond the number's line. `animated-number.clipped.frames`: with `isClipped`, in every
  frame of a roll, what is drawn of each digit lies inside the number's row (its line box); and
  `.picture`: a picture taken mid-roll has no ink above or below it.
- `animated-number.exit-window`, `.enter-window`: the leaving digit fades from the start of its
  way and is gone (opacity 0.02 or less) once it has travelled three quarters of a line; the
  entering one shows nothing until it is less than 70% of a line from its place.
- `animated-number.settled`: after a change has settled, the number's picture is byte for byte the
  picture of the same value drawn from nothing (9 to 10, 10 to 9, a jump of 1000, after the
  streams).
- `animated-number.steady`: with steady width, the word after the number does not move while
  digits roll (and they did roll); `animated-number.slide`: without it, a change of width moves
  the word after it through frames between its two places (it slides, it does not jump).
- `animated-number.per-place`: +1, then +10 as soon as the units are seen to roll (1234, 1235,
  1245): each place rolls once, on its own, and the two rolls are drawn together (a frame where
  both places have a digit leaving): the second change does not restart the first place's roll.
- `animated-number.queue`: +1 twice 50 ms apart (1234 to 1236), the default: the units roll to 5,
  which is seen (drawn at more than 0.3 opacity), then on to 6 in a roll of its own that starts
  100 ms or more after 5's. `animated-number.retarget`: the same with `whileRolling="retarget"`:
  one element rolls in and shows 6 (no second roll). A timing check: when the two changes reach
  the window more than 300 ms apart (a loaded machine), it prints UNJUDGED.
- `animated-number.burst`, `.every-frame`: 200 changes in a second (one every 5 ms), and a count
  by one every 16 ms for a second: the last value is the one shown, the label says it, and once
  settled the same digits are drawn as before the stream, none of them leaving (nothing left
  behind). `.rolls`: every digit drawn during the stream came in on a roll (never swapped in
  place at full ink: the owner, 2026-12-21, "I can still see non animated numbers when going
  fast."). `.never-blank`: from the stream's first frame to its end, each place has ink (its
  glyphs' opacities sum to 0.2 or more) in every frame, and no place has more than three glyphs
  with ink. (It found a fault on 2026-12-21: a queued roll timed from its render, which a busy
  machine commits late, cut the roll before it, and a place had no ink for 10 frames. Then, on
  2026-12-22, T433: the queue's 120 ms were counted from the commit, and a machine slow to bring
  a commit to the screen drew a place's rolls about 100 ms apart, the incoming digit replaced at
  a fifth of its ink, and a place under 0.2 ink for three frames; under a full load, at no ink for
  up to 12. The wait is now counted from when the roll before is on screen, T349.) Each stream
  is played three times. A repetition where the screen stood still over 100 ms inside the stream
  is told apart: a blank there is the motion clock across a stalled frame, T442, and prints
  KNOWN with the stall and the elements at the blank; a blank in any other repetition is a FAIL;
  with fewer than half the repetitions free of a stall it prints UNJUDGED. The pace, how far
  apart a place's rolls were drawn and the longest stall are printed.
  Printed: the frames where a place has under 0.3 ink, and the longest run under 0.2. `.resumes`: a change half a second after the stream rolls again. Also printed: the
  least ink a place had, and the largest step a digit takes between two frames.
- `animated-number.reduced-motion`: with reduced motion asked for (the inspect request
  `reduced_motion`), a change moves no digit: no frame draws one anywhere but at its place, and the
  digits fade (what the product does: a short fade, no travel).
- `animated-number.exit-visible.first-render`, `.made-by-a-change`: the leaving digit is seen to
  roll out: it keeps at least half its ink until it has travelled a quarter of the line, and it is
  drawn for at least 45% of the roll (from the change until the entering digit is at its place),
  where it crosses half its ink and where it goes each read between the two frames on either side;
  once for a digit of the first render, once for a digit a change made. A timing check: when the
  two frames it goes between are more than 10% of the roll apart, it prints UNJUDGED.
- `animated-number.width.plain`, `.prefix`, `.steady`: a number at rest is as wide as the same text
  drawn as plain text beside it, within half a point (its bounds in the tree): 1,204; $1,204 (a
  prefix); 1,204 with steady width against the text in tabular figures. No blank is added before
  its first character or after its last (T360: an empty prefix or suffix was drawn a space wide).
- `animated-number.label`: assistive technology sees the number as one element named by its
  text, and no digit of it.
- `animated-number.blur.leaving`, `.entering`: the blur fade (the default, by the text's size: two
  thirds of 20 points, at most 12). The leaving digit is drawn blurred in some frame, never by more
  than the radius, and not while it is still whole; the entering one is drawn blurred while it
  fades in, and sharp once at its place. `.rest`: once settled, nothing is drawn blurred.
  `.reduced`: with reduced motion no frame is drawn blurred.
- `animated-number.trail`: the blur trails the fade (`blur-trail-3`): in every frame of a roll,
  each digit is drawn with the radius times (1 - opacity) cubed, within a quarter of a point.
  Printed: the blur at opacity 0.25, 0.5 and 0.75.
- `blur-fade.in`, `.out`: the blur fade on things that are not digits (test/app/animatedNumber.tsx,
  "Faders"): a 300 by 200 point panel by size, a square at 4 points, a square with enter-blur
  (by size, 5 points) and a square with a plain fade. In every frame of the entrance and of the
  exit, each is drawn with the blur its radius gives at its opacity, R times (1 - opacity),
  within a quarter of a point (in step with the fade: no trail, the framework's default); each
  blurs by at least a third of its radius in some frame and never by more than it; the plain one
  never blurs. Printed: the blur at fixed moments (opacity 0.25, 0.5, 0.75) for each. `.rest`:
  once settled, nothing is drawn blurred, and the faders' picture is byte for byte the picture of
  the same faders shown at once from nothing. `.reduced`: with reduced motion, they fade and no
  frame is drawn blurred.

Timing: the mid-roll picture is taken about 60 ms after the change; on a loaded machine it may
come after the roll has settled, and then that part prints UNJUDGED (not a pass). The queue and
the retarget depend on two changes 50 ms apart (see above); `.resumes` and `slide` on waits of
half a second.

    python3 animated_number.py   # in the headless session (tests/lib/session.sh). Linux only."""
import json, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, ids  # noqa: E402
from caret import read_png  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "animated-number")
DIGIT = re.compile(r"^([a-z]+)-(\d+)-r(\d+)$")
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
    return [named(f["nodes"]) for f in run.get("drawn") or []]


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
    return [(f["at"], named(f["nodes"])) for f in run.get("drawn") or []]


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
    """The digit elements of number `prefix` in a frame: {id: node}."""
    return {k: v for k, v in frame.items() if (m := DIGIT.match(k)) and m.group(1) == prefix}


def elements(frame, prefix):
    """The digit elements of number `prefix` in a frame: [(place, element, node)]."""
    out = []
    for k, v in frame.items():
        m = DIGIT.match(k)
        if m and m.group(1) == prefix:
            out.append((int(m.group(2)), int(m.group(3)), v))
    return out


def named(frame):
    """The frame with each digit also under `<number>-<place>-<its text>`, the leaving one where a
    digit at rest has the same name: so `an-0-9` is the units' 9, whichever element draws it."""
    out = dict(frame)
    for k, v in sorted(frame.items(), key=lambda kv: bool(kv[1].get("exiting"))):
        m = DIGIT.match(k)
        if m:
            out.setdefault(f"{m.group(1)}-{m.group(2)}-{v.get('label')}", v)
    return out


def set_to(a, button):
    """Sets the value and waits until its roll has settled."""
    press(a, button)
    a.inspect.idle(5)
    time.sleep(0.45)


def wait_roll(a, number, place, timeout=2.0):
    """Waits until a digit of `place` is drawn on its way, in or out: its roll is on screen."""
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        moving = (DIGIT.match(e["id"]) for e in a.inspect.call("unsettled"))
        if any(m and m.group(1) == number and int(m.group(2)) == place for m in moving):
            return


# What the leaving digit must show (animated-number.exit-visible): it keeps at least half its ink
# until it has travelled LEAVE_TRAVEL of the line, and it is drawn (more ink than LEAVE_INK, some of
# it inside the line) for at least LEAVE_SHARE of the roll, the roll being the time from the change
# until the entering digit reaches its place. When it goes is read between the last frame that shows
# it and the next: one frame at 60 Hz is 7% of the roll, so the last frame alone moved the share by
# that much with where the frames fell. No verdict when those two frames are further apart than
# LEAVE_FRAME of the roll. Measured, 2026-12-23 (T291), 44 readings: on the number's own spring 48.5
# to 49.1% on the workflow's machine and 46.0 to 50.9% on the remote one, whose frames are 8 to 9.7%
# of the roll; on motion-resize, which cuts the digit short, 39.6 and 40.9%.
LEAVE_FLOOR = 0.5
LEAVE_TRAVEL = 0.25
LEAVE_INK = 0.05
LEAVE_SHARE = 0.45
LEAVE_FRAME = 0.1

# The stream checks (animated-number.burst, .every-frame): how many times each stream is played,
# and the longest the screen may stand still inside a stream for never-blank to be judged on it.
# Measured on the remote machine, 2026-12-22 (T433): a repetition that passed with a place's ink
# whole had the screen still at most 95 ms; the blanks the queue does not explain came after
# stalls of 105, 112 and 170 ms. Above this the motion clock does not follow the wall clock (T442).
STREAM_REPEATS = 3
STALL_MS = 100


def leaving_seen(timed, row, old, new, name):
    """Checks that `old` rolls out visibly while `new` rolls in (timed: record_timed's frames)."""
    t0 = t_rest = None
    travel_whole, above, shown, gone = 0.0, None, None, None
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
        ink = 0.0
        if o is not None and o.get("exiting"):
            share = abs(o["rect"][1] - r[1]) / r[3]
            vis = o.get("visible")
            ink = o["opacity"] if vis and vis[3] > 0 else 0.0
            if o["opacity"] >= LEAVE_FLOOR:
                travel_whole = max(travel_whole, share)
                above = (share, o["opacity"])
            elif above is not None:
                # Where it crossed the floor, between the frame above it and this one: a loaded
                # machine draws fewer frames, and the crossing falls between two of them.
                (s0, o0), (s1, o1) = above, (share, o["opacity"])
                travel_whole = max(travel_whole, s0 + (s1 - s0) * (o0 - LEAVE_FLOOR) / max(o0 - o1, 1e-6))
                above = None
        if ink > LEAVE_INK:
            shown, gone = (at, ink), None
        elif shown and gone is None:
            gone = (at, ink)
    roll_ms = (t_rest - t0) if t0 is not None and t_rest is not None else None
    drawn_ms = frame_ms = 0.0
    if shown and gone:
        # Where its ink crossed LEAVE_INK, between the two frames (a digit no longer drawn has none).
        frame_ms = gone[0] - shown[0]
        drawn_ms = shown[0] - t0 + frame_ms * (shown[1] - LEAVE_INK) / (shown[1] - gone[1])
    share = drawn_ms / roll_ms if roll_ms else 0.0
    print(f"MEASURE animated-number.exit-visible.{name}: roll {roll_ms} ms, drawn for {round(drawn_ms, 1)} ms ({round(share * 100, 1)}%, between frames {round(frame_ms, 1)} ms apart), travelled {round(travel_whole, 2)} of the line at opacity {LEAVE_FLOOR} or more; [ms, old opacity, old travel, old visible, new opacity, new travel] {json.dumps(series)}", flush=True)
    if roll_ms and frame_ms > LEAVE_FRAME * roll_ms:
        unjudged(f"animated-number.exit-visible.{name}", f"the digit went between two frames {round(frame_ms, 1)} ms apart, over {round(LEAVE_FRAME * 100)}% of a roll of {round(roll_ms, 1)} ms (a loaded machine)")
        return
    ok = bool(roll_ms) and travel_whole >= LEAVE_TRAVEL and share >= LEAVE_SHARE
    check(f"animated-number.exit-visible.{name}", ok, {"roll_ms": roll_ms, "drawn_ms": round(drawn_ms, 1), "share": round(share, 3), "travel_whole": round(travel_whole, 2), "frames": len(series)})


# The blur fade's radius by the text's size for the test app's digits: two thirds of 20 points
# (text-xl) is 13.3, over the ceiling of 12.
BLUR_RADIUS = 12.0
# How the digits' blur trails their fade (blur-trail-3): the radius times (1 - opacity) ** 3.
TRAIL = 3
# Where the roll's fades lie (crates/backend-rune/src/paint.rs): the leaving digit is gone once it
# has travelled this share of a line, the entering one shows nothing while it is farther than
# this from its place.
EXIT_GONE = 0.75
ENTER_HIDDEN = 0.7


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
    # The trail: the blur at each opacity is the radius times (1 - opacity) ** 3.
    fading = [n for n in gone + come if 0.001 < n["opacity"] < 0.999]
    off = [[round(n["opacity"], 3), round(n.get("blur", 0), 3)] for n in fading
           if abs(n.get("blur", 0) - BLUR_RADIUS * (1 - n["opacity"]) ** TRAIL) > 0.25]
    at = lambda o: min(fading, key=lambda n: abs(n["opacity"] - o), default=None)
    seen = {str(o): (lambda n: n and [round(n["opacity"], 2), round(n.get("blur", 0), 2), round(BLUR_RADIUS * (1 - n["opacity"]) ** TRAIL, 2)])(at(o)) for o in (0.25, 0.5, 0.75)}
    print(f"MEASURE animated-number.trail: [opacity, blur, radius x (1 - opacity)^3] at fixed moments {json.dumps(seen)}", flush=True)
    check("animated-number.trail", len(fading) >= 3 and not off, {"off": off[:8], "frames": len(fading)})


def windows(timed, row, old, new):
    """The roll's fades against its travel (a share of the digit's own height)."""
    late, early, shown = [], [], 0.0
    for _, f in timed:
        r = f.get(row, {}).get("rect")
        o, n = f.get(old), f.get(new)
        if not r:
            continue
        if o and o.get("exiting"):
            t = abs(o["rect"][1] - r[1]) / max(o["rect"][3], 1)
            if t >= EXIT_GONE + 0.02 and o["opacity"] > 0.02:
                late.append([round(t, 2), round(o["opacity"], 3)])
            if t >= 0.2 and o["opacity"] >= 0.5:
                shown = max(shown, t)
        if n and not n.get("exiting"):
            t = abs(n["rect"][1] - r[1]) / max(n["rect"][3], 1)
            if t >= ENTER_HIDDEN + 0.02 and n["opacity"] > 0.02:
                early.append([round(t, 2), round(n["opacity"], 3)])
    check("animated-number.exit-window", shown > 0 and not late, {"travelled at half ink or more": round(shown, 2), "ink after three quarters": late[:6]})
    check("animated-number.enter-window", not early, {"ink farther than 70%": early[:6]})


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
    a = App(bundle=bundle, size="720x800", env={"KIT_WATCH_DRAWN": "an,as,ar,am,an-*,as-*,ar-*,am-*,bf-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.4)

        # The number is as wide as its text (T360).
        tree = a.tree()
        for name in ("plain", "prefix", "steady"):
            number, text = find(tree, f"aw-{name}"), find(tree, f"aw-{name}-text")
            widths = [round(n["bounds"][2], 2) if n else None for n in (number, text)]
            check(f"animated-number.width.{name}", None not in widths and abs(widths[0] - widths[1]) <= 0.5,
                  {"number": widths[0], "text": widths[1]})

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
        # Unclipped by default: some rolling digit is drawn beyond the line.
        beyond = []
        for f in frames:
            r = f.get("an", {}).get("rect")
            for k, v in digits(f, "an").items():
                vis = v.get("visible")
                if r and vis and vis[3] > 0 and (vis[1] < r[1] - 1 or vis[1] + vis[3] > r[1] + r[3] + 1):
                    beyond.append(k)
        check("animated-number.unclipped", bool(beyond), {"frames": len(frames)})
        # Clipped (isClipped): what is drawn of each digit lies inside the row, in every frame.
        outside, rolled = [], False
        for f in frames:
            r = f.get("as", {}).get("rect")
            for k, v in digits(f, "as").items():
                vis = v.get("visible")
                rolled = rolled or bool(v.get("exiting"))
                if r and vis and vis[3] > 0 and (vis[1] < r[1] - 0.5 or vis[1] + vis[3] > r[1] + r[3] + 0.5):
                    outside.append([k, vis, r])
        check("animated-number.clipped.frames", bool(frames) and rolled and not outside, outside[:6])
        in_tree = [k for k in ids(a.tree(), "an-") if DIGIT.match(k)]
        check("animated-number.label", label_of(a, "an") == "10" and not in_tree, {"label": label_of(a, "an"), "digits in the tree": in_tree[:6]})
        settled_equals_fresh(a, "9-to-10")

        # 10 to 9: down; the tens leave.
        frames = record(a, lambda: press(a, "b-dec"))
        rest = next((f["an"]["rect"] for f in reversed(frames) if "an" in f), None)
        old = [f["an-0-0"] for f in frames if "an-0-0" in f and f["an-0-0"]["exiting"]]
        new = [f["an-0-9"] for f in frames if "an-0-9" in f and not f["an-0-9"]["exiting"]]
        down = rest and any(o["rect"][1] > rest[1] + 1 for o in old) and any(n["rect"][1] < rest[1] - 1 for n in new)
        check("animated-number.roll-down", bool(down), {"rest": rest, "old": [o["rect"] for o in old][:6], "new": [n["rect"] for n in new][:6]})
        settled_equals_fresh(a, "10-to-9")

        # The leaving digit is seen to roll out, also when a change made it: 9 to 10 makes the
        # units' 0, and 10 to 11 takes it away. Its fades, its blur and the blur's trail.
        set_to(a, "b-inc")
        timed = record_timed(a, lambda: press(a, "b-inc"))
        leaving_seen(timed, "an", "an-0-0", "an-0-1", "made-by-a-change")
        windows(timed, "an", "an-0-0", "an-0-1")
        blur_fades(timed, "an", "an-0-0", "an-0-1")

        # A picture mid-roll of the clipped number: no ink above or below its row.
        set_to(a, "b-thousand")
        r = find(a.tree(), "as")["bounds"]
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

        # Each place rolls on its own: 1234, 1235, then 1245 while the units roll. The second press
        # waits for the roll it sees, not for a time: the leaving digit is drawn for about 105 ms,
        # and a fixed 80 ms put the second roll after it on a busy machine (T291).
        set_to(a, "b-thousand")
        timed = record_timed(a, lambda: (press(a, "b-inc"), wait_roll(a, "an", 0), press(a, "b-ten")), 1.0)
        before = {(p, e) for p, e, v in elements(timed[0][1], "an")} if timed else set()
        came = {}
        together = False
        for _, f in timed:
            leaving = {p for p, e, v in elements(f, "an") if v["exiting"]}
            together = together or {0, 1} <= leaving
            for p, e, v in elements(f, "an"):
                if (p, e) not in before and not v["exiting"]:
                    came.setdefault(p, set()).add(e)
        rolls = {p: len(e) for p, e in came.items()}
        check("animated-number.per-place", rolls == {0: 1, 1: 1} and together, {"new elements by place": rolls, "drawn together": together})
        settled_equals_fresh(a, "per-place")

        # A place that changes while it rolls: the queue (an, the default) and the retarget (ar).
        set_to(a, "b-thousand")
        timed = record_timed(a, lambda: (press(a, "b-inc"), time.sleep(0.05), press(a, "b-inc")), 1.0)
        for number in ("an", "ar"):
            before = {e for p, e, v in elements(timed[0][1], number) if p == 0} if timed else set()
            first, inked, texts = {}, {}, {}
            for at, f in timed:
                for p, e, v in elements(f, number):
                    if p != 0 or e in before:
                        continue
                    first.setdefault(e, at)
                    inked[e] = max(inked.get(e, 0), v["opacity"])
                    texts.setdefault(e, [])
                    if v.get("label") not in texts[e]:
                        texts[e].append(v.get("label"))
            order = sorted(first, key=first.get)
            shown = [t for e in order for t in texts[e]]
            # When each value first reached the window, for the timing's judgement.
            reach = {t: next((at for at, f in timed if any(p == 0 and v.get("label") == t and not v["exiting"] for p, e, v in elements(f, number))), None) for t in ("5", "6")}
            apart = reach["5"] is not None and reach["6"] is not None and reach["6"] - reach["5"]
            seen = {"elements": [[texts[e], round(inked[e], 2), round(first[e] - first[order[0]], 1)] for e in order] if order else [], "5 to 6 ms": apart}
            if number == "an":
                ok = [texts[e] for e in order] == [["5"], ["6"]] and inked[order[0]] > 0.3 and first[order[1]] - first[order[0]] >= 100
                check("animated-number.queue", ok, seen)
            elif apart is not None and apart is not False and apart > 300:
                unjudged("animated-number.retarget", f"the two changes reached the window {apart} ms apart (a loaded machine)")
            else:
                check("animated-number.retarget", len(order) == 1 and shown[-1:] == ["6"], seen)
        settled_equals_fresh(a, "queue")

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

        # Streams: every change shown rolls, the latest value wins, nothing is left behind. Each is
        # played STREAM_REPEATS times; never-blank is judged on the repetitions without a stalled
        # frame (STALL_MS), and a blank in a stalled one is the renderer's motion clock across the
        # stall, T442 (KNOWN, never a pass).
        for name, button in (("burst", "b-burst"), ("every-frame", "b-frames")):
            ends, rolled_in, judged, stalled = [], [], [], []
            for rep in range(STREAM_REPEATS):
                set_to(a, "b-thousand")
                before = record(a, lambda: None, 0.1)
                timed = record_timed(a, lambda: press(a, button), 1.8)
                frames, times = [f for _, f in timed], [t for t, _ in timed]
                at_rest = before[-1] if before else {}
                ids_before = {(p, e) for p, e, v in elements(at_rest, "an")}
                shown_before = sorted((p, v.get("label")) for p, e, v in elements(at_rest, "an") if not v["exiting"])
                last = frames[-1] if frames else {}
                shown_after = sorted((p, v.get("label")) for p, e, v in elements(last, "an") if not v["exiting"])
                leaving = [[p, v.get("label")] for p, e, v in elements(last, "an") if v["exiting"]]
                ends.append({"label": label_of(a, "an"), "before": shown_before, "after": shown_after, "leaving": leaving})
                # Each element's first frame, the place's ink in every frame, the glyphs with ink.
                firsts, least, most, step, prev, rows, dips = {}, 1.0, 0, 0.0, {}, [], []
                for at, f in enumerate(frames):
                    r = f.get("an", {}).get("rect")
                    ink, glyphs = {}, {}
                    for p, e, v in elements(f, "an"):
                        if (p, e) not in ids_before and (p, e) not in firsts:
                            firsts[(p, e)] = [v.get("label"), round(v["opacity"], 2), round(abs(v["rect"][1] - r[1]), 1) if r else None, times[at]]
                        ink[p] = ink.get(p, 0) + v["opacity"]
                        glyphs[p] = glyphs.get(p, 0) + (v["opacity"] > 0.05)
                        if (p, e) in prev and not v["exiting"]:
                            step = max(step, abs(v["rect"][1] - prev[(p, e)]["rect"][1]))
                    if ink:
                        rows.append(min(ink.values()))
                        if min(ink.values()) < 0.3:
                            dips.append([at, round(times[at] - times[0], 1) if times else None, {p: [[e, round(v["opacity"], 2), bool(v["exiting"]), round(v["rect"][1] - r[1], 1) if r else None] for pp, e, v in elements(f, "an") if pp == p] for p, i in ink.items() if i < 0.3}])
                    most = max([most] + list(glyphs.values()))
                    prev = {(p, e): v for p, e, v in elements(f, "an")}
                least = min(rows, default=0)
                # The longest run of frames in which some place has under 0.2 ink.
                run, longest = 0, 0
                for x in rows:
                    run = run + 1 if x < 0.2 else 0
                    longest = max(longest, run)
                rolled_in.append(([v for v in firsts.values() if v[1] >= 0.5 and v[2] is not None and v[2] < 1], len(firsts)))
                print(f"MEASURE animated-number.{name}: repetition {rep + 1}, frames {len(frames)}, digits that came in {len(firsts)}, least ink a place had {least:.2f}, frames in a row with a place under 0.2 ink {longest}, most glyphs with ink in one place {most}, largest vertical step {step:.2f} pt", flush=True)
                print(f"MEASURE animated-number.{name}.dips: repetition {rep + 1}, frames where a place has under 0.3 ink, [frame, ms, {{place: [[element, opacity, leaving, offset from the row]]}}] {json.dumps(dips[:40])}", flush=True)
                # How fast the stream was drawn, and how far apart a place's rolls were drawn (the
                # time between the first frames of two digits rolling in at the same place). The
                # queue counts its wait from when the roll before is on screen (T349), so a machine
                # slow to bring a commit to the screen draws them at least the wait apart.
                gaps = sorted(b - c for c, b in zip(times, times[1:]) if b <= times[0] + 1000)
                pace = gaps[len(gaps) // 2] if gaps else None
                starts = {}
                for (p, e), v in firsts.items():
                    starts.setdefault(p, []).append(v[3])
                apart = [b - c for ts in starts.values() for c, b in zip(sorted(ts), sorted(ts)[1:])]
                closest = min(apart, default=None)
                # The longest time the screen stood still inside the stream: from its first frame to
                # the first frame of the last digit that came in.
                stream_end = max((v[3] for v in firsts.values()), default=times[-1] if times else 0)
                inside = [(b - c, round(c - times[0], 1)) for c, b in zip(times, times[1:]) if b <= stream_end]
                stall, stall_at = max(inside, default=(0.0, None))
                print(f"MEASURE animated-number.{name}.pace: repetition {rep + 1}, the stream drawn every {pace} ms (median); a place's rolls drawn {closest} ms apart at the closest; the screen stood still {round(stall, 1)} ms at the longest", flush=True)
                seen = {"repetition": rep + 1, "least ink": round(least, 3), "frames in a row under 0.2": longest, "most glyphs": most, "drawn every ms": pace, "rolls apart ms": closest, "longest stall ms": round(stall, 1)}
                blank = not rows or least < 0.2 or most > 3
                if stall > STALL_MS:
                    # The first frame with a place under 0.2 ink, and its elements there.
                    first_blank = next(([at, ms, {p: els for p, els in places.items() if sum(x[1] for x in els) < 0.2}] for at, ms, places in dips if any(sum(x[1] for x in els) < 0.2 for els in places.values())), None)
                    stalled.append((blank, {**seen, "stall at ms": stall_at, "first blank frame [frame, ms, {place: [[element, opacity, leaving, offset from the row]]}]": first_blank}))
                else:
                    judged.append((blank, seen))
            check(f"animated-number.{name}", all(e["label"] == "1,234" and e["after"] == e["before"] and not e["leaving"] for e in ends), ends)
            check(f"animated-number.{name}.rolls", all(n and not sw for sw, n in rolled_in), [{"came in at rest": sw[:6], "came in": n} for sw, n in rolled_in])
            if any(b for b, _ in judged):
                check(f"animated-number.{name}.never-blank", False, [x for b, x in judged if b])
            elif len(judged) * 2 < STREAM_REPEATS:
                unjudged(f"animated-number.{name}.never-blank", f"{len(stalled)} of {STREAM_REPEATS} repetitions had the screen stand still over {STALL_MS} ms (a loaded machine): {json.dumps([x for _, x in stalled])[:1500]}")
            elif not any(b for b, _ in stalled):
                check(f"animated-number.{name}.never-blank", True, None)
            else:
                print(f"KNOWN animated-number.{name}.never-blank: T442, a place blank in a repetition where the screen stood still over {STALL_MS} ms (the motion clock across a stalled frame); the others passed: {json.dumps([x for b, x in stalled if b])[:1500]}", flush=True)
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
