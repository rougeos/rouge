"""A window's smallest size (T350), under the headless session's compositor (sway, which floats
every window and keeps a floating window within its client's stated minimum when it resizes it).
The window of test/app/shell.tsx, started as `kit-react start` starts any app, from a folder whose
package.json declares a minimum or none:

- none declared, asking for 400 by 300 (below kit's default minimum, 420 by 400): it opens at
  400 by 300, and a resize to 200 by 150 leaves it at 400 by 300: the default is lowered to what
  the window asked for, on each axis;
- none declared, asking for 600 by 500: a resize to 200 by 150 stops at the default, 420 by 400;
- `"minSize": [360, 280]` declared, asking for 400 by 300: a resize to 200 by 150 stops at 360 by
  280, the declared size, whatever kit's default is.

Sizes are the compositor's, in points. Linux, in the headless session:

    python3 packages/components/test/window_min_size.py   # after building test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, window_rect  # noqa: E402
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


def case(name, asked, kit, want_open, want_resized):
    w = None
    try:
        w = App(bundle=BUNDLE, size="%dx%d" % asked, painter="cpu", n=0, cwd=folder(name, kit),
                env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": "io.rouge.MinSizeTest"})
        w.wait_first_frame(60)
        opened = settle(w.p.pid)
        subprocess.run(["swaymsg", "[pid=%d] resize set 200 150" % w.p.pid], capture_output=True, timeout=5)
        resized = settle(w.p.pid)
        ok = opened == want_open and resized == want_resized
        check("window.min-size." + name, ok, {"asked": asked, "opened": opened, "after resize to 200x150": resized,
                                              "want": {"opened": want_open, "resized": want_resized}})
    except Exception as e:
        check("window.min-size." + name, False, {"error": str(e)[:800]})
    finally:
        if w:
            w.stop()


def main():
    case("small", (400, 300), {"id": "io.rouge.MinSizeTest"}, (400, 300), (400, 300))
    case("default", (600, 500), {"id": "io.rouge.MinSizeTest"}, (600, 500), (420, 400))
    case("declared", (400, 300), {"id": "io.rouge.MinSizeTest", "minSize": [360, 280]}, (400, 300), (360, 280))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
