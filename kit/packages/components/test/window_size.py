#!/usr/bin/env python3
"""A window takes the size it is asked for, on sway and on our compositor (T410).

The size is asked through the inspect interface's `resize`, the one way a size is asked of a
window today (the agent canvas fits its window to each stage with it). Since the renderer update
of 2026-12-22 (T042) two things are checked:

- **A growth right after a shrink takes.** A floating window's compositor answers each new size
  with a configure of that size; a second size asked before that answer arrives must not be
  undone by it (the canvas lost every growth this way when two fits came within a few ms).
- **A size below the window's minimum is given the minimum, and says so.** On Linux a window is
  never smaller than the minimum it states (kit.minSize, else 420 by 400 lowered to the size it
  opens at; kit/docs/shell-surfaces.md): the answer gives the size the window got, and the app's
  log has one line naming both.

The app is the plain lists app (test/app/lists.tsx, built by behaviour.sh). Our compositor's
binary as for the painter's check (painter.py): KIT_COMPOSITOR, or target/compositor/
rouge-compositor; without one its half prints UNJUDGED, except on main, where a missing one is a
FAIL. Linux, in the shard's sway session:

    python3 packages/components/test/window_size.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "lists.mjs")
OPENS_AT = "1000x700"
SHRINK, GROW = (700, 500), (900, 640)
# Below the default minimum's height (400): the canvas's small stage, 480x240 and its margins.
SMALL, FLOORED = (528, 288), (528, 400)
TAKE_S = 2.0  # a size is taken in a few ms (2 to 17 measured); the rest is room for a loaded runner


def window(a):
    return a.inspect.call("layout")["window"]


def settles_at(a, want):
    """The window's size once it has held for a moment, or what it was at the end."""
    end = time.monotonic() + TAKE_S
    w = window(a)
    while time.monotonic() < end:
        w = window(a)
        if [round(x) for x in w] == list(want):
            time.sleep(0.2)
            return window(a)
        time.sleep(0.02)
    return w


def run(where, env):
    a = App(bundle=BUNDLE, size=OPENS_AT, n=0, painter="cpu", env=env, cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)

        # Two sizes asked back to back: the second arrives before the compositor's answer to the
        # first, which must not take the window back.
        a.inspect.call("resize", width=SHRINK[0], height=SHRINK[1])
        a.inspect.call("resize", width=GROW[0], height=GROW[1])
        got = settles_at(a, GROW)
        check(f"window-size.{where}.grow-after-shrink", [round(x) for x in got] == list(GROW),
              {"asked": [list(SHRINK), list(GROW)], "window": got})

        # Below the minimum: the minimum, in the answer, the window and the log.
        given = a.inspect.call("resize", width=SMALL[0], height=SMALL[1])
        got = settles_at(a, FLOORED)
        logged = [l.strip() for l in open(a.err_path, errors="replace") if "the window was asked to be" in l]
        check(f"window-size.{where}.minimum", [round(given["width"]), round(given["height"])] == list(FLOORED)
              and [round(x) for x in got] == list(FLOORED) and any(f"{SMALL[0]}x{SMALL[1]}" in l for l in logged),
              {"asked": list(SMALL), "given": given, "window": got, "log": logged[-1:] if logged else None})
    finally:
        a.stop()


def ours(work):
    name = "window-size"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt)
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1600x1000", "--scale", "1", "--renderer", "pixman",
                             "--socket", name, "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        if not wait_for(lambda: os.path.exists(os.path.join(rt, name + ".control")), 15):
            check("window-size.ours.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return
        run("ours", {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name})
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "window-size")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))


def main():
    run("sway", {})
    if os.access(COMPOSITOR, os.X_OK):
        work = tempfile.mkdtemp(prefix="window-size-")
        try:
            ours(work)
        finally:
            shutil.rmtree(work, ignore_errors=True)
    elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
        check("window-size.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (main)")
    else:
        print(f"UNJUDGED window-size.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; `ci painter` builds it)", flush=True)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
