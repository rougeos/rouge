"""Shell surfaces (T242, docs/shell-surfaces.md) under the headless session's compositor (sway,
which offers layer surfaces to every client): an app with no window draws a surface attached to the
display, and an ordinary window sits among them. Each surface runs in its own process (one per
process for now), from test/app/shell.tsx:

- a background under a window: the display shows it where the window is not, the window where it is;
- a top bar that reserves its height: a tiled window starts below it, and when the bar's layout
  makes it taller, the window moves down with it;
- a surface over everything with pointer="none": a press on it reaches the window under it;
- a panel with keyboard="whileShown": typed keys go to it, and once it is unmounted they go to the
  window again;
- the window's app id (KIT_APP_ID) read back from the compositor;
- the inspect interface's `tree` of a shell app: a surface with its name, level and size;
- the desktop's background (apps/shell-background), started as it ships, from its own declaration:
  shown, the size of the display, its wallpaper's colors at two corners, and a window over it.

Linux, in the headless session:

    python3 packages/components/test/shell.py     # after building test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, centre, find, pointer, window_rect  # noqa: E402
from behaviour import check, failures, typed  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "shell.mjs")
BACKGROUND = os.path.join(KIT, "apps", "shell-background")
APP_ID = "io.rouge.ShellTestWindow"


def sway(*args):
    return subprocess.run(["swaymsg", *args], capture_output=True, text=True, timeout=5).stdout


def output_size():
    o = json.loads(sway("-t", "get_outputs", "-r"))[0]
    return o["rect"]["width"], o["rect"]["height"]


def pixels(rect=None):
    """The display as the compositor shows it (grim, PPM), as (width, height, bytes)."""
    path = os.path.join(RUN, "shell.ppm")
    cmd = ["grim", "-t", "ppm"] + (["-g", "%d,%d %dx%d" % rect] if rect else []) + [path]
    subprocess.run(cmd, check=True, timeout=10)
    data = open(path, "rb").read()
    # P6\n W H\n 255\n, then RGB.
    parts = data.split(b"\n", 3)
    w, h = map(int, parts[1].split())
    return w, h, parts[3]


def colour_at(x, y):
    w, h, px = pixels((x, y, 1, 1))
    return tuple(px[0:3])


def near(c, want, tol=24):
    return all(abs(a - b) <= tol for a, b in zip(c, want))


def window(env=None):
    a = App(bundle=BUNDLE, size="400x300", painter="cpu", n=0,
            env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": APP_ID, **(env or {})})
    a.wait_first_frame(60)
    a.wait_sockets()
    return a


def shell(mode, n, env=None):
    a = App(bundle=BUNDLE, painter="shipped", n=n, env={"SHELL_TEST_MODE": mode, "KIT_SHELL": "1", "KIT_SHELL_TRACE": "1", **(env or {})})
    a.wait_sockets(30)
    return a


def shown_surface(a, timeout=30):
    """The shell app's first surface as the inspect interface gives it, waited for (bounded) until it
    says `shown`: its first frame is on screen. Read once after that, with no sleep: a read that is
    still wrong then is a failure."""
    end = time.time() + timeout
    last = None
    while time.time() < end:
        if a.p.poll() is not None:
            raise RuntimeError("shell app exited %s: %s" % (a.p.returncode, open(a.err_path).read()[-2000:]))
        try:
            last = a.tree()
            s = (last.get("children") or [None])[0]
            if s and "shown" in (s.get("states") or []):
                print("shell: %s shown at %.0f" % (s.get("id"), time.time() * 1000), flush=True)
                return s
        except Exception as e:  # not serving yet
            last = str(e)
        time.sleep(0.05)
    raise RuntimeError("no surface shown: %s; log: %s" % (last, open(a.err_path).read()[-2000:]))


def window_y_once_moved(w, y, timeout=5):
    """The window's rect once its top is at `y`, or as it is after `timeout`: the compositor moves a
    window out of a reserved space in a configure of the window's own after the bar's first frame,
    and the window answers it in a frame of its own, so this one wait is bounded and said."""
    end = time.time() + timeout
    r = window_rect(w.p.pid)
    while time.time() < end and r["y"] != y:
        time.sleep(0.05)
        r = window_rect(w.p.pid)
    return r


def delayed_check(w):
    """A surface whose first frame is held back (the show request delayed 1500 ms) is `opening`, not
    `shown`, until that frame is on screen; once `shown`, the picture is its own."""
    t0 = time.time()
    s = shell("background", 6, {"KIT_SHELL_TEST_SHOW_DELAY_MS": "1500"})
    try:
        states = set()
        end = time.time() + 30
        while time.time() < end:
            try:
                c = (s.tree().get("children") or [None])[0]
            except Exception:
                c = None
            st = (c or {}).get("states") or []
            states.update(st)
            if "shown" in st:
                break
            time.sleep(0.05)
        waited = time.time() - t0
        r = window_rect(w.p.pid)
        outside = colour_at(r["x"] // 2, r["y"] // 2)
        check("shell.not-shown-before-its-first-frame", "opening" in states and "shown" in states and waited >= 1.5
              and near(outside, (0x20, 0xc0, 0x40)), {"states": sorted(states), "waited_s": round(waited, 2), "outside": outside})
    finally:
        s.stop()
        log_tail(s)


def app_id_check(w):
    t = json.loads(sway("-t", "get_tree", "-r"))
    ids = []
    stack = [t]
    while stack:
        n = stack.pop()
        if n.get("pid") == w.p.pid:
            ids.append(n.get("app_id"))
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    check("shell.app-id", APP_ID in ids, {"app_ids": ids})


def log_tail(a):
    """The shell app's own lines on standard error, for a failure's report."""
    try:
        print("--- %s\n%s" % (a.err_path, open(a.err_path, errors="replace").read()[-1500:]), flush=True)
    except OSError:
        pass


def background_check(w):
    # The session's own background (swaybg) sits on the same level and is left running: sway shows
    # the newer of the two on top. The failures once blamed on it were reads made before our first
    # frame was on screen (T242; the check now waits for `shown`).
    s = shell("background", 1)
    try:
        surf = shown_surface(s)
        ow, oh = output_size()
        check("shell.inspect-tree", surf.get("role") == "shellSurface" and surf.get("label") == "background"
              and surf.get("value") == "background" and surf["bounds"][2:] == [ow, oh],
              {"surface": surf, "output": [ow, oh]})
        r = window_rect(w.p.pid)
        # Outside the window: the background; inside it: the window's white page.
        print("shell: read at %.0f" % (time.time() * 1000), flush=True)
        outside = colour_at(r["x"] // 2, r["y"] // 2)
        inside = colour_at(r["x"] + r["width"] - 20, r["y"] + r["height"] - 20)
        check("shell.background-under-window", near(outside, (0x20, 0xc0, 0x40)) and near(inside, (255, 255, 255)),
              {"outside": outside, "inside": inside, "window": r})
    finally:
        s.stop()
        log_tail(s)


def background_app_check(w):
    """The desktop's background as it ships: no environment of the test's, its declaration says it
    has no window. Its wallpaper runs from #3d4a5c at the top left to #8a6a52 at the bottom right."""
    s = App(bundle=os.path.join(BACKGROUND, "dist", "app.mjs"), painter="shipped", n=7, cwd=BACKGROUND)
    try:
        s.wait_sockets(30)
        surf = shown_surface(s)
        ow, oh = output_size()
        r = window_rect(w.p.pid)
        top_left, bottom_right = colour_at(8, 8), colour_at(ow - 8, oh - 8)
        inside = colour_at(r["x"] + r["width"] - 20, r["y"] + r["height"] - 20)
        check("shell.background-app", surf.get("label") == "background" and surf["bounds"][2:] == [ow, oh]
              and near(top_left, (0x3d, 0x4a, 0x5c)) and near(bottom_right, (0x8a, 0x6a, 0x52))
              and near(inside, (255, 255, 255)),
              {"surface": surf, "output": [ow, oh], "top_left": top_left, "bottom_right": bottom_right,
               "inside_window": inside})
    finally:
        s.stop()
        log_tail(s)


def bar_check(w):
    state = os.path.join(RUN, "shell-bar.json")
    with open(state, "w") as f:
        f.write('{"barHeight": 28}')
    s = shell("bar", 2, {"SHELL_TEST_STATE": state})
    try:
        shown_surface(s)
        # The window tiled: it fills what the bar leaves.
        sway("[pid=%d]" % w.p.pid, "floating", "disable")
        r1 = window_y_once_moved(w, 28)
        print("shell: bar read at %.0f" % (time.time() * 1000), flush=True)
        with open(state, "w") as f:
            f.write('{"barHeight": 44}')
        r2 = window_y_once_moved(w, 44, 10)
        surf = s.tree()["children"][0]
        check("shell.bar-reserves-its-height", r1["y"] == 28, {"window": r1})
        check("shell.bar-reserve-follows-layout", r2["y"] == 44 and surf["bounds"][3] == 44, {"window": r2, "surface": surf})
    finally:
        sway("[pid=%d]" % w.p.pid, "floating", "enable")
        s.stop()
        log_tail(s)
        time.sleep(0.3)


def overlay_check(w):
    s = shell("overlay", 3)
    try:
        shown_surface(s)
        ow, oh = output_size()
        # The button's centre, which the square (200 by 200 at the display's centre) covers.
        x0, y0 = centre(w, "sh-press")
        sq = ((ow - 200) // 2, (oh - 200) // 2)
        assert sq[0] < x0 < sq[0] + 200 and sq[1] < y0 < sq[1] + 200, ("the square does not cover the button", x0, y0, sq)
        on_square = near(colour_at(int(x0), int(y0)), (0x20, 0x40, 0xc0))
        # The same press with nothing over the button first: the window takes it (the control).
        s.stop()
        pointer("move", int(x0), int(y0) + 1)
        pointer("move", int(x0), int(y0))
        time.sleep(0.3)
        pointer("click")
        time.sleep(0.5)
        control = find(w.tree(), "sh-press").get("label")
        s = shell("overlay", 5)
        shown_surface(s)
        on_square = on_square and near(colour_at(int(x0), int(y0)), (0x20, 0x40, 0xc0))
        before = find(w.tree(), "sh-press").get("label")
        pointer("move", int(x0), int(y0))
        pointer("click")
        time.sleep(0.5)
        after = find(w.tree(), "sh-press").get("label")
        n = lambda label: int((label or "pressed -1").split()[-1])
        check("shell.overlay-pointer-none-passes-presses", on_square and n(control) >= 1 and n(after) == n(before) + 1,
              {"at": [x0, y0], "on_square": on_square, "without_overlay": control, "before": before, "after": after})
    finally:
        s.stop()
        log_tail(s)


def panel_check(w):
    state = os.path.join(RUN, "shell-panel.json")
    with open(state, "w") as f:
        f.write('{"panel": true}')
    s = shell("panel", 4, {"SHELL_TEST_STATE": state})
    try:
        shown_surface(s)
        typed("abc")
        time.sleep(0.5)
        log = open(s.err_path).read()
        took = "shell-typed: abc" in log
        field_before = find(w.tree(), "sh-field").get("value") or ""
        with open(state, "w") as f:
            f.write('{"panel": false}')
        time.sleep(1.0)
        # The window takes the keyboard back when it is focused again (the panel gave it up).
        sway("[pid=%d]" % w.p.pid, "focus")
        w.action("sh-field", "focus")
        time.sleep(0.3)
        typed("xyz")
        time.sleep(0.5)
        field_after = find(w.tree(), "sh-field").get("value") or ""
        log = open(s.err_path).read()
        check("shell.panel-takes-keys-while-shown", took and "abc" not in field_before, {"panel_log": took, "field": field_before})
        check("shell.panel-gives-keys-back", "xyz" in field_after and "shell-typed: abcx" not in log, {"field": field_after})
    finally:
        s.stop()
        log_tail(s)


def main():
    w = window()
    try:
        app_id_check(w)
        for f in (background_check, background_app_check, bar_check, overlay_check, panel_check, delayed_check):
            try:
                f(w)
            except Exception as e:
                check("shell." + f.__name__.replace("_check", "").replace("_", "-"), False, {"error": str(e)[:800]})
    finally:
        w.stop()
        if failures:
            log_tail(w)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
