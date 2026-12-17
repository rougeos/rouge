"""The switch turned and turned back before its fade ends, with real pointer input: every frame the
window draws records the track's colour as painted and the thumb's place (the backend's frame
recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`). Used by behaviour.py.

What is checked, against the same switch turned once and left to rest (the calibration):
- the colour never steps further between two frames than the fade moves in that time, except
  at a press or a release, where it may step by the press's own rung (the pressed colour at rest
  against the rest colour, whichever end is larger): a press shows what is on screen one rung
  darker, never the pressed colour of the state the fade is heading to;
- unpressed, no colour lies beyond either end (farther from one end than the other end is);
- the thumb never moves further between two frames than its spring does;
- the press shows on the thumb only (owner, 2026-12-16): on every frame drawn while the pointer
  is down the thumb is knob-pressed, and knob otherwise, from the first frame of the press; the
  track shows its own fill (off, on, or the fade between) on every frame, never a pressed one.
Run for the switch without a label (pressed on its track) and with one (pressed on its label).
Colours are compared as drawn over the window's background, in levels of 255."""
import os, time

from kitapp import SESSION, centre, find, window_rect

KNOB = (255, 255, 255)
KNOB_PRESSED = (0xe6, 0xe6, 0xe6)  # --color-knob-pressed, light

BG = (255, 255, 255)  # surface-1, light
INTERVALS = (40, 80, 120, 200)
VARIANTS = (("click", 0.03), ("hold", 0.15))


def rgba(h):
    h = h.lstrip("#")
    return [int(h[i:i + 2], 16) for i in (0, 2, 4, 6)]


def drawn(h, bg=BG):
    """`#rrggbbaa` over the background, as drawn (sRGB-encoded blending)."""
    r, g, b, a = rgba(h)
    k = a / 255
    return tuple(c * k + o * (1 - k) for c, o in zip((r, g, b), bg))


def dist(a, b):
    return sum((x - y) ** 2 for x, y in zip(a, b)) ** 0.5


def send(cmd):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(cmd + "\n")


def record(a, hold, d):
    """Turn the switch and turn it back `d` ms after the first release, each press held `hold`
    seconds; the frames and the buttons as the window took them."""
    a.inspect.idle(5)
    time.sleep(0.6)
    a.inspect.call("lists", record=True)
    time.sleep(0.1)
    send("down"); time.sleep(hold); send("up")
    time.sleep(d / 1000)
    send("down"); time.sleep(hold); send("up")
    time.sleep(1.0)
    r = a.inspect.call("lists", record=False)
    return {"drawn": r.get("drawn") or [], "buttons": r.get("buttons") or []}


def frames(run, target="switch", thumb="switch-thumb"):
    """(time ms, colour shown, own fill, thumb x, pressed, thumb colour) per drawn frame, from the
    first press."""
    t0 = run["buttons"][0]["at"] if run["buttons"] else 0
    out = []
    for f in run["drawn"]:
        n = f["nodes"].get(target)
        if not n or not n.get("shown"):
            continue
        th = f["nodes"].get(thumb)
        downs = [b for b in run["buttons"] if b["at"] <= f["at"]]
        pressed = bool(downs) and downs[-1]["down"]
        tc = drawn(th.get("shown") or th["fill"]) if th and (th.get("shown") or th.get("fill")) else None
        out.append((f["at"] - t0, drawn(n["shown"]), drawn(n["fill"]), th["rect"][0] if th else None, pressed, tc))
    return out


def calibrate(run, target="switch", thumb="switch-thumb"):
    """From the switch turned once and back a second later: the off, on and pressed colours, and
    how fast the fade and the thumb move at most (per ms)."""
    fr = frames(run, target, thumb)
    ups = [b["at"] - run["buttons"][0]["at"] for b in run["buttons"] if not b["down"]]
    downs = [b["at"] - run["buttons"][0]["at"] for b in run["buttons"] if b["down"]]
    first = [f for f in fr if f[0] < ups[0]]
    turning = [f for f in fr if ups[0] <= f[0] < downs[1]]
    second = [f for f in fr if downs[1] <= f[0] < ups[1]]
    off, on = fr[0][2], turning[-1][2]
    off_p = first[-1][1] if first else off
    on_p = second[-1][1] if second else on
    rate = lambda xs: max((abs(b - a) / max(tb - ta, 1) for (ta, a), (tb, b) in zip(xs, xs[1:])), default=0)
    fade = max((dist(b[2], a[2]) / max(b[0] - a[0], 1) for a, b in zip(turning, turning[1:])), default=0)
    thumb = rate([(f[0], f[3]) for f in turning if f[3] is not None])
    return {"off": off, "on": on, "off_pressed": off_p, "on_pressed": on_p, "fade_per_ms": fade, "thumb_per_ms": thumb,
            "rung": max(dist(off, off_p), dist(on, on_p))}


def judge(run, cal, target="switch", thumb="switch-thumb"):
    """The faults of one run: steps, colours past an end, thumb jumps, a press shown on the track
    or not on the thumb."""
    fr = frames(run, target, thumb)
    span = dist(cal["off"], cal["on"])
    steps, past, jumps = [], [], []
    # Two frames drawn are at least a frame period apart in the motion they show, even when the
    # first was recorded late and the next promptly (their records then sit closer than that):
    # the gap a step is allowed for is at least the run's usual one.
    gaps = sorted(b[0] - a[0] for a, b in zip(fr, fr[1:]))
    period = gaps[len(gaps) // 2] if gaps else 0
    for a, b in zip(fr, fr[1:]):
        gap = max(b[0] - a[0], period)
        fade = 1.5 * cal["fade_per_ms"] * gap + 4
        allowed = fade + (cal["rung"] if a[4] != b[4] else 0)
        step = dist(a[1], b[1])
        if step > allowed:
            steps.append({"at": round(b[0]), "step": round(step), "allowed": round(allowed), "from": [round(x) for x in a[1]], "to": [round(x) for x in b[1]]})
        if a[3] is not None and b[3] is not None and abs(b[3] - a[3]) > 1.5 * cal["thumb_per_ms"] * gap + 0.5:
            jumps.append({"at": round(b[0]), "from": a[3], "to": b[3]})
    lag, track_pressed, thumb_wrong = [], [], []
    for t, shown, own, x, pressed, tc in fr:
        if dist(shown, own) > 3:
            track_pressed.append({"at": round(t), "shown": [round(v) for v in shown], "fill": [round(v) for v in own]})
        if tc is None or dist(tc, KNOB_PRESSED if pressed else KNOB) > 3:
            thumb_wrong.append({"at": round(t), "pressed": pressed, "thumb": tc and [round(v) for v in tc]})
        if not pressed and (dist(shown, cal["off"]) > span + 6 or dist(shown, cal["on"]) > span + 6):
            past.append({"at": round(t), "colour": [round(v) for v in shown]})
        # Pressed, the colour is the fade's of this frame one rung darker: as far between the two
        # pressed colours as the fade is between the two ends.
        if pressed:
            want, got = along(own, cal["off"], cal["on"]), along(shown, cal["off_pressed"], cal["on_pressed"])
            if abs(got - want) > 0.2:
                lag.append({"at": round(t), "fade_at": round(want, 2), "pressed_at": round(got, 2)})
    return {"frames": len(fr), "steps": steps[:3], "past_an_end": past[:3], "thumb_jumps": jumps[:3], "press_off_the_fade": lag[:3],
            "track_pressed": track_pressed[:3], "thumb_not_following_press": thumb_wrong[:3]}


def along(c, a, b):
    """How far `c` is from `a` towards `b` (0 at a, 1 at b), by distance to each: the fade between
    them is not a straight line in sRGB (the renderer mixes in a perceptual space)."""
    da, db = dist(c, a), dist(c, b)
    return da / (da + db) if da + db else 0.0


def switch_checks(a, check, labelled=False):
    """`labelled`: the switch with a label (`switch-l`), pressed on its label; else the one
    without (`switch`), pressed on its track."""
    if labelled:
        target, thumb, name0 = "switch-l-track", "switch-l-thumb", "switch-labelled"
        b, o = find(a.tree(), "switch-l")["bounds"], window_rect(a.p.pid)
        x, y = o["x"] + b[0] + 12, o["y"] + b[1] + b[3] / 2  # on the label's text
    else:
        target, thumb, name0 = "switch", "switch-thumb", "switch"
        x, y = centre(a, "switch")
    send(f"move {int(x)} {int(y)}")
    time.sleep(0.3)
    cal = calibrate(record(a, 0.03, 1000), target, thumb)
    for name, hold in VARIANTS:
        for d in INTERVALS:
            r = judge(record(a, hold, d), cal, target, thumb)
            check(f"{name0}.interrupted.{name}-{d}", r["frames"] >= 8 and not (r["steps"] or r["past_an_end"] or r["thumb_jumps"] or r["press_off_the_fade"]
                                                                         or r["track_pressed"] or r["thumb_not_following_press"]),
                  {**r, "rung": round(cal["rung"]), "fade_per_ms": round(cal["fade_per_ms"], 2)})
