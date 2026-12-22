#!/usr/bin/env python3
"""A finger scroll moves an app's list by what the compositor sent, in points (T369).

A Wayland scroll from fingers (`wl_pointer.axis`, source finger or continuous) is in surface
points, the protocol's unit, which other toolkits take one for one; our compositor decides how far
a finger's travel goes (D200) and the app adds nothing. Under our compositor, headless with its
test input, at scale 1 and 2: the plain list of test/app/lists.tsx is scrolled by finger amounts
sent through the control socket's `test_scroll`, with the compositor's mapping set linear (slowly, the fingers resting before they lift,
so that no glide follows), and the list's rows must have moved by exactly the sum sent. A wheel
click is sent too, and the distance it moves the list is checked against today's (the renderer's
Linux line, 120 points), so that a change to the finger's path cannot move the wheel's unseen.

The scroll's place is read from the app's inspect tree (a row's bounds) once the window is idle.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow, where a missing
one is a FAIL. Linux:

    python3 packages/components/test/scroll_points.py     # after building test/app/lists.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "lists.mjs")
OUTPUT = (1200, 600)  # points
APP_SIZE = "1100x500"
LIST = "plain-scroll"
# The plain list's rows, read for its place.
ROW_PREFIX = "plain-i"
# The finger's scroll: MOVES events of STEP points each, MOVE_MS apart, then the fingers rest
# REST_MS before they lift: a lift after a rest starts no glide (kit/docs/scrolling.md, "When a
# lift glides"), so the list stays where the fingers left it.
STEP, MOVES, MOVE_MS, REST_MS = 6.0, 8, 40, 350
# A wheel click as the input library reports it: 15 (degrees) and one click in 120ths.
WHEEL_AMOUNT, WHEEL_V120 = 15.0, 120.0
# What one wheel click moves a list on Linux today: the renderer's line (kit/docs/scrolling.md,
# "Mouse wheel on macOS"; 120 points a line elsewhere, eased).
WHEEL_POINTS = 120.0
TOLERANCE = 0.5  # points


def start(scale, work, name):
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", f"{OUTPUT[0] * scale}x{OUTPUT[1] * scale}", "--scale", str(scale),
         "--renderer", "pixman", "--socket", name, "--control", "--no-shell-folders"],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    if not wait_for(lambda: os.path.exists(ctl), 15):
        raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-2000:])
    return comp, log, log_path, rt, ctl


def stop(comp, log, log_path, saved_as):
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
    log.close()
    saved = os.path.join(KIT, "tests", "results", "scroll-points")
    os.makedirs(saved, exist_ok=True)
    shutil.copy(log_path, os.path.join(saved, saved_as))


def the_window(ctl):
    ws = [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
    return ws[0] if len(ws) == 1 else None


def rows(a):
    """The plain list's rows in the app's inspect tree, by id: their top in window points."""
    a.inspect.idle(5)
    out = {}

    def walk(n):
        if (n.get("id") or "").startswith(ROW_PREFIX) and n.get("bounds"):
            out[n["id"]] = n["bounds"][1]
        for c in n.get("children", []):
            walk(c)
    walk(a.tree())
    return out


def moved(before, after):
    """How far the list scrolled between two readings: the rows found in both, by how much they
    went up (the median; they all move together). None when no row is in both."""
    d = sorted(before[k] - after[k] for k in before.keys() & after.keys())
    return d[len(d) // 2] if d else None


def scroll(ctl, source, dy, v120=None):
    req = {"cmd": "test_scroll", "source": source, "dy": dy}
    if v120 is not None:
        req["v120_y"] = v120
    r = ask(ctl, req)
    if not r.get("ok"):
        raise RuntimeError(f"test_scroll: {r}")


def run(scale, work):
    comp, log, log_path, rt, ctl = start(scale, work, f"scroll-points-{scale}")
    a = None
    try:
        a = App(bundle=BUNDLE, size=APP_SIZE, n=0, painter="cpu", env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": f"scroll-points-{scale}"}, cwd=KIT)
        a.wait_first_frame(30)
        a.wait_sockets()
        w = wait_for(lambda: the_window(ctl), 10)
        lst = find(a.tree(), LIST)
        if not w or not lst:
            check(f"scroll.points.{scale}x.ready", False, {"window": w, "list": bool(lst)})
            return
        # The compositor's mapping set linear, the units sent as points (its default, T404's curve,
        # scales a finger's movements by their speed): this check is about the app adding nothing.
        r = ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
        if not r.get("ok"):
            raise RuntimeError(f"set_scrolling: {r}")
        x, y, lw, lh = lst["bounds"]
        ask(ctl, {"cmd": "test_motion", "x": w["x"] + x + lw / 2, "y": w["y"] + y + lh / 2 + 1})
        ask(ctl, {"cmd": "test_motion", "x": w["x"] + x + lw / 2, "y": w["y"] + y + lh / 2})
        time.sleep(0.3)
        start_at = rows(a)

        # The finger: MOVES amounts of STEP, then a rest, then the stop.
        for _ in range(MOVES):
            scroll(ctl, "finger", STEP)
            time.sleep(MOVE_MS / 1000)
        time.sleep(REST_MS / 1000)
        scroll(ctl, "finger", 0.0)
        time.sleep(0.5)
        after_finger = rows(a)
        sent = STEP * MOVES
        went = moved(start_at, after_finger)
        check(f"scroll.points.{scale}x.finger", went is not None and abs(went - sent) <= TOLERANCE,
              {"sent": sent, "moved": went and round(went, 2), "ratio": went and round(went / sent, 2), "scale": scale, "rows": len(start_at)})

        # A wheel click: what it moves today, unchanged by the finger's path.
        scroll(ctl, "wheel", WHEEL_AMOUNT, WHEEL_V120)
        time.sleep(0.8)
        wheel = moved(after_finger, rows(a))
        check(f"scroll.points.{scale}x.wheel", wheel is not None and abs(wheel - WHEEL_POINTS) <= TOLERANCE,
              {"click": wheel and round(wheel, 2), "expected": WHEEL_POINTS, "scale": scale})
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"compositor-{scale}.log")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("scroll.points.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED scroll-points: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    if not os.path.exists(BUNDLE):
        check("scroll.points.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-scroll-points-", dir="/tmp")
    try:
        for scale in (1, 2):
            run(scale, work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
