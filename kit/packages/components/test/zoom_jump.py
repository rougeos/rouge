#!/usr/bin/env python3
"""At no drawn frame is more of a zoom view's content out of the view than its edges allow (T1118).

Under our compositor, headless with its test input, the fingers of test/app/zoomJump.tsx pinch,
scroll, fling and rest, and keys ask for zooms, make the view smaller and give the content another
shape; the frame recorder (KIT_SCROLL_RECORD) says where every drawn frame has the content. Along
each axis, in every frame:

- content no longer than the view is within it, one longer leaves no gap inside an edge. What is
  out by more than that only gets smaller, but for what the fingers themselves scroll past an edge,
  which is never more than the rubber band;
- content that fits is centered, or nearer the center than in the frame before;
- at rest it is where the rule puts it.

Named cases, then random sequences from a fixed seed: `ZOOM_SEED`, `ZOOM_SEQUENCES` (how many),
`ZOOM_ONLY` (the numbers of those to run alone, commas). A failed sequence prints what it did.
Without the compositor's binary an UNJUDGED line, as the other checks under it (pinch.py).

    python3 packages/components/test/zoom_jump.py            # after building test/app/zoomJump.tsx"""
import json, math, os, random, shutil, signal, subprocess, sys, tempfile, time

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
SEQUENCES = int(os.environ.get("ZOOM_SEQUENCES", "200"))
ONLY = [int(n) for n in os.environ.get("ZOOM_ONLY", "").split(",") if n]
# Points: what a whole pixel and f32 rounding leave; the rubber band of a scroll area at most.
EPS = 1.5
BAND = 140.0
# How long no frame is drawn when everything stands.
STILL_S = 0.3
KEYS = {"f": 33, "1": 2, "2": 3, "5": 6, "3": 4, "r": 19, "p": 25}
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
        # What was done since the last `begin`, for the report of a failure.
        self.did = []
        self.is_small = self.is_tall = False
        self.at = (324.0, 225.0)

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
            if r["k"] == "zoom":
                new.append(r["view"])
        self.frames += new
        return new

    def settle(self):
        """Until nothing is drawn any more."""
        until, quiet = time.monotonic() + 4, time.monotonic() + STILL_S
        while time.monotonic() < min(until, quiet):
            time.sleep(0.02)
            if self.read():
                quiet = time.monotonic() + STILL_S

    def send(self, cmd, **more):
        r = ask(self.ctl, dict({"cmd": cmd}, **more))
        if not r.get("ok"):
            raise RuntimeError(f"{cmd} {more}: {r}")

    def point(self, x, y):
        self.at = (x, y)
        self.did.append(f"point {x:.0f},{y:.0f}")
        self.send("test_motion", x=self.window["x"] + x, y=self.window["y"] + y)

    def key(self, k):
        self.did.append(f"key {k}")
        self.is_small ^= k == "r"
        self.is_tall ^= k == "p"
        for state in ("press", "release"):
            self.send("test_key", code=KEYS[k], state=state)

    def scroll(self, dx, dy):
        self.send("test_scroll", source="finger", dx=float(dx), dy=float(dy), time_us=int(time.monotonic() * 1e6))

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

    def pinch(self, scales, gaps=(10,), moves=(), points=(), is_held=False):
        """`scales` since the begin, one a change, after `gaps` ms each. `moves`: what two fingers
        scroll with each change; `points`: where the pointer goes with it; `is_held`: the app draws
        no frame from before the begin to after the end."""
        self.did.append(f"pinch to {scales[-1]:.3g} in {len(scales)}, gaps {[round(g) for g in gaps]}"
                        + (", moving" if moves else "") + (", pointer moving" if points else "") + (", within one frame" if is_held else ""))
        pids = family(self.app.p.pid) if is_held else []
        for pid in pids:
            os.kill(pid, signal.SIGSTOP)
        try:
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
            if is_held:
                time.sleep(0.05)
        finally:
            for pid in pids:
                os.kill(pid, signal.SIGCONT)

    def wheel_zoom(self, clicks):
        self.did.append(f"control wheel {clicks}")
        self.send("test_key", code=CONTROL_KEY, state="press")
        for _ in range(abs(clicks)):
            self.send("test_scroll", source="wheel", v120_y=120.0 if clicks > 0 else -120.0, time_us=int(time.monotonic() * 1e6))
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


def band(frame):
    """How far past an edge the view's own place is, which two fingers that do not pinch scrolled
    there: on its way there, content may show as much."""
    if frame["pinched"]:
        return [0.0, 0.0]
    c, v = frame["content"], frame["view"]
    natural = (900, 1200) if c[3] > c[2] else (1440, 960)
    out = [0.0, 0.0]
    for i in (0, 1):
        size, at, port = natural[i] * frame["scale"], frame["at"][i], v[2 + i]
        if size > port + 0.5:
            out[i] = max(at, port - at - size, 0.0)
    return out


def judge(frames, is_at_rest=True):
    """The first frame that breaks the rule, or none; `frames[0]` is one at rest."""
    was = None
    for n, frame in enumerate(frames):
        if frame["view"] is None or frame["content"][2] <= 0:
            continue
        out, off, at = measure(frame)
        for i in (0, 1):
            said = None
            if was:
                was_frame, was_out, was_off, _ = was
                # What the fingers, or the glide after them, scrolled in this frame.
                is_theirs = frame["source"] in ("Direct", "Momentum")
                went = abs(frame["offset"][i] - was_frame["offset"][i]) if is_theirs else 0.0
                if out[i] > max(was_out[i] + went, band(frame)[i]) + EPS:
                    said = "more out"
                elif out[i] > max(BAND, was_out[i]) + EPS:
                    said = "past the rubber band"
                elif off[i] is not None and was_off[i] is not None and off[i] > was_off[i] + went + EPS:
                    said = "away from the center"
            if said:
                return {"why": said, "frame": n, "of": len(frames), "axis": "xy"[i], "out": round(out[i], 1), "before": round(was[1][i], 1),
                        "at": [round(v, 1) for v in at], "size": [round(v) for v in frame["content"][2:]], "view": [round(v) for v in frame["view"][2:]],
                        "offset": [round(v) for v in frame["offset"]], "fix": [round(v) for v in frame["fix"]], "pinched": frame["pinched"], "source": frame["source"]}
        was = (frame, out, off, at)
    if is_at_rest and was:
        _, out, off, at = was
        if max(out) > EPS or any(o is not None and o > EPS for o in off):
            return {"why": "at rest", "out": [round(v, 1) for v in out], "off center": [o and round(o, 1) for o in off], "at": [round(v, 1) for v in at]}
    return None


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


CORNERS = {"near corner": (3, 3), "far corner": (645, 447), "right edge": (645, 225), "bottom edge": (324, 447)}
# As a trackpad sends them: uneven, with gaps.
UNEVEN = (8, 25, 11, 70, 9, 9, 16, 120, 8)


def named():
    """(name, how it starts, what is done)."""
    for how, is_held in (("drawn as it goes", False), ("within one frame", True)):
        for label, to in (("to about Fit", 0.22), ("to small", 0.08), ("to 75%", 0.375)):
            yield f"200% scrolled, pinched {label}, {how}", zoomed, lambda s, to=to, h=is_held: s.pinch(ramp(to, 6), is_held=h)
        yield f"300% far corner, pinched small, {how}", lambda s: zoomed(s, "3", (-3000, -3000)), lambda s, h=is_held: s.pinch(ramp(0.05, 8), is_held=h)
    yield "quick pinches in and out, no pause", zoomed, lambda s: [s.pinch(ramp(to, 4), gaps=(8,)) for to in (0.3, 3, 0.2, 5, 0.1)]
    yield "a pinch during the spring of the one before", zoomed, lambda s: (s.pinch(ramp(0.1, 4)), s.wait(60), s.pinch(ramp(6, 5)), s.wait(60), s.pinch(ramp(0.2, 5)))
    yield "a pinch during a glide", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.fling(-900, -600), s.wait(30), s.pinch(ramp(0.2, 10)))
    yield "a pinch during a glide into an edge", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.fling(2500, 1800), s.wait(60), s.pinch(ramp(0.1, 10)))
    yield "two fingers that move while they pinch", zoomed, lambda s: s.pinch(ramp(0.1, 20), moves=((14, 9), (-3, 12)))
    yield "two fingers that move far while they spread", zoomed, lambda s: s.pinch(ramp(4, 12), moves=((60, 40),))
    yield "a pinch ending in a fling", zoomed, lambda s: (s.pinch(ramp(0.6, 6)), s.fling(1200, 900))
    yield "a pinch out ending in a fling", zoomed, lambda s: (s.pinch(ramp(0.15, 6)), s.fling(-1500, -900))
    yield "uneven times", zoomed, lambda s: s.pinch(ramp(0.12, 18), gaps=UNEVEN)
    for where, place in CORNERS.items():
        yield f"the center of the pinch at the {where}", zoomed, lambda s, p=place: (s.point(*p), s.pinch(ramp(0.15, 8)), s.wait(80), s.pinch(ramp(7, 8)))
    yield "the pointer moves while pinching", zoomed, lambda s: s.pinch(ramp(0.2, 10), points=((100, 80), (500, 400), (20, 440), (640, 10)))
    yield "the view resized while a command is on its way", zoomed, lambda s: (s.key("f"), s.wait(60), s.key("r"), s.wait(60), s.key("2"), s.wait(40), s.key("r"))
    yield "the view resized after a pinch", zoomed, lambda s: (s.pinch(ramp(0.3, 6)), s.wait(30), s.key("r"), s.wait(200), s.pinch(ramp(3, 6)), s.key("r"))
    yield "the view resized while fingers pinch", zoomed, lambda s: (s.key("r"), s.pinch(ramp(0.1, 25), gaps=(20,)))
    yield "to Fit from the far corner", lambda s: zoomed(s, "3", (-3000, -3000)), lambda s: s.key("f")
    yield "tall content, to Fit from a corner", lambda s: (s.key("p"), s.settle(), zoomed(s, "3", (-3000, -3000))), lambda s: s.key("f")
    yield "tall content, to 50% from the near corner", lambda s: (s.key("p"), s.settle(), zoomed(s, "3", (3000, 3000))), lambda s: s.key("5")
    yield "tall content, pinched small from a corner", lambda s: (s.key("p"), s.settle(), zoomed(s, "3", (-3000, -3000))), lambda s: s.pinch(ramp(0.05, 8))
    yield "past the near edge, then pinched small", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.pan(3000, 3000, is_lifted=False), s.pan(-0.1, 0, steps=1, is_lifted=False), s.pan(1500, 1000, steps=6, is_lifted=False), s.pinch(ramp(0.1, 20)), s.lift())
    yield "past the near edge, lifted, pinched on its way back", lambda s: zoomed(s, pan=(0, 0)), lambda s: (s.fling(2500, 1800, steps=10), s.wait(30), s.pinch(ramp(0.1, 20)))
    yield "scrolled on right after a pinch", zoomed, lambda s: (s.pinch(ramp(0.4, 8)), s.pan(400, 300, steps=10))
    yield "a command while a pinch springs back", zoomed, lambda s: (s.pinch(ramp(0.02, 8)), s.wait(20), s.key("2"), s.wait(40), s.key("f"))
    yield "a command within the frame of a pinch's end", zoomed, lambda s: (s.pinch(ramp(0.3, 4)), s.key("3"))
    yield "control and the wheel, out from a corner", lambda s: zoomed(s, "3", (-3000, -3000)), lambda s: s.wheel_zoom(-12)


def sequence(s, rng):
    """A few gestures one after another, as they fall."""
    def place():
        x = rng.choice((3, 645, 324, rng.uniform(3, 645)))
        y = rng.choice((3, 447, 225, rng.uniform(3, 447)))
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
        s.pan(rng.uniform(-900, 900), rng.uniform(-700, 700), rng.randint(1, 10), gaps(), rng.random() < 0.8)

    def fling():
        s.fling(rng.uniform(-2500, 2500), rng.uniform(-2000, 2000), rng.randint(2, 8))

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


def run(s, name, start, act):
    """Does one case and judges its frames; the detail of what was wrong, or none."""
    start(s)
    s.settle()
    k = len(s.frames) - 1
    s.did = []
    act(s)
    s.settle()
    frames = s.frames[max(k, 0):]
    if len(frames) < 2:
        return {"why": "nothing drawn", "did": s.did}
    wrong = judge(frames)
    return wrong and dict(wrong, did=s.did)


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
        s.reset()
        # The input arrives: a pinch changes the scale and two fingers scroll.
        before = s.frames[-1]
        s.pinch(ramp(3, 6))
        s.pan(-100, -100)
        s.settle()
        after = s.frames[-1]
        check("zoom.jump.input", after["scale"] > 2 * before["scale"] and max(after["offset"]) > 50,
              {"scale": [before["scale"], after["scale"]], "offset": after["offset"]})
        if not ONLY:
            for name, start, act in named():
                s.reset()
                wrong = run(s, name, start, act)
                check(f"zoom.jump.{name}", not wrong, wrong or {})
        if SEQUENCES or ONLY:
            bad = []
            s.reset()
            numbers = ONLY or range(SEQUENCES)
            for count, i in enumerate(numbers):
                rng = random.Random(f"{SEED}/{i}")
                # So that a sequence does not depend on all before it.
                if count % 5 == 0 or ONLY:
                    s.reset()
                wrong = run(s, i, lambda _: None, lambda s: sequence(s, rng))
                if wrong:
                    bad.append(i)
                    if len(bad) <= 6:
                        print("zoom.jump.random", json.dumps(dict(wrong, sequence=i)), flush=True)
                    s.reset()
            check("zoom.jump.random", not bad, {"seed": SEED, "sequences": len(numbers), "wrong": len(bad), "which": bad[:40]})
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
