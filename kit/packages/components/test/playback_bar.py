#!/usr/bin/env python3
"""The playback bar (src/playbackBar.tsx; T2902) with a real pointer and keyboard, over test/app/
playbackBar.tsx: a video of 96 s paused at 0:34, on a bar with times, and a second bar on a dark
ground as the menu bar's.

The pointer: a press three quarters of the way asks for 72 and leaves it paused, and playing where
it plays; both ends ask exactly 0 and the length, at the end of the line and past it, and the place
that takes a press is taller than the line; a drag asks once, on release, and the times follow it;
Escape asks nothing and gives the line back; a release outside asks for the place under the
pointer; a player that never answers is believed again after a second; another item, or a seek
taken away, ends a hold; a length not known leaves the line empty and takes no press.

The keyboard: Tab reaches the bar, with a ring, and never the menu's; arrows go 5 s, Page keys 50,
Home and End to the ends.

Assistive technology: a slider with its name, its value and bounds and the time in words, a set
value asks for the place; where it takes no press there is no slider and the group still says the
time.

    python3 playback_bar.py   # in the headless session (tests/lib/session.sh). Linux only."""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from caret import read_png  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key  # noqa: E402
from kitapp import App, find, pointer, window_rect  # noqa: E402
from reading import focused, node, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "playbackBar.mjs")
OUT = os.path.join(KIT, "tests", "results", "playback-bar")


def start():
    a = App(bundle=BUNDLE, size="480x400", n=0)
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    return a


class Bar:
    def __init__(self, a, id="bar"):
        self.a, self.id = a, id

    def point(self, share, dy=0):
        """The point at `share` of the line, from its left: the place that takes a press reaches 4
        past each end. Past 0 and 1 is past the ends."""
        x, y, w, h = node(self.a, f"{self.id}-line")["bounds"]
        o = window_rect(self.a.p.pid)
        return int(round(o["x"] + x + 4 + share * (w - 8))), int(round(o["y"] + y + h / 2 + dy))

    def move(self, share, dy=0):
        pointer("move", *self.point(share, dy))
        time.sleep(0.1)

    def press_at(self, share, dy=0):
        self.move(share, dy)
        pointer("click")
        time.sleep(0.3)

    def said(self):
        return node(self.a, self.id).get("label")

    def value(self):
        return node(self.a, f"{self.id}-line").get("value")


def asked(a):
    return [x for x in (out(a, "asked") or "").split(",") if x]


def reset(a):
    click(a, "reset")
    time.sleep(1.2)


def pointer_checks(a):
    b = Bar(a)
    check("playback-bar.first", b.said() == "Position, 0:34 of 1:36" and b.value() == "0:34 of 1:36" and out(a, "playing") == "false",
          [b.said(), b.value()])
    x, y, w, h = node(a, "bar-line")["bounds"]
    check("playback-bar.area", h >= 20, {"line's press area": [w, h]})

    b.press_at(0.75)
    check("playback-bar.three-quarters", asked(a) == ["72"] and out(a, "playing") == "false" and b.said() == "Position, 1:12 of 1:36",
          [asked(a), out(a, "playing"), b.said()])
    reset(a)
    click(a, "play")
    b.press_at(0.75)
    time.sleep(1.2)
    check("playback-bar.three-quarters-playing", asked(a) == ["72"] and out(a, "playing") == "true" and int(out(a, "position")) >= 73,
          [asked(a), out(a, "playing"), out(a, "position")])

    for name, share, want in (("start", 0, "0"), ("past-start", -0.01, "0"), ("end", 1, "96"), ("past-end", 1.0075, "96")):
        reset(a)
        b.press_at(share)
        check(f"playback-bar.{name}", asked(a) == [want], {"asked": asked(a), "wanted": want})

    for name, dy in (("above", -8), ("below", 8)):
        reset(a)
        b.press_at(0.75, dy)
        check(f"playback-bar.{name}-the-line", asked(a) == ["72"], asked(a))

    reset(a)
    b.move(0.25)
    pointer("down")
    b.move(0.5)
    b.move(0.75)
    time.sleep(0.3)
    held, shown, holds = asked(a), b.said(), out(a, "holds")
    pointer("up")
    time.sleep(0.3)
    check("playback-bar.drag", held == [] and shown == "Position, 1:12 of 1:36" and holds == "h" and asked(a) == ["72"] and out(a, "holds") == "hr",
          {"while held": [held, shown, holds], "after": [asked(a), out(a, "holds")]})

    reset(a)
    b.move(0.75)
    pointer("down")
    time.sleep(0.3)
    shown = b.said()
    key("Escape")
    pointer("up")
    time.sleep(0.3)
    check("playback-bar.escape", shown == "Position, 1:12 of 1:36" and asked(a) == [] and b.said() == "Position, 0:34 of 1:36" and out(a, "holds") == "hr",
          [shown, asked(a), b.said(), out(a, "holds")])

    reset(a)
    b.move(0.5)
    pointer("down")
    b.move(0.75, 150)
    pointer("up")
    time.sleep(0.3)
    check("playback-bar.release-below", asked(a) == ["72"], asked(a))
    reset(a)
    b.move(0.5)
    pointer("down")
    b.move(1.1, 60)
    pointer("up")
    time.sleep(0.3)
    check("playback-bar.release-past-end", asked(a) == ["96"], asked(a))

    reset(a)
    click(a, "mute")
    b.move(0.75)
    pointer("click")
    time.sleep(0.4)
    early = b.said()
    time.sleep(1.2)
    late = b.said()
    check("playback-bar.never-answers", asked(a) == ["72"] and early == "Position, 1:12 of 1:36" and late == "Position, 0:34 of 1:36",
          [asked(a), early, late])

    reset(a)
    click(a, "other-soon")
    b.move(0.75)
    pointer("down")
    time.sleep(1.8)
    b.move(0.5)
    shown = b.said()
    pointer("up")
    time.sleep(0.4)
    check("playback-bar.another-item", asked(a) == [] and shown == "Position, 0:34 of 1:36", [asked(a), shown])

    reset(a)
    where = b.point(0.75)
    click(a, "fixed-soon")
    pointer("move", *where)
    pointer("down")
    time.sleep(1.8)
    gone, holds = not node(a, "bar-line"), out(a, "holds")
    pointer("up")
    time.sleep(0.3)
    check("playback-bar.seek-taken-away", gone and holds == "hr" and asked(a) == [] and b.said() == "Position, 0:34 of 1:36",
          [gone, holds, asked(a), b.said()])
    pointer("move", *where)
    pointer("click")
    time.sleep(0.3)
    check("playback-bar.cannot-seek", asked(a) == [] and not node(a, "bar-line") and b.said() == "Position, 0:34 of 1:36",
          [asked(a), b.said()])

    reset(a)
    where = b.point(0.75)
    click(a, "unknown")
    pointer("move", *where)
    pointer("click")
    time.sleep(0.3)
    check("playback-bar.unknown-length", asked(a) == [] and not node(a, "bar-line") and b.said() == "Position, 0:34",
          [asked(a), b.said()])
    reset(a)

    m = Bar(a, "menu")
    m.press_at(0.75)
    said = m.said()
    click(a, "run-menu")
    time.sleep(2.3)
    moved = m.said()
    click(a, "run-menu")
    check("playback-bar.point-in-time", said == "Song position, 1:12 of 1:36" and moved in ("Song position, 1:14 of 1:36", "Song position, 1:15 of 1:36"),
          [said, moved])


def ringed(a, name):
    """The colored pixels (the ring's, in the accent) just above the line, where nothing else is."""
    a.inspect.idle(5)
    path = os.path.join(OUT, name)
    a.inspect.call("snapshot", path=path)
    rows = read_png(path)[2]
    x, y, w, h = node(a, "bar-line")["bounds"]
    return sum(max(p[:3]) - min(p[:3]) > 40 for row in rows[int(y) - 3:int(y) + 4] for p in row[int(x + w / 2):int(x + w - 8)])


def keyboard_checks(a):
    reset(a)
    plain = ringed(a, "rest.png")
    key("Tab")
    reached = focused(a)
    ring = ringed(a, "focus.png")
    check("playback-bar.tab", reached == ["bar-line"], reached)
    check("playback-bar.ring", plain == 0 and ring > 20, {"ring pixels before": plain, "focused": ring})
    seen = []
    for k, want in (("Right", "0:39"), ("Left", "0:34"), ("Up", "0:39"), ("Down", "0:34"), ("Page_Up", "1:24"), ("Page_Down", "0:34"),
                    ("End", "1:36"), ("Right", "1:36"), ("Home", "0:00"), ("Left", "0:00")):
        key(k)
        seen.append((k, node(a, "bar-line").get("value"), f"{want} of 1:36"))
    check("playback-bar.keys", all(got == want for _, got, want in seen) and out(a, "playing") == "false", seen)
    stops = []
    for _ in range(12):
        key("Tab")
        stops += focused(a)
    check("playback-bar.tab-never-the-menu", "menu-line" not in stops and "play" in stops and "bar-line" in stops, stops)


def reader_checks(a):
    reset(a)
    c = Client(a.p.pid)
    time.sleep(1.0)
    s = c.find("Position")
    read = s and [c.prop(s["path"], "Value", k) for k in ("CurrentValue", "MinimumValue", "MaximumValue", "Text")]
    check("playback-bar.reader", bool(read) and "34" in read[0] and "96" in read[2] and "0:34 of 1:36" in read[3],
          {"node": s and {k: s[k] for k in ("role", "name", "ifaces")}, "read": read})
    check("playback-bar.reader-group", c.find("Position, 0:34 of 1:36") is not None, [n["name"] for n in c.walk() if n["name"]])
    if s:
        c.set_prop(s["path"], "Value", "CurrentValue", "<50.0>")
        time.sleep(0.5)
    check("playback-bar.reader-sets", asked(a) == ["50"], asked(a))


def glide_app(length, rate=1, start=None):
    a = App(bundle=BUNDLE, size="480x200", n=0, env={"GLIDE_LENGTH": str(length), "GLIDE_RATE": str(rate), "KIT_WATCH_DRAWN": "bar-played", **({} if start is None else {"GLIDE_START": str(start)})})
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    return a


def frames(a, seconds, act=None):
    """The frames drawn over `seconds` (after `act`): (ms, where the fill ends, or None)."""
    a.inspect.call("lists", record=True)
    if act:
        act()
    time.sleep(seconds)
    drawn = a.inspect.call("lists", record=False).get("drawn") or []
    end = lambda r: None if r is None else r[0] + r[2]
    return [(f["at"], end((f["nodes"].get("bar-played") or {}).get("rect"))) for f in drawn]


def steps(fs):
    """The moves of the fill's end from one drawn frame to the next."""
    w = [w for _, w in fs if w is not None]
    return [round(q - p, 2) for p, q in zip(w, w[1:]) if q != p]


def renders(a):
    click(a, "tell")
    return int(out(a, "renders"))


def cpu(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) / os.sysconf("SC_CLK_TCK")


def glide_checks():
    # 40 s on a line of about 216 pt: some 5 pt a second.
    a = glide_app(40)
    try:
        before = renders(a)
        d = steps(frames(a, 3))
        made = renders(a) - before
        check("playback-bar.glide.steps", len(d) >= 10 and all(0 < s <= 2 for s in d), {"steps of the fill, pt, in 3 s": d})
        check("playback-bar.glide.no-render-a-step", made <= 9 and len(d) >= 10, {"renders, the two presses with them": made, "steps": len(d)})
        for name in ("agree", "off"):
            d = steps(frames(a, 2.5, lambda: click(a, name)))
            check(f"playback-bar.glide.{name}", bool(d) and all(0 <= s <= 2 for s in d), {"steps": d})
        d = steps(frames(a, 0.8, lambda: click(a, "jump")))
        check("playback-bar.glide.jump", bool(d) and min(d) < -40, {"steps": d})
        click(a, "pause")
        time.sleep(0.5)
        d = frames(a, 2)
        check("playback-bar.glide.pause", len(d) <= 1 and not steps(d), {"frames in 2 s": len(d), "steps": steps(d)})
        stood = [w for _, w in frames(a, 0.5, lambda: click(a, "agree")) if w is not None]
        time.sleep(2.0)
        d = steps(frames(a, 1.0, lambda: click(a, "resume")))
        check("playback-bar.glide.resume", len(d) >= 2 and all(0 < s <= 2 for s in d), {"stood at": stood[-1:], "steps in the first second": d})
        d = steps(frames(a, 2.5, lambda: click(a, "off")))
        check("playback-bar.glide.first-report", bool(d) and all(0 <= s <= 2 for s in d), {"steps": d})
    finally:
        a.stop()
    a = glide_app(40)
    try:
        a.inspect.call("reduced_motion", on=True)
        time.sleep(1.5)
        d = steps(frames(a, 4))
        check("playback-bar.glide.reduced", 2 <= len(d) <= 5 and all(s > 3 for s in d), {"steps in 4 s": d})
    finally:
        a.inspect.call("reduced_motion", on=None)
        a.stop()
    # (A run that asks about one fault leaves the long ones out: PLAYBACK_SKIP=zero,cost.)
    skip = os.environ.get("PLAYBACK_SKIP", "").split(",")
    # A two hour film from 0: after a minute the fill ends where the place is, to a pixel.
    if "zero" not in skip:
        began = time.time()
        a = glide_app(7200, 1, 0)
        try:
            time.sleep(max(0, 60 - (time.time() - began)))
            a.inspect.present()
            x, _, w, _ = node(a, "bar-line")["bounds"]
            played = a.inspect.drawn("bar-played")["bounds"]
            took = time.time() - began
            # The line is the press's area less 4 at each end.
            line, end = w - 8, played[0] + played[2] - (x + 4)
            want = took / 7200 * line
            check("playback-bar.glide.from-zero", abs(end - want) <= 1.0, {"fill ends at": end, "wanted": want, "after s": took, "line": line})
        finally:
            a.stop()
    if "cost" in skip:
        return
    # What it costs over 30 s: paused, a 3 minute song, a 2 hour film. The words change once a second.
    for name, length, rate, least, most in (("paused", 180, 0, 0, 1), ("song", 180, 1, 30, 90), ("film", 7200, 1, 25, 40)):
        a = glide_app(length, rate)
        try:
            before, c, t = renders(a), cpu(a.p.pid), time.monotonic()
            fs = frames(a, 30)
            used, took = cpu(a.p.pid) - c, time.monotonic() - t
            made = renders(a) - before
            print(f"MEASURE playback-bar.cost.{name}: {len(fs)} frames, {len(steps(fs))} steps of the fill, {made} renders, {used:.2f} s of processor in {took:.0f} s", flush=True)
            check(f"playback-bar.cost.{name}", least <= len(fs) <= most, {"frames in 30 s": len(fs), "from": least, "to": most})
        finally:
            a.stop()
    # A window that is not on the screen (sway's scratchpad): what is drawn for it.
    a = glide_app(40)
    try:
        subprocess.run(["swaymsg", f"[pid={a.p.pid}] move scratchpad"], check=True, capture_output=True, timeout=5)
        time.sleep(1.0)
        c = cpu(a.p.pid)
        fs = frames(a, 10)
        print(f"MEASURE playback-bar.cost.hidden-window: {len(fs)} frames, {cpu(a.p.pid) - c:.2f} s of processor in 10 s", flush=True)
    finally:
        a.stop()


def run(checks):
    a = start()
    try:
        for c in checks:
            try:
                c(a)
            except Exception as e:  # noqa: BLE001
                check(f"playback-bar.{c.__name__}", False, {"error": repr(e)[:800]})
    finally:
        a.stop()


def main():
    os.makedirs(OUT, exist_ok=True)
    run((pointer_checks, keyboard_checks))
    try:
        glide_checks()
    except Exception as e:  # noqa: BLE001
        check("playback-bar.glide", False, {"error": repr(e)[:800]})
    assistive(True)
    try:
        run((reader_checks,))
    finally:
        assistive(False)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
