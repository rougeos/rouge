"""A drag of the window's bar right after a click the app is slow to answer (T444). Under our
compositor, headless with its test input, at scale 1: the components' app window with a stall box
(test/app/heldBar.tsx: its press makes the app work for 150 ms) opened without its title bar, so
that the window is shaped and its bar is the compositor's drag region (shape.py).

Each trial, alternating:

- `alone`: a drag in the bar's region, 40 right and 30 down, with nothing outstanding;
- `held`: a click on the stall box, then at once the same drag, so that the drag's press, its
  motion and its release reach the app's window while the app works on the click, and the
  renderer's input hold keeps them until it has answered.

- `held-bar.moves`: every drag, alone or held, moves the window by exactly (40, 30), and the
  window is still there a second later: the drag fed from the hold after the compositor's own
  move does not move it again.
- `held-bar.stall-clicked`: every held trial's click reached the stall box.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Each check prints PASS or FAIL with what it saw; the exit status is
the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
import shape  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "heldBar.mjs")
TRIALS = 3
BY = (40, 30)


def stalls(a):
    label = (find(a.tree(), "win-stalls") or {}).get("label") or ""
    return int(label[len("stalls="):]) if label.startswith("stalls=") else None


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("held-bar.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED held-bar: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-held-bar-", dir="/tmp")
    name = "kit-held-bar"
    comp, log, log_path, rt, ctl = shape.start(1, work, name)
    a = None
    trials = []
    try:
        a = App(bundle=BUNDLE, size=shape.APP_SIZE, n=60, painter="cpu", env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name},
                cwd=KIT, args=("--title-bar", "hidden"))
        a.wait_first_frame(30)
        a.wait_sockets()
        tree = shape.settled(a, ctl, "large") or a.tree()
        bar, holes = shape.expected(a, tree)
        at = shape.grab_point(bar, holes) if bar else None
        box = (find(tree, "win-stall") or {}).get("bounds")
        if not at or not box:
            check("held-bar.ready", False, {"bar": bar, "grab": at, "stall": box})
            return len(failures)
        for i in range(2 * TRIALS):
            held = i % 2 == 1
            a.inspect.idle(5)
            time.sleep(0.3)
            before = shape.the_window(ctl)
            clicked = stalls(a)
            if held:
                ask(ctl, {"cmd": "test_click", "x": before["x"] + box[0] + box[2] / 2, "y": before["y"] + box[1] + box[3] / 2})
            x, y = before["x"] + at[0], before["y"] + at[1]
            ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + BY[0], "to_y": y + BY[1]})
            wait_for(lambda: (lambda v: v if v and (v["x"], v["y"]) != (before["x"], before["y"]) else None)(shape.the_window(ctl)), 3)
            time.sleep(1.0)
            a.inspect.idle(5)
            after = shape.the_window(ctl)
            trials.append({"held": held, "moved": after and [after["x"] - before["x"], after["y"] - before["y"]],
                           "stall_clicked": held and stalls(a) == (clicked or 0) + 1})
    finally:
        if a:
            a.stop()
        shape.stop(comp, log, log_path, "held-bar-compositor.log")
        shutil.rmtree(work, ignore_errors=True)
    check("held-bar.moves", len(trials) == 2 * TRIALS and all(t["moved"] == list(BY) for t in trials), trials)
    check("held-bar.stall-clicked", all(t["stall_clicked"] for t in trials if t["held"]), trials)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
