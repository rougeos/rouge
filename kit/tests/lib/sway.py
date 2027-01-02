"""Shell surfaces under the headless session's compositor (sway), for a check that needs them:
swaymsg, the display's pixels by grim, and the test app of packages/components/test/app/shell.tsx as a
window or as a surface (packages/components/test/shell.py). `near_on_screen` allows for more
than pixels.near: 24 levels a channel, not 3."""
import json, os, subprocess, time

import kitapp
from kitapp import App, window_rect

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
BUNDLE = os.path.join(KIT, "packages", "components", "test", "app", "dist", "shell.mjs")
APP_ID = "com.rougeos.ShellTestWindow"


def sway(*args):
    return subprocess.run(["swaymsg", *args], capture_output=True, text=True, timeout=5).stdout


def output_size():
    o = json.loads(sway("-t", "get_outputs", "-r"))[0]
    return o["rect"]["width"], o["rect"]["height"]


def pixels(rect=None):
    """The display as the compositor shows it (grim, PPM), as (width, height, bytes)."""
    path = os.path.join(kitapp.RUN, "shell.ppm")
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


def near_on_screen(c, want, tol=24):
    return all(abs(a - b) <= tol for a, b in zip(c, want))


def window(env=None, n=0, size="400x300"):
    # Started in its own folder, which declares nothing: from the demo's (kitapp's default), the
    # demo's declared id would replace the KIT_APP_ID given here.
    a = App(bundle=BUNDLE, size=size, painter="cpu", n=n, cwd=os.path.dirname(BUNDLE),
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


def log_tail(a):
    """The shell app's own lines on standard error, for a failure's report."""
    try:
        print("--- %s\n%s" % (a.err_path, open(a.err_path, errors="replace").read()[-1500:]), flush=True)
    except OSError:
        pass
