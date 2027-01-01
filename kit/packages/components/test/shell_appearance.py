"""The system's appearance on a shell surface (T330): a top bar from test/app/shellAppearance.tsx
and a window of the same bundle, each white in light and black in dark, under a stand-in for the
desktop's Settings portal (tests/lib/fake_portal.py) on the session's bus:

- light: the portal answers light at once; the bar and the window are white;
- dark: it answers dark; both are black;
- change: light, then switched to dark while both are shown; both turn black;
- late: it answers light 4 s after each app asks, after the bar is shown; both end white (the
  image's case: a bar shown before the appearance is known kept dark);
- restart: light; the portal goes, dark is set while there is none, and one comes that tells every
  value, as ours does when its front end comes back (T2124); both turn black;
- none: a portal with no Settings interface, as on an image with no portal backend; the bar draws
  as the window does.

Linux, in the headless session:

    python3 packages/components/test/shell_appearance.py   # after building test/app/shellAppearance.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from sway import colour_at, near_on_screen as near, output_size, shown_surface  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "shellAppearance.mjs")
PORTAL = os.path.join(KIT, "tests", "lib", "fake_portal.py")
STATE = os.path.join(RUN, "fake-portal.json")
WHITE, BLACK = (255, 255, 255), (0, 0, 0)


def write_state(state):
    tmp = STATE + ".tmp"
    with open(tmp, "w") as f:
        json.dump(state, f)
    os.replace(tmp, STATE)


def portal(state):
    write_state(state)
    p = subprocess.Popen([sys.executable, PORTAL, STATE], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    line = p.stdout.readline().strip()
    if line != "fake-portal: ready":
        p.kill()
        raise RuntimeError("fake portal did not start: %s %s" % (line, p.stdout.read()[-800:]))
    return p


def colours(w):
    """The bar's colour (top middle of the display) and the window's (its middle)."""
    width, _ = output_size()
    r = window_rect(w.p.pid)
    win = colour_at(r["x"] + r["width"] // 2, r["y"] + r["height"] // 2) if r else None
    return colour_at(width // 2, 10), win


def settled(w, want, timeout):
    """The colours once both are `want` (bounded), or the last seen."""
    end = time.time() + timeout
    seen = colours(w)
    while time.time() < end and not (seen[1] and near(seen[0], want) and near(seen[1], want)):
        time.sleep(0.1)
        seen = colours(w)
    return seen


# The stand-in that answers now: the restart case puts another in its place.
running = []


def case(name, state, body):
    running[:] = [portal(state)]
    w = s = None
    try:
        w = App(bundle=BUNDLE, size="400x300", painter="cpu", n=0, cwd=os.path.dirname(BUNDLE),
                env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": "com.rougeos.ShellAppearanceTest"})
        w.wait_first_frame(60)
        w.wait_sockets()
        s = App(bundle=BUNDLE, painter="shipped", n=1, env={"SHELL_TEST_MODE": "bar", "KIT_SHELL": "1"})
        s.wait_sockets(30)
        shown_surface(s)
        body(w)
    except Exception as e:
        check("shell-appearance." + name, False, {"error": str(e)[:800]})
    finally:
        for a in (s, w):
            if a:
                a.stop()
        end_portal()


def end_portal():
    for p in running:
        p.kill()
        p.wait()


def same(name, want, timeout=3):
    def body(w):
        bar, win = settled(w, want, timeout)
        check("shell-appearance." + name, bool(win) and near(bar, want) and near(win, want), {"bar": bar, "window": win, "want": want})
    return body


def change(w):
    bar, win = settled(w, WHITE, 3)
    before = {"bar": bar, "window": win}
    write_state({"scheme": 1})
    bar, win = settled(w, BLACK, 3)
    check("shell-appearance.change", near(before["bar"], WHITE) and near(bar, BLACK) and near(win, BLACK),
          {"before": before, "after": {"bar": bar, "window": win}})


def restart(w):
    bar, win = settled(w, WHITE, 3)
    before = {"bar": bar, "window": win}
    end_portal()
    # The bus lets the name go a moment after the process has ended: asked until then.
    end = time.time() + 5
    while True:
        try:
            running[:] = [portal({"scheme": 1, "tells": True})]
            break
        except RuntimeError:
            if time.time() > end:
                raise
    bar, win = settled(w, BLACK, 3)
    check("shell-appearance.restart", near(before["bar"], WHITE) and near(bar, BLACK) and near(win, BLACK),
          {"before": before, "after": {"bar": bar, "window": win}})


def none(w):
    time.sleep(2)
    bar, win = colours(w)
    check("shell-appearance.none", bool(win) and (near(bar, win)) and (near(bar, WHITE) or near(bar, BLACK)), {"bar": bar, "window": win})


def main():
    case("light", {"scheme": 2}, same("light", WHITE))
    case("dark", {"scheme": 1}, same("dark", BLACK))
    case("change", {"scheme": 2}, change)
    case("late", {"scheme": 2, "delay": 4}, same("late", WHITE, timeout=9))
    case("restart", {"scheme": 2}, restart)
    case("none", {"scheme": None}, none)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
