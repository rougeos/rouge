#!/usr/bin/env python3
"""A window takes the size it is asked for, on sway and on our compositor (T410).

The size is asked through the inspect interface's `resize`, the one way a size is asked of a
window today (the agent canvas fits its window to each stage with it). Since the renderer update
of 2026-12-22 (T042):

- **A size below the window's minimum is given the minimum, and says so** (`minimum`). On Linux a
  window is never smaller than the minimum it states (kit.minSize, else 420 by 400 lowered to the
  size it opens at; kit/docs/shell-surfaces.md): the answer gives the size the window got, and
  the app's log has one line naming both.
- **A growth right after a shrink takes** (`grow-after-shrink`). A floating window's compositor
  answers each new size with a configure of that size; a second size asked before that answer
  arrives must not be undone by it (the canvas lost every growth this way when two fits came
  within a few ms). ROUNDS rounds; it proves the renderer's patch for it (kit/patches/rune/README.md,
  "a floating configure of a size the window has since left").
- **A size the compositor gives later is taken** (`later-size`, sway only: it is set with
  `swaymsg resize set`). Two sizes asked back to back, then, two seconds later, the compositor
  gives the window the first size it left: the window takes it. A window that set aside a
  configure as the late answer to a size it has left must not set aside one that comes long
  after (kit/patches/rune/README.md, "a floating configure of a size the window has since left").

- **A size of its own lasts when the keyboard leaves the window** (ours only: sway gives a window
  its size with every message). The press is on the desktop.
  - `room-held-once` (T980): the app makes its window wider than the room it was told as it opened.
    A message that gives no size does not hold the window to that room again
    (kit/patches/rune/README.md, "a room is held to once").
  - `own-after-person` (T983): a person resizes the window by its edge, then the app gives it
    another size. The person's size does not come back. The keyboard leaves more than a second
    after that: until then the renderer sets aside by itself a size the window has just left, and
    the check would not see the fault.

The app is the plain lists app (test/app/lists.tsx, built by behaviour.sh). Our compositor's
binary as for the painter's check (painter.py): KIT_COMPOSITOR, or target/compositor/
rouge-compositor; without one its half prints UNJUDGED, except on arm64 in the workflow, where a missing one is a
FAIL. Linux, in the shard's sway session:

    python3 packages/components/test/window_size.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, socket, subprocess, sys, tempfile, time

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
ROUNDS = 5
# Below the default minimum's height (400): the canvas's small stage, 480x240 and its margins.
SMALL, FLOORED = (528, 288), (528, 400)
# On our compositor's 1600x1000: wider than the room a window is told, 8 points less at each end.
WIDE = (1595, 700)
# The renderer sets aside a size the window left less than a second ago (STALE_ECHO_WINDOW).
LEFT_LONG_AGO_S = 1.2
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


def renderer_resize(conns, size):
    """The renderer's own `window.resize` on a connection opened beforehand: answered once the
    frame of the new size is shown (committed, so the compositor will answer it), and the next
    request follows within that answer's few ms (kit's own `resize` opens a connection and goes
    through the core per request, which can hide the race)."""
    s, f = conns
    s.sendall((json.dumps({"jsonrpc": "2.0", "id": 1, "method": "window.resize",
                           "params": {"width": size[0], "height": size[1]}}) + "\n").encode())
    return json.loads(f.readline())


def shrink_then_grow(a):
    """SHRINK and GROW asked back to back: the second arrives before the compositor's answer to
    the first."""
    conns = []
    for _ in range(2):
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.settimeout(10)
        s.connect(a.insp_path + ".renderer")
        conns.append((s, s.makefile("r")))
    try:
        renderer_resize(conns[0], SHRINK)
        renderer_resize(conns[1], GROW)
    finally:
        for s, f in conns:
            f.close()
            s.close()


def keyboard_leaves(a, ctl):
    """A press on the desktop, at a corner no window covers: the window has no keyboard, and has
    drawn what that changed. Its size then."""
    ask(ctl, {"cmd": "test_click", "x": 10, "y": 990})
    gone = wait_for(lambda: not any(w["focused"] for w in ask(ctl, {"cmd": "windows"})["windows"]), 3)
    a.inspect.idle(5)
    time.sleep(0.3)
    return gone, [round(x) for x in window(a)]


def own_sizes(a, ctl):
    """A size the app gives its window lasts when the keyboard leaves it."""
    given = a.inspect.call("resize", width=WIDE[0], height=WIDE[1])
    had = [round(x) for x in settles_at(a, WIDE)]
    gone, got = keyboard_leaves(a, ctl)
    check("window-size.ours.room-held-once", gone and had == got == list(WIDE),
          {"asked": list(WIDE), "given": given, "had": had, "no keyboard": gone, "then": got})

    a.inspect.call("resize", width=1000, height=700)
    settles_at(a, (1000, 700))
    w = ask(ctl, {"cmd": "windows"})["windows"][0]
    x, y = w["x"] + w["width"] + 3, w["y"] + 300
    ask(ctl, {"cmd": "test_click", "x": w["x"] + 500, "y": w["y"] + 300})
    ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + 40, "to_y": y})
    person = [round(x) for x in settles_at(a, (1040, 700))]
    a.inspect.call("resize", width=GROW[0], height=GROW[1])
    had = [round(x) for x in settles_at(a, GROW)]
    time.sleep(LEFT_LONG_AGO_S)
    gone, got = keyboard_leaves(a, ctl)
    check("window-size.ours.own-after-person", gone and person == [1040, 700] and had == got == list(GROW),
          {"by the person": person, "asked": list(GROW), "had": had, "no keyboard": gone, "then": got})
    a.inspect.call("resize", width=1000, height=700)
    settles_at(a, (1000, 700))


def run(where, env, ctl=None):
    a = App(bundle=BUNDLE, size=OPENS_AT, n=0, painter="cpu", env=env, cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)

        ends = []
        for _ in range(ROUNDS):
            shrink_then_grow(a)
            ends.append([round(x) for x in settles_at(a, GROW)])
            a.inspect.call("resize", width=1000, height=700)
            settles_at(a, (1000, 700))
        check(f"window-size.{where}.grow-after-shrink", all(e == list(GROW) for e in ends),
              {"asked": [list(SHRINK), list(GROW)], "rounds": ROUNDS, "ended": ends})

        if where == "sway":
            # The compositor's own size, two seconds after the window left it: taken.
            shrink_then_grow(a)
            settles_at(a, GROW)
            time.sleep(2)
            r = subprocess.run(["swaymsg", "resize", "set", "width", "1000", "px", "height", "700", "px"],
                               capture_output=True, text=True, timeout=10)
            got = settles_at(a, (1000, 700))
            check(f"window-size.{where}.later-size", r.returncode == 0 and [round(x) for x in got] == [1000, 700],
                  {"left": [1000, 700], "asked": [list(SHRINK), list(GROW)], "then": "swaymsg resize set 1000 700",
                   "swaymsg": (r.stdout + r.stderr).strip()[:200], "window": got})
            a.inspect.call("resize", width=1000, height=700)
            settles_at(a, (1000, 700))

        if ctl:
            own_sizes(a, ctl)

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
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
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
        run("ours", {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name}, os.path.join(rt, name + ".control"))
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
        check("window-size.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
    else:
        print(f"UNJUDGED window-size.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
