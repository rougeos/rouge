#!/usr/bin/env python3
"""A flick goes as far when the app reads it late as when it reads it at once (T404).

Our apps launch the glide after a finger scroll from the speed of the last movements: each
movement's distance over the time since the one before (kit/docs/scrolling.md, "Launch"). On
macOS the times are the events' own. On Linux they were the moments the app read the events, so
an app busy drawing a frame read a flick's movements together, and the flick's glide changed
with the app's frames: shorter, longer, or none. With the compositor's own time for each scroll event, the app's reading
time no longer matters.

Under our compositor, headless with its test input, at scale 2: a long list (test/app/flick.tsx)
is flicked by finger movements sent through the control socket's `test_scroll`, each with its
own time (`time_us`, on the clock the compositor's own input times use). Each stroke is sent
three ways:

- `paced`: each movement sent at its time, as an idle app reads them;
- `frames`: the movements due in each 25 ms sent together at its end, as an app drawing a frame
  every 25 ms reads them;
- `burst`: the whole stroke sent at once after its lift, as an app stuck in one long frame
  reads it.

The list's travel, stroke and glide, is read from the inspect tree once the app is idle. Each
late reading must travel within TOLERANCE of the paced one. A paced flick must glide (go more
than GLIDES times its stroke), so that the comparison is not between two strokes without a glide,
and travel within EXPECTED_WITHIN of EXPECTED: what our scrolling gives these movements at their
own times under the compositor's default mapping (kit/docs/scrolling.md, "As a native Mac list":
the launch's average and the cubic glide, written out). A change to the compositor's default
mapping or to the glide moves it, and the numbers are changed with it, on purpose.

Then the same paced strokes with reduced motion asked for through inspect's `reduced_motion`, the
hook the renderer reads for the system's Reduce Motion (T469): each must travel within
EXPECTED_WITHIN of its paced travel with it off (`flick.NAME.reduced-motion`), since the glide
is the person's own gesture, not an animation we start (the owner, 2026-12-22). Nor does it stop
a glide under way when it comes on (`flick.flick.reduced-mid-glide`, T1724). And a scroll
asked by code, a glide of CODE_GLIDE_MS, must still jump under it (`flick.code-scroll.jumps`),
where with it off it is still under way after CODE_LOOK_MS (`flick.code-scroll.glides`, which
shows that the check can tell).

The strokes are made up, in the shapes of a person's flicks on a laptop's touchpad as the input
library reports them: movements about every 8 ms, in the library's units (about 10.5 a millimeter).

    python3 packages/components/test/flick.py              # after building test/app/flick.tsx
    python3 packages/components/test/flick.py --table      # also print each reading

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow, where a missing
one is a FAIL. Each check prints PASS or FAIL with what it saw; the exit status is the number of
failures."""
import os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "flick.mjs")
SCALE = 2
OUTPUT = (900, 700)  # points
APP_SIZE = "600x600"
LIST, CONTENT = "flick-scroll", "flick-content"
# Strokes: (name, [(ms, amount), ...], the lift's ms). Made up, in the shapes of recorded ones.
STROKES = [
    # A short hard flick: four movements, the fingers still speeding up as they lift.
    ("flick-short", [(0, 40), (8, 48), (16, 56), (24, 60)], 31),
    # A flick of six movements that eases off before the lift.
    ("flick", [(0, 30), (8, 38), (16, 44), (24, 46), (32, 46), (40, 40)], 47),
    # A medium stroke.
    ("medium", [(8 * i, a) for i, a in enumerate([10, 12, 14, 16, 18, 20, 22, 22, 22, 20, 18, 16])], 96),
]
# Each stroke's travel, stroke and glide, in points (T404: the renderer's launch and glide at the
# pin of 2026-12-22, under the compositor's default mapping, T404's curve: gain 1, v_half 130,
# top 2.5, v_grow 5000; measured in kit run 51052829267. Under the linear mapping before it they
# were 2,099, 1,650 and 679).
EXPECTED = {"flick-short": 4570.0, "flick": 3178.0, "medium": 843.0}
EXPECTED_WITHIN = 0.03
FRAME_MS = 25
TOLERANCE = 0.10  # of the paced travel
GLIDES = 1.5
TABLE = "--table" in sys.argv
CODE_STEP, CODE_GLIDE_MS, CODE_LOOK_MS = 3000.0, 600, 120


def start(work, name, renderer="pixman"):
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", f"{OUTPUT[0] * SCALE}x{OUTPUT[1] * SCALE}", "--scale", str(SCALE),
         "--renderer", renderer, "--socket", name, "--control", "--no-shell-folders"],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    if not wait_for(lambda: os.path.exists(ctl), 15):
        raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-2000:])
    return comp, log, log_path, rt, ctl


def stop(comp, log, log_path):
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
    log.close()
    saved = os.path.join(KIT, "tests", "results", "flick")
    os.makedirs(saved, exist_ok=True)
    shutil.copy(log_path, os.path.join(saved, "compositor.log"))


def the_window(ctl):
    ws = [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
    return ws[0] if len(ws) == 1 else None


def top(a):
    """The content's top in window points, once the app is idle (its glide over)."""
    a.inspect.idle(8)
    n = find(a.tree(), CONTENT)
    return n["bounds"][1] if n and n.get("bounds") else None


def content_top_now(a):
    """The content's top in window points as drawn now, without waiting for the app to be idle."""
    n = find(a.tree(), CONTENT)
    return n["bounds"][1] if n and n.get("bounds") else None


def code_scroll(a, lst_top):
    """A scroll asked by code, CODE_STEP points down as a glide of CODE_GLIDE_MS: where the list is
    CODE_LOOK_MS after it was asked, and where it rests; both as the distance left to go."""
    a.inspect.idle(8)
    top0 = content_top_now(a)
    offset = lst_top - top0
    target = offset + CODE_STEP
    a.inspect.call("scroll", id=LIST, y=target, glide=CODE_GLIDE_MS)
    time.sleep(CODE_LOOK_MS / 1000)
    soon = lst_top - content_top_now(a)
    a.inspect.idle(8)
    end = lst_top - content_top_now(a)
    return {"asked": round(target, 1), "after_ms": CODE_LOOK_MS, "left_then": round(target - soon, 1), "left_at_rest": round(target - end, 1)}


def now_us():
    # The compositor's own input times are CLOCK_MONOTONIC (smithay's InputTime::now), as is
    # Python's monotonic clock on Linux: one clock for the pointer's moves and the scrolls.
    return int(time.monotonic() * 1e6)


def send(ctl, dy, at_us):
    r = ask(ctl, {"cmd": "test_scroll", "source": "finger", "dy": float(dy), "time_us": at_us})
    if not r.get("ok"):
        raise RuntimeError(f"test_scroll: {r}")


def replay(ctl, moves, lift, how):
    """Sends one stroke, `how` it would be read, each movement with its own time."""
    events = moves + [(lift, 0)]
    t0 = time.monotonic() + 0.05
    base = int(t0 * 1e6)
    if how == "paced":
        for ms, dy in events:
            time.sleep(max(0.0, t0 + ms / 1000 - time.monotonic()))
            send(ctl, dy, base + ms * 1000)
        return
    # Read late: each batch is sent at the end of the frame its events fall in (`frames`), or
    # everything after the lift (`burst`).
    batches = {}
    for ms, dy in events:
        due = lift if how == "burst" else (ms // FRAME_MS + 1) * FRAME_MS
        batches.setdefault(max(due, ms), []).append((ms, dy))
    for due in sorted(batches):
        time.sleep(max(0.0, t0 + due / 1000 - time.monotonic()))
        for ms, dy in batches[due]:
            send(ctl, dy, base + ms * 1000)


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("flick.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED flick: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    if not os.path.exists(BUNDLE):
        check("flick.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-flick-", dir="/tmp")
    comp, log, log_path, rt, ctl = start(work, "flick")
    a = None
    try:
        a = App(bundle=BUNDLE, size=APP_SIZE, n=0, painter="cpu", env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "flick"}, cwd=KIT)
        a.wait_first_frame(30)
        a.wait_sockets()
        w = wait_for(lambda: the_window(ctl), 10)
        lst = find(a.tree(), LIST)
        if not w or not lst:
            check("flick.ready", False, {"window": w, "list": bool(lst)})
            return len(failures)
        # The compositor's mapping at its default: the movements as sent (scroll.rs, Feel).
        ask(ctl, {"cmd": "set_scrolling", "gain": "default"})
        feel = ask(ctl, {"cmd": "scrolling"})
        x, y, lw, lh = lst["bounds"]
        cx, cy = w["x"] + x + lw / 2, w["y"] + y + lh / 2
        ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy + 1})
        ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy})
        time.sleep(0.3)
        paced_off = {}
        for name, moves, lift in STROKES:
            stroke = sum(dy for _, dy in moves)
            went = {}
            for how in ("paced", "frames", "burst"):
                # A pointer move first, as a person's hand gives before a scroll.
                ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy + 1})
                ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy})
                time.sleep(0.2)
                before = top(a)
                replay(ctl, moves, lift, how)
                time.sleep(0.3)
                after = top(a)
                went[how] = None if before is None or after is None else before - after
                if TABLE:
                    print(f"  {name:12s} {how:7s} stroke {stroke:6.1f} travel {went[how]}")
            paced = went["paced"]
            paced_off[name] = paced
            check(f"flick.{name}.paced-glides", paced is not None and paced > GLIDES * stroke,
                  {"stroke": stroke, "travel": paced and round(paced, 1), "feel": feel.get("scrolling")})
            check(f"flick.{name}.paced-travel", paced is not None and abs(paced / EXPECTED[name] - 1) <= EXPECTED_WITHIN,
                  {"travel": paced and round(paced, 1), "expected": EXPECTED[name], "within": EXPECTED_WITHIN})
            for how in ("frames", "burst"):
                late = went[how]
                ok = paced and late is not None and abs(late / paced - 1) <= TOLERANCE
                check(f"flick.{name}.{how}", bool(ok),
                      {"paced": paced and round(paced, 1), how: late and round(late, 1),
                       "ratio": paced and late is not None and round(late / paced, 3), "stroke": stroke})
        # Reduce Motion (T469): the owner, 2026-12-22: "Glide as usual: the glide is the person's
        # own gesture, not an animation we start".
        lst_top = lst["bounds"][1]
        off = code_scroll(a, lst_top)
        check("flick.code-scroll.glides", off["left_then"] > 1 and abs(off["left_at_rest"]) <= 1, off)
        a.inspect.call("reduced_motion", on=True)
        try:
            for name, moves, lift in STROKES:
                ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy + 1})
                ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy})
                time.sleep(0.2)
                before = top(a)
                replay(ctl, moves, lift, "paced")
                time.sleep(0.3)
                after = top(a)
                went = None if before is None or after is None else before - after
                base = paced_off.get(name)
                if TABLE:
                    print(f"  {name:12s} reduced travel {went} (off: {base})")
                check(f"flick.{name}.reduced-motion", bool(base) and went is not None and abs(went / base - 1) <= EXPECTED_WITHIN,
                      {"travel": went and round(went, 1), "off": base and round(base, 1), "within": EXPECTED_WITHIN,
                       "stroke": sum(dy for _, dy in moves)})
            # The setting comes on while a glide is under way: the person's gesture goes on.
            a.inspect.call("reduced_motion", on=False)
            name, moves, lift = STROKES[1]
            ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy + 1})
            ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy})
            time.sleep(0.2)
            before = top(a)
            replay(ctl, moves, lift, "paced")
            time.sleep(0.1)
            then = content_top_now(a)
            a.inspect.call("reduced_motion", on=True)
            time.sleep(0.3)
            after = top(a)
            base = paced_off.get(name)
            went = None if before is None or after is None else before - after
            at_switch = None if before is None or then is None else before - then
            check(f"flick.{name}.reduced-mid-glide",
                  bool(base) and went is not None and at_switch is not None and at_switch < 0.9 * base and abs(went / base - 1) <= EXPECTED_WITHIN,
                  {"travel": went and round(went, 1), "at_switch": at_switch and round(at_switch, 1), "off": base and round(base, 1)})
            on = code_scroll(a, lst_top)
            check("flick.code-scroll.jumps", abs(on["left_then"]) <= 1 and abs(on["left_at_rest"]) <= 1, on)
        finally:
            a.inspect.call("reduced_motion", on=None)
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path)
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
