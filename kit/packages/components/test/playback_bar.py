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
Home and End to the ends. Right to left the line fills from the right and the arrows are mirrored.

Assistive technology: a slider with its name, its value and bounds and the time in words, a set
value asks for the place; where it takes no press there is no slider and the group still says the
time.

    python3 playback_bar.py   # in the headless session (tests/lib/session.sh). Linux only."""
import os, sys, time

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


def start(language=None):
    env = {}
    if language:
        # A language is taken only with a catalog beside the bundle; an empty one keeps the English words.
        locales = os.path.splitext(BUNDLE)[0] + ".locales"
        os.makedirs(locales, exist_ok=True)
        with open(os.path.join(locales, language + ".json"), "w") as f:
            f.write('{"messages":{}}')
        env["KIT_LANG"] = language
    a = App(bundle=BUNDLE, size="480x400", n=0, env=env)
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
    """The blue pixels of the window's picture around the bar's line: the ring's."""
    a.inspect.idle(5)
    path = os.path.join(OUT, name)
    a.inspect.call("snapshot", path=path)
    rows = read_png(path)[2]
    x, y, w, h = node(a, "bar-line")["bounds"]
    # Just over the line, which is 6 high in the middle of the place that takes a press.
    top = int(y + h / 2 - 3 - 1)
    return sum(p[2] > p[0] + 40 for p in rows[top][int(x + w / 2):int(x + w - 8)])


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


def right_to_left_checks(a):
    b = Bar(a)
    b.press_at(0.25)
    check("playback-bar.rtl.press", asked(a) == ["72"], {"a press a quarter from the left": asked(a)})
    a.inspect.idle(5)
    bar, line = node(a, "bar")["bounds"], node(a, "bar-line")["bounds"]
    path = os.path.join(OUT, "rtl.png")
    a.inspect.call("snapshot", path=path)
    row = read_png(path)[2][int(line[1] + line[3] / 2)]
    blue = [x for x in range(int(line[0]), int(line[0] + line[2])) if row[x][2] > row[x][0] + 40]
    check("playback-bar.rtl.fill-from-the-right", bool(blue) and max(blue) >= line[0] + line[2] - 8 and min(blue) > line[0] + line[2] * 0.2,
          {"line": line, "bar": bar, "filled from": blue[:1], "to": blue[-1:]})
    a.action("bar-line", "focus")
    time.sleep(0.2)
    key("Left")
    check("playback-bar.rtl.arrows", node(a, "bar-line").get("value") == "1:17 of 1:36", node(a, "bar-line").get("value"))


def run(checks, language=None):
    a = start(language)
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
    assistive(True)
    try:
        run((reader_checks,))
    finally:
        assistive(False)
    run((right_to_left_checks,), "ar")
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
