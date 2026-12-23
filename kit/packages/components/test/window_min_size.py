"""A window's smallest size (T350), under the headless session's compositor (sway, which floats
every window). The window of test/app/shell.tsx, started as `kit-react start` starts any app, from a
folder whose package.json declares a minimum or none, then made smaller by a user's resize: the
logo key held and the pointer dragged from near its bottom-right corner up and left by 300 by 250
(sway's floating modifier, with the left button resizing), which sway holds to the minimum the
window states:

- none declared, asking for 400 by 300 (below kit's default minimum, 420 by 400): it opens at
  400 by 300, and the resize leaves it at 400 by 300: the default is lowered to what the window
  asked for, on each axis;
- none declared, asking for 600 by 500: the resize stops at the default, 420 by 400;
- `"minSize": [360, 280]` declared, asking for 400 by 300: the resize stops at 360 by 280, the
  declared size, whatever kit's default is.

A compositor's own command (sway's `resize set`) is not held by any client's minimum, and kit has
no call by which an app resizes its own window, so neither is checked here.

Sizes are the compositor's, in points. Linux, in the headless session:

    python3 packages/components/test/window_min_size.py   # after building test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, pointer, window_rect  # noqa: E402
from behaviour import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "shell.mjs")


def folder(name, kit):
    """A folder with a package.json that declares `kit`, for the app to start in."""
    d = os.path.join(RUN, "min-size-" + name)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "min-size-" + name, "private": True, "kit": kit}, f)
    return d


def size(pid):
    r = window_rect(pid)
    return (r["width"], r["height"]) if r else None


def settle(pid, timeout=3):
    """The window's size once it has held for half a second (bounded), or the last seen."""
    end = time.time() + timeout
    last, since = size(pid), time.time()
    while time.time() < end:
        time.sleep(0.1)
        now = size(pid)
        if now != last:
            last, since = now, time.time()
        elif time.time() - since >= 0.5:
            break
    return last


def user_resize(pid):
    """A user's resize: the logo key held while the pointer drags from near the window's
    bottom-right corner up and left by 300 by 250, in steps."""
    subprocess.run(["swaymsg", "floating_modifier Mod4 inverse"], capture_output=True, timeout=5)
    r = window_rect(pid)
    x, y = r["x"] + r["width"] - 20, r["y"] + r["height"] - 20
    held = subprocess.Popen(["wtype", "-M", "logo", "-s", "2500", "-m", "logo"])
    try:
        time.sleep(0.4)
        pointer("move", x, y)
        time.sleep(0.2)
        pointer("down")
        time.sleep(0.2)
        for i in range(1, 11):
            pointer("move", x - 30 * i, y - 25 * i)
            time.sleep(0.05)
        pointer("up")
    finally:
        held.wait(timeout=10)


def case(name, asked, kit, want_open, want_resized):
    w = None
    try:
        w = App(bundle=BUNDLE, size="%dx%d" % asked, painter="cpu", n=0, cwd=folder(name, kit),
                env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": "com.rougeos.MinSizeTest"})
        w.wait_first_frame(60)
        opened = settle(w.p.pid)
        user_resize(w.p.pid)
        resized = settle(w.p.pid)
        ok = opened == want_open and resized == want_resized
        check("window.min-size." + name, ok, {"asked": asked, "opened": opened, "after a user resize": resized,
                                              "want": {"opened": want_open, "resized": want_resized}})
    except Exception as e:
        check("window.min-size." + name, False, {"error": str(e)[:800]})
    finally:
        if w:
            w.stop()


def main():
    case("small", (400, 300), {"id": "com.rougeos.MinSizeTest"}, (400, 300), (400, 300))
    case("default", (600, 500), {"id": "com.rougeos.MinSizeTest"}, (600, 500), (420, 400))
    case("declared", (400, 300), {"id": "com.rougeos.MinSizeTest", "minSize": [360, 280]}, (400, 300), (360, 280))
    subprocess.run(["swaymsg", "floating_modifier none"], capture_output=True, timeout=5)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
