#!/usr/bin/env python3
"""In no drawn frame does a zoom view's content jump, or go out of the view but under a pinch (T1118).

Under our compositor, headless with its test input, the fingers of test/app/zoomJump.tsx pinch,
scroll, fling and rest, and keys ask for zooms, make the view smaller and give the content another
shape; the frame recorder (KIT_SCROLL_RECORD) says where every drawn frame has the content. Along
each axis, in every frame:

- content no longer than the view is within it, one longer leaves no gap inside an edge. What is
  out by more than that only gets smaller, but for what the fingers scroll past an edge: that is
  the stretch of any scroll area, and no more. A pinch is free of this and the next rule: its point
  stays under the fingers until they lift, as in the Mac's Preview (zoom_pixels.py has that point);
- content that fits is centered, or nearer the center than in the frame before;
- content moves no further than a zoom about some point of the view takes it, and what the
  fingers scrolled, or their glide;
- at rest it is where the rule puts it.

And a way is drawn in many frames, not in the one at its end; and the first frame that has a view,
the window's own and one that opens in the place of another, has the content where it opens.

Named cases, then random sequences from a fixed seed: `ZOOM_SEED`, `ZOOM_SEQUENCES` (how many: 40,
and 200 or more before a change to the view lands, docs/zoom.md), `ZOOM_ONLY` (the numbers of those
to run alone, commas). A failed sequence prints what it did.
Without the compositor's binary an UNJUDGED line, as the other checks under it (pinch.py).

    python3 packages/components/test/zoom_jump.py            # after building test/app/zoomJump.tsx"""
import contextlib, json, math, os, random, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
import flick  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "zoomJump.mjs")
SEED = int(os.environ.get("ZOOM_SEED", "2718"))
SEQUENCES = int(os.environ.get("ZOOM_SEQUENCES", "40"))
ONLY = [int(n) for n in os.environ.get("ZOOM_ONLY", "").split(",") if n]
# Points: what a whole pixel and f32 rounding leave.
EPS = 1.5
# The stretch past an edge (rune's ScrollPhysics::APPKIT_NATIVE): how much of a pull shows at first,
# and ever less of it further out. And how far the fastest glide, 20,000 points a second, runs past
# an edge: 0.31 of its speed over 12.5 a second and e.
STRETCH = 0.075
GLIDE_PAST = 183.0
GLIDE_MOST = 20000.0
# Points that a frame may move beyond what explains it: the fingers' last movement is drawn a frame
# later than it is told, and a pan during a way is at another scale.
STRAY = 10.0
# A way in fewer frames than this, or with more of it than this in one, was not drawn as it went.
# It takes 480 ms: 29 frames at 60 a second, about 20 on the runners.
WAY_FRAMES = 8
WAY_SHARE = 0.5
# How much of what is left of a way a second of it goes at most: a fifth or so in a frame.
WAY_FASTEST = 15.0
# How long the way back after a pinch takes, at most.
WAY_BACK_S = 0.5
# How long the content has not moved when it is at rest: a way that is due begins sooner.
STILL_S = 0.3
KEYS = {"f": 33, "1": 2, "2": 3, "5": 6, "3": 4, "r": 19, "p": 25, "o": 24}
# The content the app begins with, at 100%.
WIDE = (1440, 960)
CONTROL_KEY = 29


class Stand:
    """The app under the compositor, what is sent to it and the frames it drew."""

    def __init__(self, work):
        self.comp, self.log_file, self.log_path, rt, self.ctl = flick.start(work, "zoomjump")
        self.record = os.path.join(work, "record.jsonl")
        self.app = App(bundle=BUNDLE, size="648x450", n=0, painter="cpu", cwd=KIT,
                       env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "zoomjump", "KIT_SCROLL_RECORD": self.record})
        self.app.wait_first_frame(30)
        self.app.wait_sockets()
        self.window = wait_for(lambda: flick.the_window(self.ctl), 10)
        self.read_to = 0
        self.frames = []
        # What the fingers scrolled since the last frame, each way counted, and whether they came
        # down or lifted.
        self.wheel, self.phases = [0.0, 0.0], set()
        # What was done since the last `begin`, for the report of a failure.
        self.did = []
        # The pointer moved during a pinch, which takes the content with it.
        self.is_pointed = False
        self.is_small = self.is_tall = False

    def read(self):
        """The frames drawn since the last read."""
        new = []
        try:
            with open(self.record, "rb") as f:
                f.seek(self.read_to)
                data = f.read()
        except FileNotFoundError:
            return new
        data = data[: data.rfind(b"\n") + 1]
        self.read_to += len(data)
        for line in data.splitlines():
            r = json.loads(line)
            if r["k"] == "ev":
                self.wheel = [self.wheel[0] + abs(r["dx"]), self.wheel[1] + abs(r["dy"])]
                self.phases.add(r["phase"])
            elif r["k"] == "zoom":
                new.append(dict(r["view"], t=r["t"], wheel=self.wheel, phases=self.phases))
                self.wheel, self.phases = [0.0, 0.0], set()
        self.frames += new
        return new

    def settle(self):
        """Until the content rests. Its bars may still fade: they are not judged."""
        until, quiet = time.monotonic() + 4, time.monotonic() + STILL_S
        while time.monotonic() < min(until, quiet):
            time.sleep(0.02)
            drawn = self.frames[-1:] + self.read()
            if any(a["content"] != b["content"] or b["pinched"] for a, b in zip(drawn, drawn[1:])):
                quiet = time.monotonic() + STILL_S

    def send(self, cmd, **more):
        r = ask(self.ctl, dict({"cmd": cmd}, **more))
        if not r.get("ok"):
            raise RuntimeError(f"{cmd} {more}: {r}")

    def point(self, x, y):
        self.did.append(f"point {x:.0f},{y:.0f}")
        self.send("test_motion", x=self.window["x"] + x, y=self.window["y"] + y)

    def key(self, k):
        self.did.append(f"key {k}")
        self.is_small ^= k == "r"
        self.is_tall ^= k == "p"
        for state in ("press", "release"):
            self.send("test_key", code=KEYS[k], state=state)

    def scroll(self, dx, dy):
        """Two fingers move, and the content with them: right and down."""
        self.send("test_scroll", source="finger", dx=-float(dx), dy=-float(dy), time_us=int(time.monotonic() * 1e6))

    def pinch_event(self, phase, **more):
        self.send("test_pinch", phase=phase, time_us=int(time.monotonic() * 1e6), **more)

    def wait(self, ms):
        self.did.append(f"wait {ms:.0f}")
        time.sleep(ms / 1000)

    def pan(self, dx, dy, steps=8, gaps=(10,), is_lifted=True):
        self.did.append(f"pan {dx:.0f},{dy:.0f} in {steps}{'' if is_lifted else ', not lifted'}")
        for i in range(steps):
            self.scroll(dx / steps, dy / steps)
            time.sleep(gaps[i % len(gaps)] / 1000)
        if is_lifted:
            # A rest before the lift: no glide.
            time.sleep(0.12)
            self.scroll(0, 0)

    def fling(self, dx, dy, steps=6):
        self.did.append(f"fling {dx:.0f},{dy:.0f}")
        for _ in range(steps):
            self.scroll(dx / steps, dy / steps)
            time.sleep(0.008)
        self.scroll(0, 0)

    def lift(self):
        self.did.append("lift")
        self.scroll(0, 0)

    @contextlib.contextmanager
    def stopped(self):
        """The app draws no frame of what is done in here, and has it all for its next one."""
        pids = family(self.app.p.pid)
        for pid in pids:
            os.kill(pid, signal.SIGSTOP)
        try:
            yield
            time.sleep(0.05)
        finally:
            for pid in pids:
                os.kill(pid, signal.SIGCONT)

    def pinch(self, scales, gaps=(10,), moves=(), points=(), is_held=False):
        """`scales` since the begin, one a change, after `gaps` ms each. `moves`: what two fingers
        scroll with each change; `points`: where the pointer goes with it; `is_held`: the app draws
        no frame from before the begin to after the end."""
        self.did.append(f"pinch to {scales[-1]:.3g} in {len(scales)}, gaps {[round(g) for g in gaps]}"
                        + (", moving" if moves else "") + (", pointer moving" if points else "") + (", within one frame" if is_held else ""))
        self.is_pointed |= bool(points)
        with self.stopped() if is_held else contextlib.nullcontext():
            self.pinch_event("begin", fingers=2)
            for i, scale in enumerate(scales):
                time.sleep(gaps[i % len(gaps)] / 1000)
                if points:
                    x, y = points[i % len(points)]
                    self.send("test_motion", x=self.window["x"] + x, y=self.window["y"] + y)
                self.pinch_event("change", scale=scale)
                if moves:
                    self.scroll(*moves[i % len(moves)])
            time.sleep(gaps[0] / 1000)
            self.pinch_event("end")
            if moves:
                self.scroll(0, 0)

    def wheel_zoom(self, clicks):
        self.did.append(f"control wheel {clicks}")
        self.send("test_key", code=CONTROL_KEY, state="press")
        # The app is told of the key and of the wheel apart: the key first.
        time.sleep(0.2)
        for _ in range(abs(clicks)):
            self.send("test_scroll", source="wheel", v120_y=-120.0 if clicks > 0 else 120.0, time_us=int(time.monotonic() * 1e6))
            time.sleep(0.02)
        self.send("test_key", code=CONTROL_KEY, state="release")

    def reset(self):
        """Fit, the large view, the wide content, the pointer in the middle."""
        for k, is_on in (("r", self.is_small), ("p", self.is_tall)):
            if is_on:
                self.key(k)
        self.scroll(0, 0)
        self.key("f")
        self.point(325, 225)
        self.point(324, 225)
        self.settle()

    def stop(self):
        self.app.stop()
        self.comp.send_signal(signal.SIGTERM)
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        self.log_file.close()


def family(pid):
    """The process and its descendants."""
    out = [pid]
    for line in subprocess.run(["ps", "-eo", "pid=,ppid="], capture_output=True, text=True).stdout.split("\n"):
        f = line.split()
        if len(f) == 2 and int(f[1]) in out and int(f[0]) not in out:
            out.append(int(f[0]))
    return out


def measure(frame):
    """Along each axis: how far out the content is, how far off center if it fits, and its place."""
    c, v = frame["content"], frame["view"]
    out, off, at = [0.0, 0.0], [None, None], [c[0] - v[0], c[1] - v[1]]
    for i in (0, 1):
        size, port = c[2 + i], v[2 + i]
        if size <= port + 0.5:
            out[i] = max(-at[i], at[i] + size - port, 0.0)
            off[i] = abs(at[i] - (port - size) / 2)
        else:
            out[i] = max(at[i], port - at[i] - size, 0.0)
    return out, off, at


def judge(frames, is_at_rest=True, is_pointed=False):
    """The frames that break a rule, in order; `frames[0]` is one at rest."""
    was = None
    # Along each axis: the fingers' fastest since they came down, and the glide's they lifted into,
    # in points a second (one that they come down on may go on); and how far out the content was
    # when they last moved it.
    fastest, glide, let_go = [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]
    # How far the fingers went since they came down, until what they stretched is back.
    went, is_down = [0.0, 0.0], False
    # When fingers that pinched last lifted: what they left is on its way back for a while.
    lifted = -math.inf
    # A way's next step is taken as soon as a frame is drawn (platform.rs), and seen in the one after:
    # what a frame shows of it went on during the frame before.
    after = 0.0
    for n, frame in enumerate(frames):
        if frame["view"] is None or frame["content"][2] <= 0:
            continue
        out, off, at = measure(frame)
        if was:
            before, was_out, was_off, was_at = was
            drawing, after = after, max(frame["t"] - before["t"], 0.001)
            share = min(WAY_FASTEST * max(after, drawing), 1.0)
            is_taken = frame["pinches"] > before["pinches"] or frame["commands"] > before["commands"]
            # Another view or another content is laid out at once, and between two pinches or commands
            # in one frame it may have been anywhere within the edges.
            is_anew = (before["view"][2:] != frame["view"][2:] or abs(shape(before) - shape(frame)) > 0.01
                       or frame["pinches"] - before["pinches"] + before["pinched"] > 1
                       or frame["pinches"] - before["pinches"] + frame["commands"] - before["commands"] > 1
                       or (is_pointed and (before["pinched"] or frame["pinches"] > before["pinches"])))
            # Where it was going until this frame, and where it goes from now on.
            goals = [f["at"] for f, is_goal in ((before, not before["pinched"]), (frame, not frame["pinched"] and (is_taken or before["pinched"]))) if is_goal]
            is_down = "ended" not in frame["phases"] and (is_down or "began" in frame["phases"])
            if before["pinched"] and not frame["pinched"]:
                lifted = frame["t"]
        for i in (0, 1):
            if not was:
                continue
            port, said = frame["view"][2 + i], None
            fingers = before["wheel"][i] + frame["wheel"][i]
            speed = min(fingers / max(after, 0.008), GLIDE_MOST)
            fastest[i] = max(fastest[i], speed)
            if "ended" in frame["phases"]:
                glide[i] = max(glide[i], fastest[i])
            # Content off center that is now longer than the view may be out by as much.
            past = let_go[i] + GLIDE_PAST * glide[i] / GLIDE_MOST if glide[i] else 0.0
            went[i] = went[i] + frame["wheel"][i] if is_down or frame["phases"] or frame["source"] == "EdgeReturn" else 0.0
            # What they stretch during a way is seen as far as the way has come.
            # A way to another size, or back to its place after a pinch, which may only move it.
            is_on_way = not frame["pinched"] and not before["pinched"] and (frame["content"][2] != before["content"][2] or frame["t"] - lifted < WAY_BACK_S)
            most = max(max(was_out[i], was_off[i] or 0.0, past) + STRETCH * fingers, STRETCH * went[i] if is_on_way else 0.0)
            # A pinch takes a way where it has come by then.
            is_pinch = frame["pinched"] or before["pinched"] or frame["pinches"] > before["pinches"]
            starts = [(was_at[i], before["content"][2 + i])]
            if frame["pinched"] and frame["pinches"] > before["pinches"]:
                goal = (before["at"][i], before["scale"] * frame["content"][2 + i] / frame["scale"])
                starts += [tuple(a + share * k / 8 * (b - a) for a, b in zip(starts[0], goal)) for k in range(1, 9)]
            size = frame["content"][2 + i]
            moved = min(beyond_a_zoom(at[i], size, *start, port) for start in starts)
            if is_pinch:
                # One that began beside the content is about its middle, which may be out of the view.
                moved = min(moved, *(abs(start[0] + start[1] / 2 - at[i] - size / 2) for start in starts))
            on_its_way = share * max((abs(to[i] - was_at[i]) for to in goals), default=0.0)
            if is_on_way:
                # It goes straight there, which is no zoom about a point of the view after a command
                # that came during another's way.
                straight = min((off_the_line(at[i], was_at[i], was_at[i] + share * (to[i] - was_at[i])) for to in goals), default=math.inf)
                moved = min(moved, straight + on_its_way)
            explained = 1.05 * fingers + abs(out[i] - was_out[i]) + 2 * glide[i] * after + on_its_way
            if out[i] > most + EPS and not is_pinch:
                said = "out of the view"
            elif off[i] is not None and was_off[i] is not None and not is_pinch and off[i] > max(was_off[i], past) + fingers + EPS:
                said = "away from the center"
            elif not is_anew and moved > explained + STRAY:
                said = "jumped"
            if fingers or not glide[i]:
                let_go[i] = out[i]
            if "began" in frame["phases"] or is_taken:
                fastest[i] = speed
            if is_taken or not (fingers or before["phases"] or frame["phases"]) and frame["offset"][i] == before["offset"][i]:
                glide[i] = 0.0
            if said:
                yield {"why": said, "frame": n, "of": len(frames), "axis": "xy"[i], "out": round(out[i], 1), "before": round(was_out[i], 1), "most": round(most, 1),
                       "jumped": round(moved, 1), "explained": round(explained, 1), "fingers": round(fingers, 1), "from": [round(v, 1) for v in was_at], "at": [round(v, 1) for v in at],
                       "size": [round(v) for v in frame["content"][2:]], "view": [round(v) for v in frame["view"][2:]], "offset": [round(v) for v in frame["offset"]],
                       "pinched": frame["pinched"], "source": frame["source"], "t": round(frame["t"], 3)}
        was = (frame, out, off, at)
    if is_at_rest and was:
        _, out, off, at = was
        if max(out) > EPS or any(o is not None and o > EPS for o in off):
            yield {"why": "at rest", "out": [round(v, 1) for v in out], "off center": [o and round(o, 1) for o in off], "at": [round(v, 1) for v in at]}


def beyond_a_zoom(at, size, was_at, was_size, port):
    """How far the near edge is from where a zoom about some point of the view leaves it."""
    grown = size / was_size
    ends = sorted((was_at * grown, was_at * grown + port * (1 - grown)))
    return max(ends[0] - at, at - ends[1], 0.0)


def off_the_line(at, start, end):
    """How far a place is from the stretch between two others."""
    return max(min(start, end) - at, at - max(start, end), 0.0)


def shape(frame):
    return frame["content"][3] / frame["content"][2]


def off_its_opening(frame, scale=None):
    """How far the content is from where a view opens it: in the middle, at `scale` or, for none, at its fit."""
    if frame["view"] is None:
        return math.inf
    place, port = frame["view"][:2], frame["view"][2:]
    size = [side * (scale or min(p / s for p, s in zip(port, WIDE))) for side in WIDE]
    opening = [at + (p - s) / 2 for at, p, s in zip(place, port, size)] + size
    return max(abs(a - b) for a, b in zip(frame["content"], opening))


def way(frames):
    """How many sizes a way was drawn in, and the most of it that one frame took."""
    sizes = [f["content"][2] for f in frames]
    steps = [abs(b - a) for a, b in zip(sizes, sizes[1:])]
    return sum(step > 0 for step in steps), max(steps, default=0.0) / max(abs(sizes[-1] - sizes[0]), 1e-6)


# ---------------------------------------------------------------------------------------------
# The cases

def ramp(to, steps):
    return [to ** (i / steps) for i in range(1, steps + 1)]


def zoomed(s, key="2", pan=(-300, -200)):
    s.key(key)
    s.settle()
    if pan != (0, 0):
        s.pan(*pan)
        s.settle()


# Not nearer the window's edge than its band for resizing and the scroll bars: they take the pointer
# from the view.
BAND = 24
CORNERS = {"near corner": (BAND, BAND), "far corner": (648 - BAND, 450 - BAND), "right edge": (648 - BAND, 225), "bottom edge": (324, 450 - BAND)}
# As a trackpad sends them: uneven, with gaps.
UNEVEN = (8, 25, 11, 70, 9, 9, 16, 120, 8)


def pan_in_the_frame(s):
    """Two fingers scroll on before the smaller content's own edges are laid out."""
    with s.stopped():
        s.pinch(ramp(0.5, 3))
        s.pan(-100, -130, steps=4, is_lifted=False)
    s.wait(100)
    s.lift()


def named():
    """(name, how it starts, what is done)."""
    for how, is_held in (("drawn as it goes", False), ("within one frame", True)):
        for label, to in (("to about Fit", 0.22), ("to small", 0.08), ("to 75%", 0.375)):
            yield f"200% scrolled, pinched {label}, {how}", zoomed, lambda s, to=to, h=is_held: s.pinch(ramp(to, 6), is_held=h)
        yield f"300% far corner, pinched small, {how}", lambda s: zoomed(s, "3", (-3000, -3000)), lambda s, h=is_held: s.pinch(ramp(0.05, 8), is_held=h)
    yield "quick pinches in and out, no pause", zoomed, lambda s: [s.pinch(ramp(to, 4), gaps=(8,)) for to in (0.3, 3, 0.2, 5, 0.1)]
    yield "a pinch during the spring of the one before", zoomed, lambda s: (s.pinch(ramp(0.1, 4)), s.wait(60), s.pinch(ramp(6, 5)), s.wait(60), s.pinch(ramp(0.2, 5)))
    yield "a pinch during a glide", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.fling(-300, -200), s.wait(30), s.pinch(ramp(0.2, 10)))
    yield "a pinch during a glide into an edge", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.fling(600, 430), s.wait(60), s.pinch(ramp(0.1, 10)))
    yield "two fingers that move while they pinch", zoomed, lambda s: s.pinch(ramp(0.1, 20), moves=((14, 9), (-3, 12)))
    yield "two fingers that move far while they spread", zoomed, lambda s: s.pinch(ramp(4, 12), moves=((60, 40),))
    yield "a pinch ending in a fling", zoomed, lambda s: (s.pinch(ramp(0.6, 6)), s.fling(300, 220))
    for ms in (0, 10, 20, 30):
        yield f"a fling to the far edge {ms} ms after a pinch", zoomed, lambda s, ms=ms: (s.pinch(ramp(0.6, 6)), s.wait(ms), s.fling(-300, -220))
    yield "a pan within the frame of a pinch's end", zoomed, pan_in_the_frame
    yield "a pinch out ending in a fling", zoomed, lambda s: (s.pinch(ramp(0.15, 6)), s.fling(-380, -220))
    yield "uneven times", zoomed, lambda s: s.pinch(ramp(0.12, 18), gaps=UNEVEN)
    for where, place in CORNERS.items():
        yield f"the center of the pinch at the {where}", zoomed, lambda s, p=place: (s.point(*p), s.pinch(ramp(0.15, 8)), s.wait(80), s.pinch(ramp(7, 8)))
    yield "the pointer moves while pinching", zoomed, lambda s: s.pinch(ramp(0.2, 10), points=((100, 80), (500, 400), (24, 420), (620, 24)))
    yield "the view resized while a command is on its way", zoomed, lambda s: (s.key("f"), s.wait(60), s.key("r"), s.wait(60), s.key("2"), s.wait(40), s.key("r"))
    yield "the view resized after a pinch", zoomed, lambda s: (s.pinch(ramp(0.3, 6)), s.wait(30), s.key("r"), s.wait(200), s.pinch(ramp(3, 6)), s.key("r"))
    yield "the view resized while fingers pinch", zoomed, lambda s: (s.key("r"), s.pinch(ramp(0.1, 25), gaps=(20,)))
    yield "to Fit from the far corner", lambda s: zoomed(s, "3", (-3000, -3000)), lambda s: s.key("f")
    yield "tall content, to Fit from a corner", lambda s: (s.key("p"), s.settle(), zoomed(s, "3", (-3000, -3000))), lambda s: s.key("f")
    yield "tall content, to 50% from the near corner", lambda s: (s.key("p"), s.settle(), zoomed(s, "3", (3000, 3000))), lambda s: s.key("5")
    yield "tall content, pinched small from a corner", lambda s: (s.key("p"), s.settle(), zoomed(s, "3", (-3000, -3000))), lambda s: s.pinch(ramp(0.05, 8))
    yield "past the near edge, then pinched small", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.pan(3000, 3000, is_lifted=False), s.pan(-0.1, 0, steps=1, is_lifted=False), s.pan(1500, 1000, steps=6, is_lifted=False), s.pinch(ramp(0.1, 20)), s.lift())
    yield "past the near edge, lifted, pinched on its way back", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.fling(900, 650, steps=10), s.wait(30), s.pinch(ramp(0.1, 20)))
    for where, by in (("back", (160, 120)), ("on", (-160, -120))):
        yield f"scrolled {where} right after a pinch in", lambda s: None, lambda s, by=by: (s.pinch(ramp(3, 6)), s.pan(*by, steps=10))
        yield f"scrolled {where} right after a pinch out", zoomed, lambda s, by=by: (s.pinch(ramp(0.6, 8)), s.pan(*by, steps=10))
        yield f"scrolled {where} from before a pinch's end", zoomed, lambda s, by=by: (s.pinch(ramp(1.4, 8), moves=((by[0] / 20, by[1] / 20),)), s.pan(*by, steps=12))
        yield f"scrolled {where} while a command is on its way", zoomed, lambda s, by=by: (s.key("3"), s.wait(20), s.pan(*by, steps=14))
    yield "a command while a pinch springs back", zoomed, lambda s: (s.pinch(ramp(0.02, 8)), s.wait(20), s.key("2"), s.wait(40), s.key("f"))
    yield "a command within the frame of a pinch's end", zoomed, lambda s: (s.pinch(ramp(0.3, 4)), s.key("3"))
    yield "control and the wheel, out from a corner", lambda s: zoomed(s, "3", (-3000, -3000)), lambda s: s.wheel_zoom(-12)


def sequence(s, rng):
    """A few gestures one after another, as they fall."""
    def place():
        w, h = (448, 350) if s.is_small else (648, 450)
        x = rng.choice((BAND, w - BAND, w / 2, rng.uniform(BAND, w - BAND)))
        y = rng.choice((BAND, h - BAND, h / 2, rng.uniform(BAND, h - BAND)))
        return (x, y)

    def gaps():
        return [rng.uniform(60, 150) if rng.random() < 0.08 else rng.uniform(8, 25) for _ in range(7)]

    def pinch():
        if rng.random() < 0.6:
            s.point(*place())
        moves = [(rng.uniform(-30, 30), rng.uniform(-30, 30)) for _ in range(5)] if rng.random() < 0.3 else ()
        points = [place() for _ in range(3)] if rng.random() < 0.12 else ()
        to = math.exp(rng.uniform(math.log(0.06), math.log(12)))
        s.pinch(ramp(to, rng.choice((1, 2, 3, 5, 8, 14, 22))), gaps(), moves, points, rng.random() < 0.1)

    def pan():
        s.pan(rng.uniform(-500, 500), rng.uniform(-400, 400), rng.randint(4, 14), gaps(), rng.random() < 0.8)

    def fling():
        s.fling(rng.uniform(-600, 600), rng.uniform(-500, 500), rng.randint(3, 8))

    def command():
        s.key(rng.choice("fff1253"))

    def resize():
        s.key("r")

    def shape():
        s.key("p")

    def wheel():
        s.point(*place())
        s.wheel_zoom(rng.choice((-6, -2, -1, 1, 2, 6)))

    kinds = (pinch, pan, fling, command, resize, shape, wheel)
    for n in range(rng.randint(1, 4)):
        if n:
            s.wait(rng.choice((0, 0, rng.uniform(0, 60), rng.uniform(60, 250))))
        rng.choices(kinds, (10, 2, 3, 3, 1, 0.5, 0.7))[0]()
    s.lift()


def run(s, start, act):
    """Does one case and judges its frames: how many moved the content, and what was wrong, or none."""
    start(s)
    s.settle()
    k = len(s.frames) - 1
    s.did, s.is_pointed = [], False
    act(s)
    s.settle()
    frames = s.frames[max(k, 0):]
    wrong = next(judge(frames, is_pointed=s.is_pointed), None)
    return sum(a["content"] != b["content"] for a, b in zip(frames, frames[1:])), wrong and dict(wrong, did=s.did)


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("zoom.jump.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED zoom.jump: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)")
        return 0
    if not os.path.exists(BUNDLE):
        check("zoom.jump.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-zoom-", dir="/tmp")
    s = None
    try:
        s = Stand(work)
        if not s.window or not find(s.app.tree(), "zoom"):
            check("zoom.jump.ready", False, {"window": s.window})
            return len(failures)
        s.settle()
        first = {"the window's": off_its_opening(s.frames[0])}
        s.reset()
        # The input arrives: a pinch changes the scale and two fingers scroll.
        before = s.frames[-1]
        s.pinch(ramp(3, 6))
        s.settle()
        pinched = s.frames[-1]
        s.pan(-100, -100)
        s.settle()
        after = s.frames[-1]
        moved = [abs(after["content"][i] - pinched["content"][i]) for i in (0, 1)]
        check("zoom.jump.input", pinched["scale"] > 2 * before["scale"] and min(moved) > 50,
              {"scale": [before["scale"], pinched["scale"]], "scrolled": moved})
        if failures:
            return len(failures)
        for name, key, scale in (("another's, at 300%", "3", 3), ("another's, at Fit", "f", None)):
            s.key(key)
            s.settle()
            s.pan(-3000, -3000)
            s.settle()
            start = len(s.frames)
            s.key("o")
            s.settle()
            # A new view has carried out no command yet; the one before it has.
            opened = next((f for f in s.frames[start:] if not f["commands"]), None)
            first[name] = opened and off_its_opening(opened, scale)
        check("zoom.jump.the first frame is as it opens", all(off is not None and off <= EPS for off in first.values()), {"points off": first})
        # Every other check is of the frames there are. A way drawn in one frame, at its end, would
        # pass them all.
        ways = []
        for k in "3f2f3":
            s.settle()
            start = len(s.frames) - 1
            s.key(k)
            s.settle()
            ways.append(way(s.frames[start:]))
        many, most = sorted(w[0] for w in ways)[2], sorted(w[1] for w in ways)[2]
        check("zoom.jump.a way is drawn as it goes", many >= WAY_FRAMES and most <= WAY_SHARE,
              {"sizes drawn": [w[0] for w in ways], "most in one frame": [round(w[1], 2) for w in ways]})
        if not ONLY:
            for name, start, act in named():
                s.reset()
                many, wrong = run(s, start, act)
                check(f"zoom.jump.{name}", many and not wrong, wrong or {"frames": many})
        if SEQUENCES or ONLY:
            bad, still, drawn = [], [], 0
            s.reset()
            numbers = ONLY or range(SEQUENCES)
            for count, i in enumerate(numbers):
                rng = random.Random(f"{SEED}/{i}")
                # So that a sequence does not depend on all before it.
                if count % 5 == 0 or ONLY:
                    s.reset()
                many, wrong = run(s, lambda _: None, lambda s: sequence(s, rng))
                drawn += many
                # Nothing to do for a scroll of content that fits, or Fit in Fit; but not for many.
                if not many:
                    still.append(i)
                if wrong:
                    bad.append(i)
                    if len(bad) <= 6:
                        print("zoom.jump.random", json.dumps(dict(wrong, sequence=i)), flush=True)
                    s.reset()
            check("zoom.jump.random", not bad and len(still) <= len(numbers) / 3,
                  {"seed": SEED, "sequences": len(numbers), "frames": drawn, "wrong": len(bad), "which": bad[:40], "moved nothing": still})
        check("zoom.jump.app-alive", s.app.p.poll() is None and "panicked" not in open(s.app.err_path, errors="replace").read(), {})
    finally:
        if s:
            saved = os.path.join(KIT, "tests", "results", "zoom-jump")
            os.makedirs(saved, exist_ok=True)
            for path in (s.record, s.app.err_path, s.log_path):
                if os.path.exists(path):
                    shutil.copy(path, saved)
            s.stop()
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
