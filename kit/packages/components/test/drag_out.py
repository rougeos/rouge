#!/usr/bin/env python3
"""A row and a text dragged out of one window arrive in another app's (`offer`, `takes`,
`onDrop`; T1627), under our compositor with its test input. test/app/dragOut.tsx drags,
test/app/dropTarget.tsx takes, and so does a GTK 4 window (test/drag_target_gtk.py) where
GTK is at hand: DRAG_TOOLKITS names a folder that desktop/compositor/test/toolkits/fetch.sh
filled. A drag let go over nothing and one ended by Escape give nothing.

The window that takes is opened first and is the larger: the one that drags lies over its
middle, and a drop goes into its left part, which stays in sight.

Linux, in the shard's session:

    python3 packages/components/test/drag_out.py
"""
import glob, json, os, re, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402

DIST = os.path.join(HERE, "app", "dist")
ESCAPE = 1  # the kernel's number of the key
# Outside every window on a screen of 1200 by 800, the taking window 900 by 600 in its middle.
NOTHING = (40, 400)


class Desk:
    """The compositor, the windows on it and the pointer."""

    def __init__(self, work):
        self.work, self.apps, self.count = work, [], 0
        self.control = os.path.join(work, "drag.control")
        env = dict(os.environ, XDG_RUNTIME_DIR=work, ROUGE_COMPOSITOR_TEST_INPUT="1")
        for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
            env.pop(k, None)
        self.log_path = os.path.join(work, "compositor.log")
        self.log = open(self.log_path, "w")
        self.compositor = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "drag",
             "--control", "--no-shell-folders", "--wallpaper", "none"], cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        if not wait_for(lambda: os.path.exists(self.control), 15):
            raise RuntimeError("the compositor did not start")

    def ok(self, **request):
        reply = ask(self.control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")
        return reply

    def windows(self):
        return [w for w in self.ok(cmd="windows")["windows"] if w.get("mapped")]

    def environment(self):
        return dict(XDG_RUNTIME_DIR=self.work, WAYLAND_DISPLAY="drag", XDG_ACTIVATION_TOKEN=self.ok(cmd="test_token")["token"])

    def opened(self, before):
        """The window that is new since `before` windows were there."""
        if not wait_for(lambda: len(self.windows()) > len(before), 30):
            raise RuntimeError("no window")
        time.sleep(1)  # until it stands where it was placed and has its first frames
        [new] = [w for w in self.windows() if w["id"] not in {b["id"] for b in before}]
        return new

    def app(self, name, size):
        before = self.windows()
        self.count += 1
        app = App(bundle=os.path.join(DIST, name + ".mjs"), size=size, n=self.count, cwd=KIT,
                  env=dict(self.environment(), WAYLAND_DEBUG="client", DRAG_FILE=os.path.join(self.work, "dragged.txt")))
        self.apps.append(app)
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        return app, self.opened(before)

    def move(self, point):
        self.ok(cmd="test_motion", x=point[0], y=point[1])

    def button(self, point, state):
        self.ok(cmd="test_button", x=point[0], y=point[1], state=state, still=True)

    def drag(self, source, row, to, before_release=lambda: None):
        """The row is pressed, taken to `to` and let go; whether a drag began, as its app's
        requests say."""
        app, window = source
        x, y, wide, high = find(app.tree(), row)["bounds"]
        start = (int(window["x"] + x + wide / 2), int(window["y"] + y + high / 2))
        mark = os.path.getsize(app.err_path)
        self.move(start)
        self.button(start, "press")
        for step in (6, 14, 24):
            self.move((start[0] + step, start[1]))
            time.sleep(0.1)
        began = bool(wait_for(lambda: "start_drag(" in said(app, mark), 5))
        for step in (1, 2, 3):
            self.move((start[0] + (to[0] - start[0]) * step // 3, start[1] + (to[1] - start[1]) * step // 3))
            time.sleep(0.1)
        self.move((to[0] + 1, to[1]))
        time.sleep(0.5)
        before_release()
        self.button(to, "release")
        time.sleep(1)
        return began

    def close(self):
        for app in self.apps:
            app.stop()
        self.apps = []

    def stop(self):
        self.close()
        self.compositor.send_signal(signal.SIGTERM)
        self.compositor.wait(10)
        self.log.close()


def said(app, since):
    with open(app.err_path, errors="replace") as f:
        f.seek(since)
        return f.read()


def cancelled(app, since):
    return bool(wait_for(lambda: re.search(r"wl_data_source[@#]\d+\.cancelled\(", said(app, since)), 5))


def inside(point, w):
    return w["x"] <= point[0] < w["x"] + w["width"] and w["y"] <= point[1] < w["y"] + w["height"]


def aim(taking, dragging):
    """A point of the taking window's left part, which the other does not cover."""
    point = (taking["x"] + 60, taking["y"] + taking["height"] // 2)
    assert inside(point, taking) and not inside(point, dragging), (point, taking, dragging)
    assert not inside(NOTHING, taking) and not inside(NOTHING, dragging), (NOTHING, taking, dragging)
    return point


def ours(desk, file):
    target, taking = desk.app("dropTarget", "900x600")
    source = desk.app("dragOut", "320x240")
    app, window = source
    point = aim(taking, window)

    def got():
        text = json.dumps(find(target.tree(), "got"))
        return text.count("dragged.txt"), text.count("Dragged text")

    def dropped(want):
        wait_for(lambda: got() == want, 5)
        return got()

    mark = os.path.getsize(app.err_path)
    began = desk.drag(source, "things-file", NOTHING)
    check("drag-out.nothing", began and cancelled(app, mark) and got() == (0, 0), {"began": began, "got": got()})

    mark = os.path.getsize(app.err_path)
    heard = os.path.getsize(target.err_path)
    entered = []

    def escape():
        entered.append(bool(wait_for(lambda: re.search(r"wl_data_device[@#]\d+\.enter\(", said(target, heard)), 5)))
        desk.ok(cmd="test_key", code=ESCAPE)

    began = desk.drag(source, "things-file", point, escape)
    ended = cancelled(app, mark)
    check("drag-out.escape", began and entered == [True] and ended and got() == (0, 0),
          {"began": began, "over_the_window": entered, "cancelled": ended, "got": got()})

    began = desk.drag(source, "things-file", point)
    now = dropped((1, 0))
    check("drag-out.row", began and now == (1, 0) and file in json.dumps(find(target.tree(), "got")).replace("\\\\", ""),
          {"began": began, "files_and_texts": now})

    began = desk.drag(source, "things-text", point)
    now = dropped((1, 1))
    check("drag-out.text", began and now == (1, 1), {"began": began, "files_and_texts": now})
    desk.close()


def gtk(desk, root, file):
    """The same row on a GTK 4 window."""
    lib = os.path.join(root, "usr/lib64")
    with open(os.path.join(root, "libdirs")) as f:
        more = f.read().split()
    heard = os.path.join(desk.work, "gtk.txt")
    before = desk.windows()
    env = dict(os.environ, **desk.environment(), GDK_BACKEND="wayland", GSK_RENDERER="cairo", GTK_A11Y="none", NO_AT_BRIDGE="1",
               LD_LIBRARY_PATH=":".join([lib] + more), PYTHONPATH=":".join(glob.glob(os.path.join(root, "usr/lib*/python3*/site-packages"))),
               GI_TYPELIB_PATH=os.path.join(lib, "girepository-1.0"), XDG_DATA_DIRS=os.path.join(root, "usr/share") + ":/usr/share",
               GSETTINGS_SCHEMA_DIR=os.path.join(root, "usr/share/glib-2.0/schemas"), HOME=desk.work)
    with open(heard, "w") as out:
        target = subprocess.Popen(["python3", os.path.join(HERE, "drag_target_gtk.py")], env=env, stdout=out, stderr=subprocess.STDOUT)
    try:
        taking = desk.opened(before)
        source = desk.app("dragOut", "320x240")
        began = desk.drag(source, "things-file", aim(taking, source[1]))
        wait_for(lambda: f"file {file}\n" in open(heard).read(), 5)
        with open(heard) as f:
            got = f.read()
        check("drag-out.gtk", began and f"file {file}\n" in got, {"began": began, "gtk": got[-600:]})
    finally:
        target.terminate()
        target.wait(10)
        desk.close()


def run():
    work = tempfile.mkdtemp(prefix="drag-out-")
    os.chmod(work, 0o700)
    file = os.path.join(work, "dragged.txt")
    with open(file, "w") as f:
        f.write("dragged\n")
    desk = None
    try:
        desk = Desk(work)
        ours(desk, file)
        root = os.environ.get("DRAG_TOOLKITS")
        if root:
            gtk(desk, os.path.join(os.path.abspath(root), "root"), file)
        elif os.environ.get("GITHUB_ACTIONS"):
            check("drag-out.gtk", False, "no GTK (DRAG_TOOLKITS), and a run on GitHub must have it")
        else:
            print("UNJUDGED drag-out.gtk: SKIPPED, no GTK (DRAG_TOOLKITS)", flush=True)
    except Exception as error:  # noqa: BLE001: a step that got stuck is a failure of its own
        check("drag-out.ran-to-its-end", False, f"{type(error).__name__}: {error}")
    finally:
        if failures:
            for log in [desk and desk.log_path] + sorted(glob.glob(os.path.join(work, "*.txt"))):
                if log and os.path.exists(log):
                    print("--- %s\n%s" % (log, open(log, errors="replace").read()[-2000:]), flush=True)
        if desk:
            desk.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("drag-out.compositor", False, "no compositor, and this run must have one (arm64 in the workflow)")
        else:
            print("UNJUDGED drag-out: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    run()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
