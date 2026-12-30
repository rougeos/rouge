#!/usr/bin/env python3
"""A zoom view's picture is painted where the view says that it is (T1118).

zoom_jump.py judges the rectangle that the renderer reports for the content. Here the screen is read:
after a pinch the two were not the same, and every check of the rectangle passed while the picture stood
200 points beside it.

Under our compositor, headless with its test input, at scales 1, 1.5 and 2, test/app/zoomPixels.tsx shows
a picture whose every cell has a color of its own, in a view that starts at a part of a pixel. Fingers
pinch it, rest on it, lift, scroll it and pinch it again, and keys ask for zooms. Each time nothing is
drawn any more, with the fingers still down or lifted, the compositor's picture of the screen is read:
along lines through the view, each border between two cells is where the reported rectangle has it,
within EPS pixels.

And where the view says that it is, by the same readings and in each frame in between: while fingers
pinch, the point that they took stays under the pointer within a pixel, also when the picture is smaller
than the view or shows a gap at an edge; a pinch that begins beside the picture is about its middle;
when they lift it goes to its place, centered or to the edge; and a pinch on the way there begins from
where the picture is drawn. The Mac's Preview does all of it.

    python3 packages/components/test/zoom_pixels.py         # after building test/app/zoomPixels.tsx

Without the compositor's binary an UNJUDGED line, as the other checks under it (pinch.py)."""
import json, os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import png_rows  # noqa: E402
import flick  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "zoomPixels.mjs")
SCALES = (1, 1.5, 2)
OUTPUT, WINDOW = (560, 420), "500x360"
KEYS = {"f": 33, "1": 2, "2": 3}
CELL = 45
# Pixels: a scaled picture's border is spread over two of them, and at rest it is put on whole ones.
EPS = 1.5
# So many borders have to be read along each axis, for a reading to say anything.
LEAST = 4
# Edges of the view that the bars and the window's own corners may cover, in points.
MARGIN = 20
STILL_S = 0.3


class Stand:
    """The app under the compositor at `scale`, what is sent to it and what it reports."""

    def __init__(self, work, scale):
        self.scale, self.name = scale, f"zoompixels{round(scale * 10)}"
        rt = os.path.join(work, self.name)
        os.mkdir(rt, 0o700)
        env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("NOTIFY_SOCKET", None)
        self.log_path = os.path.join(rt, "compositor.log")
        self.log = open(self.log_path, "w")
        self.comp = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "x".join(str(round(v * scale)) for v in OUTPUT), "--scale", str(scale),
             "--renderer", "pixman", "--socket", self.name, "--control", "--no-shell-folders", "--wallpaper", "none"],
            cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self.ctl, self.app = os.path.join(rt, self.name + ".control"), None
        self.record, self.read_to, self.last, self.frames = os.path.join(rt, "record.jsonl"), 0, None, []
        # Every frame there was: `frames` begins anew with a pinch.
        self.drawn = []
        if not wait_for(lambda: os.path.exists(self.ctl), 15):
            raise RuntimeError("the compositor did not start: " + open(self.log_path, errors="replace").read()[-2000:])
        self.app = App(bundle=BUNDLE, size=WINDOW, n=0, painter="cpu", cwd=KIT,
                       env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": self.name, "KIT_SCROLL_RECORD": self.record})
        self.app.wait_first_frame(30)
        self.app.wait_sockets()
        self.window = wait_for(lambda: flick.the_window(self.ctl), 10)

    def send(self, cmd, **more):
        r = ask(self.ctl, dict({"cmd": cmd}, **more))
        if not r.get("ok"):
            raise RuntimeError(f"{cmd} {more}: {r}")

    def read(self):
        """Whether frames were drawn since the last read; the last one is kept."""
        try:
            with open(self.record, "rb") as f:
                f.seek(self.read_to)
                data = f.read()
        except FileNotFoundError:
            return False
        data = data[: data.rfind(b"\n") + 1]
        self.read_to += len(data)
        new = [dict(r["view"], t=r["t"]) for r in map(json.loads, data.splitlines()) if r["k"] == "zoom"]
        self.last = new[-1] if new else self.last
        self.frames += new
        self.drawn += new
        return bool(new)

    def settle(self):
        until, quiet = time.monotonic() + 4, time.monotonic() + STILL_S
        while time.monotonic() < min(until, quiet):
            time.sleep(0.02)
            if self.read():
                quiet = time.monotonic() + STILL_S

    def point(self, x, y):
        self.pointer = (x, y)
        self.send("test_motion", x=self.window["x"] + x, y=self.window["y"] + y)

    def key(self, k):
        for state in ("press", "release"):
            self.send("test_key", code=KEYS[k], state=state)

    def pinch_event(self, phase, **more):
        self.send("test_pinch", phase=phase, time_us=int(time.monotonic() * 1e6), **more)
        time.sleep(0.012)

    def begin(self):
        """A pinch begins: from here on the frames are kept."""
        self.read()
        self.frames = self.frames[-1:]
        self.pinch_event("begin", fingers=2)

    def strays(self, about=None):
        """How far, in pixels, the content's point under the pointer (or at `about`) went from there
        in the frames of the pinch, at most; and in how many it was drawn."""
        frames = [f for f in self.frames if f["pinched"]]
        if not frames:
            return None, 0
        x, y = about or self.pointer
        point = lambda f: [(at - f["content"][i]) / f["content"][2 + i] for i, at in enumerate((x, y))]
        first = point(frames[0])
        away = [abs(p - q) * f["content"][2 + i] * self.scale for f in frames for i, (p, q) in enumerate(zip(point(f), first))]
        return max(away), len(frames)

    def pan(self, dx, dy, steps=6):
        for _ in range(steps):
            self.send("test_scroll", source="finger", dx=-dx / steps, dy=-dy / steps, time_us=int(time.monotonic() * 1e6))
            time.sleep(0.012)
        time.sleep(0.12)
        self.send("test_scroll", source="finger", dx=-0.0, dy=-0.0, time_us=int(time.monotonic() * 1e6))

    def painted(self):
        """What is wrong with the painted picture, and how it was read."""
        self.settle()
        content, view = self.last["content"], self.last["view"]
        rows = png_rows(ask(self.ctl, {"cmd": "picture"})["png"])
        zoom, off, read = content[2] / 1440, [0.0, 0.0], []
        for axis in (0, 1):
            origin = [self.window["x"], self.window["y"]]
            px = lambda at, i: (origin[i] + at) * self.scale
            first, end = (round(px(view[axis] + MARGIN, axis)), round(px(view[axis] + view[2 + axis] - MARGIN, axis)))
            other = 1 - axis
            borders = []
            for share in (0.23, 0.41, 0.58, 0.77):
                line = round(px(view[other] + view[2 + other] * share, other))
                colors = [tuple(rows[line][i * 4:i * 4 + 3]) if axis == 0 else tuple(rows[i][line * 4:line * 4 + 3]) for i in range(first, end)]
                borders += [(first + at, k) for at, k in crossings(colors, axis)]
            for at, k in borders:
                by = at - px(content[axis] + k * CELL * zoom, axis)
                if abs(by) > abs(off[axis]):
                    off[axis] = by
            read.append(len(borders))
        seen = {"painted off by": [round(v, 1) for v in off], "borders read": read, "zoom": round(zoom, 3), "reported": [round(v, 1) for v in content]}
        return max(map(abs, off)) <= EPS and min(read) >= LEAST, seen

    def stop(self):
        if self.app:
            self.app.stop()
        self.comp.send_signal(signal.SIGTERM)
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        self.log.close()


def has_bar(frame, axis):
    """Whether a thumb is drawn that scrolls along `axis`: the one down the side is for the second."""
    thumb = frame["bars"][1 - axis]
    return bool(thumb) and thumb[1] > 0.02 and min(thumb[0][2], thumb[0][3]) > 0


def crossings(colors, axis):
    """(where, the number of the cell that begins there), in pixels from the line's start, of each
    border between two cells that is clear of the next."""
    number = lambda c: (c[axis] - 20) / (6, 9)[axis]
    out = []
    for i in range(3, len(colors) - 3):
        a, b = colors[i - 1][2], colors[i][2]
        if (a - 125) * (b - 125) >= 0:
            continue
        before, after = number(colors[i - 3]), number(colors[i + 2])
        k = round(after)
        if abs(after - k) < 0.25 and abs(before - (k - 1)) < 0.25:
            # Pixel i covers i to i + 1: its color is that of its middle.
            out.append((i - 0.5 + (125 - a) / (b - a), k))
    return out


def judge(s):
    """The gestures at one scale: a reading after each."""
    ok = lambda what: check(f"zoom.pixels.{s.scale}.{what}", *s.painted())
    changes = lambda *scales: [s.pinch_event("change", scale=scale) for scale in scales]

    def under(what, about=None):
        away, many = s.strays(about)
        check(f"zoom.pixels.{s.scale}.{what}: its point stays", many > 1 and away <= 1, {"pixels": away, "frames": many})

    def rests(what):
        """Centered where it fits, to a whole pixel; no gap at an edge where it does not."""
        c, v = s.last["content"], s.last["view"]
        gaps = [(c[i] - v[i], v[i] + v[2 + i] - c[i] - c[2 + i]) for i in (0, 1)]
        right = all(abs(a - b) <= 2.1 / s.scale if a + b > 0 else max(a, b) <= 1 / s.scale for a, b in gaps)
        check(f"zoom.pixels.{s.scale}.{what}: in its place", right, {"gaps": [[round(g, 1) for g in pair] for pair in gaps]})

    s.point(170, 130)
    s.settle()
    fit = s.last["scale"]
    ok("fit")
    s.begin()
    changes(1.2, 1.5, 1.83)
    ok("a pinch in, held")
    under("a pinch in")
    if not s.last["scale"] > 1.5 * fit:
        check(f"zoom.pixels.{s.scale}.input", False, {"scale": [fit, s.last["scale"]]})
    s.pinch_event("end")
    ok("a pinch in, lifted")
    s.begin()
    changes(1.1, 1.37)
    ok("in again, held")
    under("in again")
    s.pinch_event("end")
    ok("in again, lifted")
    s.pan(-41.7, -23.4)
    ok("scrolled")
    s.begin()
    changes(0.9, 0.81)
    ok("out, held")
    changes(0.6, 0.35)
    ok("out until it fits, held")
    under("out until it fits")
    c, v = s.last["content"], s.last["view"]
    check(f"zoom.pixels.{s.scale}.out until it fits: not centered under the fingers",
          abs(c[0] + c[2] / 2 - v[0] - v[2] / 2) > 10, {"content": c, "view": v})
    s.pinch_event("end")
    # Taken again on its way to the middle.
    time.sleep(0.06)
    s.begin()
    changes(1.05, 1.2)
    ok("taken on its way back, held")
    under("taken on its way back")
    s.pinch_event("end")
    ok("out until it fits, lifted")
    rests("out until it fits")
    # Beside it: over the view's corner.
    s.key("f")
    s.settle()
    s.begin()
    changes(0.7)
    s.pinch_event("end")
    s.settle()
    s.point(60, 60)
    c = s.last["content"]
    s.begin()
    changes(1.1, 1.3)
    ok("beside it, held")
    under("beside it", (c[0] + c[2] / 2, c[1] + c[3] / 2))
    s.pinch_event("end")
    # At a corner, far in and out past fit: the owner's own sequence.
    s.key("1")
    ok("to 100%")
    s.point(60, 60)
    s.begin()
    changes(1.13, 1.31)
    ok("over 100%, held")
    s.pinch_event("end")
    ok("over 100%, lifted")
    rests("over 100%")
    s.begin()
    changes(0.7, 0.4, 0.2, 0.15)
    ok("from a corner out past fit, held")
    under("from a corner out past fit")
    s.pinch_event("end")
    ok("from a corner out past fit, lifted")
    rests("from a corner out past fit")
    # How the last one went: in many frames, and nearly all of it in a third of a second.
    places = [(f["t"], f["content"][0]) for f in s.frames if not f["pinched"]][1:]
    began, end = places[0][0], places[-1][1]
    slow = [t - began for t, x in places if abs(x - end) > 0.05 * abs(places[0][1] - end)]
    check(f"zoom.pixels.{s.scale}.it goes to its place in a quarter of a second", len({x for _, x in places}) >= 5 and max(slow) < 0.35,
          {"frames": len(places), "seconds to 95%": round(max(slow), 3)})
    s.point(431, 297)
    s.key("f")
    ok("back to fit")
    rests("back to fit")
    # With reduced motion it is there at once.
    s.app.inspect.call("reduced_motion", on=True)
    s.begin()
    changes(0.8, 0.5)
    s.pinch_event("end")
    ok("with reduced motion, lifted")
    rests("with reduced motion")
    places = {round(f["content"][0], 1) for f in s.frames if not f["pinched"]} - {round(s.frames[0]["content"][0], 1)}
    check(f"zoom.pixels.{s.scale}.with reduced motion it is there at once", len(places) == 1, {"places": sorted(places)})


def bars(s):
    """No frame has a bar along a side all of whose content is in view; where one is not, it may."""
    frames = [f for f in s.drawn if f["view"]]
    # The rectangles come in 64ths of a point. More than that over the view is something to scroll,
    # if for one frame of a way to Fit, and it has a bar.
    stray = [f for f in frames for a in (0, 1) if f["content"][2 + a] <= f["view"][2 + a] + 1 / 32 and has_bar(f, a)]
    seen = sum(has_bar(f, a) for f in frames for a in (0, 1))
    first = stray[0] if stray else {}
    check(f"zoom.pixels.{s.scale}.no scroll bar where the content fits", not stray and seen > 0,
          {"frames with one": len(stray), "with a bar anywhere": seen, "first": {k: first.get(k) for k in ("content", "view", "bars", "pinched")}})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("zoom.pixels.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED zoom.pixels: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)")
        return 0
    if not os.path.exists(BUNDLE):
        check("zoom.pixels.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-zoompx-", dir="/tmp")
    saved = os.path.join(KIT, "tests", "results", "zoom-pixels")
    os.makedirs(saved, exist_ok=True)
    try:
        for scale in SCALES:
            s = Stand(work, scale)
            try:
                judge(s)
                bars(s)
                check(f"zoom.pixels.{scale}.app-alive", s.app.p.poll() is None and "panicked" not in open(s.app.err_path, errors="replace").read(), {})
            finally:
                for path in (s.record, s.app and s.app.err_path, s.log_path):
                    if path and os.path.exists(path):
                        shutil.copy(path, os.path.join(saved, f"{scale}-{os.path.basename(path)}"))
                s.stop()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
