"""Shell surfaces (T242, docs/shell-surfaces.md) under the headless session's compositor (sway,
which offers layer surfaces to every client): an app with no window draws a surface attached to the
display, and an ordinary window sits among them. Each surface runs in its own process (one per
process for now), from test/app/shell.tsx:

- a background under a window: the display shows it where the window is not, the window where it is;
- a top bar that reserves its declared thickness: a tiled window starts below it, and when the
  bar declares itself thicker, the window moves down with it; content taller than the thickness is
  clipped and said once, the window staying where it was; a bar that reserves space and declares no
  thickness is not shown, and says why (T390);
- a surface over everything with pointer="none": a press on it reaches the window under it;
- a top surface taller than the space it reserves (reservedThickness), taking the pointer by
  regions: a tiled window starts at the reserved 28 points, not at the surface's 300; a press on
  the window under the surface's transparent part reaches the window, a press on its strip that
  `takesPointer` is the surface's, and what it draws without `takesPointer` is still drawn (T555);
- a panel with keyboard="whileShown": typed keys go to it, and once it is unmounted they go to the
  window again;
- the window's app id (KIT_APP_ID) read back from the compositor;
- the inspect interface's `tree` of a shell app: a surface with its name, level and size;
- a shell app's `first-frame` line, once its surface is shown: the first batch's frame presented by
  the surface that shows it, with a time since launch that makes sense;
- the desktop's background (../desktop/apps/shell-background), started as it ships, from its own declaration:
  shown, the size of the display, its wallpaper's colors at two corners, and a window over it;
- the same app started with no display, 20 times: it exits 69 each time, with its one line;
- a bar whose JavaScript thread ends, by an error thrown from a timer and by `process.exit`: its
  process ends with status 1, so that the compositor starts it again (T809).

Linux, in the headless session:

    python3 packages/components/test/shell.py     # after building test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, CLI, NODE, RUN, centre, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import typed  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "shell.mjs")
BACKGROUND = os.path.join(KIT, "..", "desktop", "apps", "shell-background")
APP_ID = "com.rougeos.ShellTestWindow"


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


def window(env=None, n=0):
    # Started in its own folder, which declares nothing: from the demo's (kitapp's default), the
    # demo's declared id would replace the KIT_APP_ID given here.
    a = App(bundle=BUNDLE, size="400x300", painter="cpu", n=n, cwd=os.path.dirname(BUNDLE),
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
        # Shown means presented: the app's first-frame line follows within moments.
        try:
            first = s.wait_first_frame(5)
        except RuntimeError as e:
            first = {"error": str(e)[-300:]}
        since = first.get("sinceLaunchMs")
        check("shell.first-frame", isinstance(since, (int, float)) and 0 < since < 60000, first)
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


def background_wallpaper_check(w):
    """The desktop's background given a wallpaper on its command line (T252): a 5K picture
    (tests/data/pictures/wallpaper-5k.png, a gradient from #1f5f6b at its left through #6b8f71 to
    #e0a458 at its right) covering the display, cropped on the two sides the display's aspect
    ratio leaves over, under the window."""
    path = os.path.join(KIT, "tests", "data", "pictures", "wallpaper-5k.png")
    s = App(bundle=os.path.join(BACKGROUND, "dist", "app.mjs"), painter="shipped", n=8, cwd=BACKGROUND,
            env={"KIT_IMAGE_TRACE": "1"}, args=["--wallpaper", path])
    try:
        s.wait_sockets(30)
        surf = shown_surface(s)
        end = time.time() + 20
        while time.time() < end and "kit: image trace wallpaper shown" not in open(s.err_path, errors="replace").read():
            time.sleep(0.05)
        ow, oh = output_size()
        # Cover: the picture's height fills the display's; of its width, the middle share shows.
        shown = min(1.0, (ow / oh) / (5120 / 2880))
        stops = [(0x1F, 0x5F, 0x6B), (0x6B, 0x8F, 0x71), (0xE0, 0xA4, 0x58)]

        def at(t):
            a, b, k = (stops[0], stops[1], t * 2) if t < 0.5 else (stops[1], stops[2], t * 2 - 1)
            return tuple(round(a[i] + (b[i] - a[i]) * k) for i in range(3))

        def t_of(x):
            return (1 - shown) / 2 + shown * x / ow
        # A shell app has no window to wait idle on: wait (bounded) for the picture's frame on
        # screen, then read once.
        end = time.time() + 5
        while time.time() < end and not near(colour_at(8, oh // 2), at(t_of(8))):
            time.sleep(0.1)
        left, right, middle = colour_at(8, oh // 2), colour_at(ow - 8, 8), colour_at(ow // 2, oh - 8)
        r = window_rect(w.p.pid)
        inside = colour_at(r["x"] + r["width"] - 20, r["y"] + r["height"] - 20)
        want = [at(t_of(8)), at(t_of(ow - 8)), at(t_of(ow // 2))]
        check("shell.background-wallpaper", surf["bounds"][2:] == [ow, oh] and near(left, want[0]) and near(right, want[1])
              and near(middle, want[2]) and near(inside, (255, 255, 255)),
              {"output": [ow, oh], "left_right_middle": [left, right, middle], "wanted": want, "inside_window": inside})
    finally:
        s.stop()
        log_tail(s)


def write_state(path, text):
    """The file the app under test reads every 100 ms, replaced whole: written in place it can be read
    empty, and the app ends with a syntax error."""
    with open(path + ".new", "w") as f:
        f.write(text)
    os.replace(path + ".new", path)


def bar_check(w):
    state = os.path.join(RUN, "shell-bar.json")
    write_state(state, '{"barHeight": 28}')
    s = shell("bar", 2, {"SHELL_TEST_STATE": state})
    try:
        shown_surface(s)
        # The window tiled: it fills what the bar leaves.
        sway("[pid=%d]" % w.p.pid, "floating", "disable")
        r1 = window_y_once_moved(w, 28)
        print("shell: bar read at %.0f" % (time.time() * 1000), flush=True)
        write_state(state, '{"barHeight": 44}')
        r2 = window_y_once_moved(w, 44, 10)
        surf = s.tree()["children"][0]
        check("shell.bar-reserves-its-height", r1["y"] == 28, {"window": r1})
        check("shell.bar-reserve-follows-thickness", r2["y"] == 44 and surf["bounds"][3] == 44, {"window": r2, "surface": surf})
        # Content taller than the thickness: clipped, said once, the reservation unchanged.
        taller = "more than its thickness of 44; it is clipped"
        write_state(state, '{"barHeight": 44, "contentHeight": 60}')
        said = wait_for_line(s, taller, 10)
        write_state(state, '{"barHeight": 44, "contentHeight": 70}')
        time.sleep(1.0)
        r3 = window_rect(w.p.pid)
        lines = [l for l in open(s.err_path).read().splitlines() if "more than its thickness" in l]
        check("shell.bar-taller-content-clipped-and-said-once", said and len(lines) == 1 and r3["y"] == 44,
              {"lines": lines, "window": r3})
    finally:
        sway("[pid=%d]" % w.p.pid, "floating", "enable")
        s.stop()
        log_tail(s)
        time.sleep(0.3)


def wait_for_line(a, text, timeout):
    """Whether `text` appears in the app's standard error within `timeout` seconds (bounded)."""
    end = time.time() + timeout
    while time.time() < end:
        if text in open(a.err_path).read():
            return True
        time.sleep(0.1)
    return False


def bar_undeclared_check(w):
    """A bar that reserves space and declares no thickness: not shown, with the reason said."""
    s = shell("bar", 9, {"SHELL_TEST_UNDECLARED": "1"})
    try:
        said = wait_for_line(s, "reserves space along its edge, so it declares its thickness", 20)
        children = s.tree().get("children") or []
        check("shell.bar-undeclared-not-shown", said and children == [], {"said": said, "surfaces": children})
    finally:
        s.stop()
        log_tail(s)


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


def regions_check(w):
    s = shell("regions", 11)
    try:
        shown_surface(s)
        sway("[pid=%d]" % w.p.pid, "floating", "disable")
        r = window_y_once_moved(w, 28)
        check("shell.regions-reserve-the-reserved-thickness", r["y"] == 28, {"window": r})
        n = lambda label: int((label or "pressed -1").split()[-1])
        label = lambda a, id: find(a.tree(), id).get("label")
        # The window's button, under the surface's transparent part.
        x0, y0 = centre(w, "sh-press")
        before = label(w, "sh-press")
        pointer("move", int(x0), int(y0) + 1)
        pointer("move", int(x0), int(y0))
        time.sleep(0.3)
        pointer("click")
        time.sleep(0.5)
        after = label(w, "sh-press")
        check("shell.regions-pass-presses-elsewhere", y0 < 300 and n(after) == n(before) + 1,
              {"at": [x0, y0], "before": before, "after": after})
        # The strip that takes the pointer (the surface's own place: the top left of the display).
        bar = find(s.tree(), "sr-bar")["bounds"]
        bx, by = bar[0] + bar[2] / 2, bar[1] + bar[3] / 2
        sb, wb = label(s, "sr-bar"), label(w, "sh-press")
        pointer("move", int(bx), int(by) + 1)
        pointer("move", int(bx), int(by))
        time.sleep(0.3)
        pointer("click")
        time.sleep(0.5)
        sa, wa = label(s, "sr-bar"), label(w, "sh-press")
        check("shell.regions-take-presses-on-marked-elements", n(sa) == n(sb) + 1 and n(wa) == n(wb),
              {"at": [bx, by], "strip": [sb, sa], "window": [wb, wa]})
        # The box it draws without takesPointer, over the window: the window's (if it covers it).
        free = find(s.tree(), "sr-free")["bounds"]
        fx, fy = free[0] + free[2] / 2, free[1] + free[3] / 2
        drawn = near(colour_at(int(fx), int(fy)), (0x20, 0x40, 0xc0))
        check("shell.regions-draw-where-they-do-not-take-the-pointer", drawn and fy > 28, {"box": free, "drawn": drawn})
    finally:
        sway("[pid=%d]" % w.p.pid, "floating", "enable")
        s.stop()
        log_tail(s)
        time.sleep(0.3)


def unavailable_check(w):
    """The desktop's background started where no shell surface can be had (no Wayland display),
    as an app is really started (`kit-react start`, its app in a worker), many times over: each
    time it exits 69, which a compositor reads as "do not start me again", and its standard error
    is the one line that says why. It once ended most of those times in an abort, a fault or a
    std::bad_alloc instead (T257): its exit ran the runtime's process-wide teardown while the
    app's worker was still starting."""
    env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY")}
    runs, exits, wrong, after = 20, [], 0, []
    for _ in range(runs):
        p = subprocess.run([NODE, CLI, "start"], cwd=BACKGROUND, env=env, capture_output=True, text=True, timeout=60)
        lines = [l for l in p.stderr.splitlines() if l.strip()]
        exits.append(p.returncode)
        if not (p.returncode == 69 and len(lines) == 1 and lines[0].startswith("kit: no shell surface: ") and p.stdout == ""):
            wrong += 1
            # What came after the one line, or instead of it: the first words of each, once.
            said = bool(lines) and lines[0].startswith("kit: no shell surface: ")
            for l in (lines[1:] if said else lines) or ["(nothing more)"]:
                s = l.strip()[:70]
                if s not in after and len(after) < 4:
                    after.append(s)
    check("shell.unavailable-exits-69", wrong == 0, {"runs": runs, "wrong": wrong, "exits": exits, "after_the_line": after})


def thread_end_check(w):
    """A piece whose JavaScript thread has ended draws its last frame and answers nothing. Its process
    must end, with a status that asks for another start (1, not 0 or 69), and say why on the last
    line, which the compositor keeps (T809: it stayed, and the menu bar was dead until the session
    ended)."""
    for n, ends in ((12, "error"), (13, "exit")):
        state = os.path.join(RUN, f"shell-ends-{ends}.json")
        write_state(state, "{}")
        s = shell("bar", n, {"SHELL_TEST_STATE": state})
        try:
            shown_surface(s)
            write_state(state, json.dumps({"ends": ends}))
            try:
                code = s.p.wait(5)
            except subprocess.TimeoutExpired:
                code = None
            lines = [l for l in open(s.err_path).read().splitlines() if l.strip()]
            check(f"shell.thread-end-ends-the-process.{ends}",
                  code == 1 and lines[-1].startswith("kit: the app's JavaScript thread has stopped and no window is on screen"),
                  {"status": code, "last_line": lines[-1][:120] if lines else None})
        finally:
            s.stop()


def panel_check(w):
    state = os.path.join(RUN, "shell-panel.json")
    write_state(state, '{"panel": true}')
    s = shell("panel", 4, {"SHELL_TEST_STATE": state})
    try:
        shown_surface(s)
        typed("abc")
        time.sleep(0.5)
        log = open(s.err_path).read()
        took = "shell-typed: abc" in log
        field_before = find(w.tree(), "sh-field").get("value") or ""
        write_state(state, '{"panel": false}')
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
        for f in (background_check, background_app_check, background_wallpaper_check, bar_check, bar_undeclared_check, overlay_check, regions_check, panel_check,
                  delayed_check, thread_end_check, unavailable_check):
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
