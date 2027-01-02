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
from kitapp import CLI, NODE, PAINTER_ENV, App, Inspect, find, inspect_path  # noqa: E402

DIST = os.path.join(HERE, "app", "dist")
ESCAPE = 1  # the kernel's number of the key
# Outside every window on a screen of 1200 by 800, the taking window 900 by 600 in its middle.
NOTHING = (40, 400)


class Desk:
    """The compositor, the windows on it and the pointer."""

    def __init__(self, work, shell=None, shell_env=None):
        """`shell`: the bundle of the compositor's one shell process, the only one that gets a
        surface of the desktop's own."""
        self.work, self.apps, self.count = work, [], 0
        self.control = os.path.join(work, "drag.control")
        env = dict(os.environ, XDG_RUNTIME_DIR=work, ROUGE_COMPOSITOR_TEST_INPUT="1", **(shell_env or {}))
        for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "KIT_OVERLAY_SURFACES"):
            env.pop(k, None)
        self.log_path = os.path.join(work, "compositor.log")
        self.log = open(self.log_path, "w")
        self.compositor = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "drag",
             "--control", "--no-shell-folders", "--wallpaper", "none", *(["--shell", f"{NODE} {CLI} start --bundle {shell}"] if shell else [])],
            cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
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

    def click(self, source, row):
        app, window = source
        x, y, wide, high = find(app.tree(), row)["bounds"]
        at = (int(window["x"] + x + wide / 2), int(window["y"] + y + high / 2))
        self.move(at)
        self.button(at, "press")
        self.button(at, "release")
        app.inspect.idle(5)

    def begin(self, source, row):
        """The row is pressed and taken a little way; where it was pressed, and whether a drag
        began, as its app's requests say."""
        app, window = source
        x, y, wide, high = find(app.tree(), row)["bounds"]
        # A table's row is dragged by its name: the rest of it sweeps (T3181).
        across = 20 if row.startswith("table-") else wide / 2
        start = (int(window["x"] + x + across), int(window["y"] + y + high / 2))
        mark = os.path.getsize(app.err_path)
        self.move(start)
        self.button(start, "press")
        for step in (6, 14, 24):
            self.move((start[0] + step, start[1]))
            time.sleep(0.1)
        return start, bool(wait_for(lambda: "start_drag(" in said(app, mark), 5))

    def drag(self, source, row, to, before_release=lambda: None):
        """The row is pressed, taken to `to` and let go; whether a drag began."""
        start, began = self.begin(source, row)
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
    source = desk.app("dragOut", "360x640")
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
    comings(desk, source, target, taking)
    selections(desk, source, target, point)
    older(desk, source)
    desk.close()


def said_after(app, id, word):
    """The JSON after `word` in the element's text; `app`: anything with a `tree`."""
    def texts(node):
        if isinstance(node, str):
            yield node
        elif isinstance(node, dict):
            for v in node.values():
                yield from texts(v)
        elif isinstance(node, list):
            for v in node:
                yield from texts(v)

    for text in texts(find(app.tree(), id)):
        if text.startswith(word + " "):
            return json.loads(text[len(word) + 1:])
    raise RuntimeError(f"no {word!r} in {id}")


def comings(desk, source, target, taking):
    """What takes a drag hears that one came over it, and that it left (`onDragOver`): moved off it,
    dropped, or ended by Escape. Of a kind it does not take it hears nothing."""
    # The upper zone takes files, the lower a text; below them is the window, which takes both.
    files, text, window = [(taking["x"] + 60, taking["y"] + taking["height"] * n // 6) for n in (1, 3, 5)]

    def told(since):
        """What each zone heard since the log was `since` long."""
        now = said_after(target, "over", "over")[since:]
        return {zone: [word.split()[1] for word in now if word.split()[0] == zone] for zone in ("files", "text", "window")}

    def carried(row, path, at_end):
        """A drag of `row` over `path`, ended by `at_end`; what was told, what was dropped."""
        since, before = len(said_after(target, "over", "over")), len(said_after(target, "got", "got"))
        _, began = desk.begin(source, row)
        for point in path:
            desk.move((point[0] - 1, point[1]))
            desk.move(point)
            time.sleep(0.6)
        during = told(since)
        at_end(path[-1])
        time.sleep(1)
        return began, during, told(since), len(said_after(target, "got", "got")) - before

    def release(at):
        desk.button(at, "release")

    def escape(at):
        desk.ok(cmd="test_key", code=ESCAPE)
        time.sleep(0.5)
        desk.button(at, "release")

    was, gone = ["true"], ["true", "false"]
    began, during, after, dropped = carried("things-file", [files], release)
    check("drag-out.over.drop", began and during == {"files": was, "text": [], "window": []}
          and after == {"files": gone, "text": [], "window": []} and dropped == 1,
          {"during": during, "after": after, "dropped": dropped})
    began, during, after, dropped = carried("things-file", [files, text, NOTHING], release)
    check("drag-out.over.leave", began and after == {"files": gone, "text": [], "window": gone} and dropped == 0,
          {"after": after, "dropped": dropped})
    began, during, after, dropped = carried("things-file", [files], escape)
    check("drag-out.over.escape", began and during["files"] == was and after == {"files": gone, "text": [], "window": []} and dropped == 0,
          {"during": during, "after": after, "dropped": dropped})
    began, during, after, dropped = carried("things-text", [files, text, NOTHING], release)
    check("drag-out.over.kind", began and after == {"files": [], "text": gone, "window": gone} and dropped == 0,
          {"after": after, "dropped": dropped})


def selections(desk, source, target, point):
    """A table's rows, a grid's items and a list's: a drag from a selected one carries every selected
    one, as they stand on the screen; from another, that one alone, and the selection stays. A press
    that does not travel is a press."""
    app, _ = source

    def drops():
        return said_after(target, "got", "got")

    def carried(row):
        before = len(drops())
        began = desk.drag(source, row, point)
        wait_for(lambda: len(drops()) > before, 5)
        got = drops()[before:]
        return began, [os.path.basename(f) for d in got for f in d.get("files", [])]

    def selected(of):
        return sorted(said_after(app, "state", "state")[of])

    for name, prefix, letter in (("table", "table", "t"), ("grid", "grid", "g"), ("list", "files", "l")):
        began, files = carried(f"{prefix}-a")
        check(f"drag-out.{name}.selected", began and files == [f"{letter}-a", f"{letter}-c"] and selected(name) == ["a", "c"],
              {"began": began, "files": files, "selected": selected(name)})
        began, files = carried(f"{prefix}-b")
        check(f"drag-out.{name}.unselected", began and files == [f"{letter}-b"] and selected(name) == ["a", "c"],
              {"began": began, "files": files, "selected": selected(name)})
        before, mark = len(drops()), os.path.getsize(app.err_path)
        desk.click(source, f"{prefix}-b")
        wait_for(lambda: selected(name) == ["b"], 5)
        check(f"drag-out.{name}.press", selected(name) == ["b"] and "start_drag(" not in said(app, mark) and len(drops()) == before,
              {"selected": selected(name)})


def older(desk, source):
    """What rows that are dragged out still do: a column's resize, a rename with a drag in its field,
    a grid's press on the empty ground and a touchpad's scroll."""
    app, window = source

    def state():
        return said_after(app, "state", "state")

    def bounds(id):
        return find(app.tree(), id)["bounds"]

    mark = os.path.getsize(app.err_path)
    x, y, wide, high = bounds("table-resize-name")
    start = (int(window["x"] + x + wide / 2), int(window["y"] + y + high / 2))
    desk.move(start)
    desk.button(start, "press")
    for step in (10, 20, 30):
        desk.move((start[0] + step, start[1]))
        time.sleep(0.1)
    desk.button((start[0] + 30, start[1]), "release")
    wait_for(lambda: state()["width"], 5)
    check("drag-out.older.resize", state()["width"] and "start_drag(" not in said(app, mark), {"state": state()})

    x, y, wide, high = bounds("table-a")
    row = (int(window["x"] + x + wide / 2), int(window["y"] + y + high / 2))
    desk.move(row)
    for _ in range(2):
        desk.button(row, "press")
        desk.button(row, "release")
    renaming = bool(wait_for(lambda: state().get("renamed") == "a" and find(app.tree(), "table-edit"), 5))
    app.inspect.idle(5)
    mark = os.path.getsize(app.err_path)
    x, y, wide, high = bounds("table-edit") if renaming else (0, 0, 0, 0)
    start = (int(window["x"] + x + 8), int(window["y"] + y + high / 2))
    desk.move(start)
    desk.button(start, "press")
    for step in (20, 40, 60):
        desk.move((start[0] + step, start[1]))
        time.sleep(0.1)
    desk.button((start[0] + 60, start[1]), "release")
    time.sleep(0.5)
    check("drag-out.older.rename", renaming and state().get("renamed") == "a" and "start_drag(" not in said(app, mark),
          {"renaming": renaming, "state": state()})
    desk.ok(cmd="test_key", code=ESCAPE)
    wait_for(lambda: "renamed" not in state(), 5)

    x, y, wide, high = bounds("grid-d")
    empty = bounds("grid")
    blank = (int(window["x"] + empty[0] + empty[2] - 4), int(window["y"] + empty[1] + empty[3] - 4))
    desk.move(blank)
    desk.button(blank, "press")
    desk.button(blank, "release")
    wait_for(lambda: state()["grid"] == [], 5)
    check("drag-out.older.empty-ground", state()["grid"] == [], {"state": state(), "grid": empty})

    before = bounds("table-a")[1]
    x, y, wide, high = bounds("table-c")
    desk.move((int(window["x"] + x + wide / 2), int(window["y"] + y + high / 2)))
    mark = os.path.getsize(app.err_path)
    for _ in range(6):
        desk.ok(cmd="test_scroll", source="finger", dy=12)
        time.sleep(0.02)
    desk.ok(cmd="test_scroll", source="finger", dy=0)

    def moved():
        node = find(app.tree(), "table-a")
        return node is None or node["bounds"][1] < before - 20

    check("drag-out.older.scroll", bool(wait_for(moved, 5)) and "start_drag(" not in said(app, mark), {"before": before})


def too_many(desk):
    """More file addresses than a window reads from a drag (1 MiB): no window lights up for it and
    nothing is dropped, the text offered beside the files included (T3172). And a drag of one file
    with its path as text beside it, which is as it was."""
    target, taking = desk.app("dropTarget", "900x600")
    source = desk.app("dragMany", "360x640")
    files, text, window = [(taking["x"] + 60, taking["y"] + taking["height"] * n // 6) for n in (1, 3, 5)]

    def now():
        return said_after(target, "over", "over"), said_after(target, "got", "got")

    for name, end in (("text-zone", text), ("window", window)):
        _, began = desk.begin(source, "many-many")
        for point in (files, text, window, end):
            desk.move((point[0] - 1, point[1]))
            desk.move(point)
            time.sleep(0.6)
        desk.button(end, "release")
        time.sleep(1)
        over, got = now()
        check(f"drag-out.too-many.{name}", began and over == [] and got == [],
              {"began": began, "over": over, "got": [str(d)[:80] for d in got]})
    began = desk.drag(source, "many-both", text)
    wait_for(lambda: now()[1], 5)
    got = now()[1]
    check("drag-out.too-many.one-file-after", began and [(len(d.get("files", [])), d.get("text")) for d in got] == [(1, None)],
          {"began": began, "got": [str(d)[:80] for d in got]})
    desk.close()

    target, taking = desk.app("dropField", "900x600")
    source = desk.app("dragMany", "360x640")

    def centre(id):
        x, y, wide, high = find(target.tree(), id)["bounds"]
        return aim(taking, source[1])[0], int(taking["y"] + y + high / 2)

    def carried(row, to):
        began = desk.drag(source, row, centre(to))
        target.inspect.idle(5)
        now = said_after(target, "said", "said")
        return began, {k: v[:80] if isinstance(v, str) else v for k, v in now.items()}

    nothing = {"alone": "", "held": "", "got": []}
    for field in ("alone", "held"):
        began, said_now = carried("many-many", field)
        check(f"drag-out.too-many.field-{field}", began and said_now == nothing, {"began": began, "said": said_now})
    began, said_now = carried("many-both", "alone")
    check("drag-out.field.file", began and said_now == nothing, {"began": began, "said": said_now})
    began, said_now = carried("many-both", "held")
    check("drag-out.field.file-to-what-is-around", began and said_now == dict(nothing, got=[1]), {"began": began, "said": said_now})
    # The fields do take a drag's text: where it is let go is on them.
    began, said_now = carried("many-text", "alone")
    check("drag-out.field.text", began and said_now["alone"] == "Dragged text", {"began": began, "said": said_now})
    desk.close()


def panel(work):
    """A file dragged from an app's window onto a panel of the desktop (a layer surface, as the
    dock is), in another program: dropped, ended by Escape, and let go beside the region that takes
    the pointer."""
    rt = os.path.join(work, "panel")
    os.mkdir(rt, 0o700)
    # Where this desk's app is told its file is (DRAG_FILE).
    file = os.path.join(rt, "dragged.txt")
    with open(file, "w") as f:
        f.write("dragged\n")
    inspect = Inspect(inspect_path(os.path.join(rt, "bar.sock")))
    desk = Desk(rt, os.path.join(DIST, "dropSurface.mjs"), dict(PAINTER_ENV["cpu"], KIT_SHELL="1", KIT_INSPECT=inspect.path, DO_NOT_TRACK="1"))
    try:
        def node(id):
            try:
                return find(inspect.tree(), id)
            except Exception:  # not serving yet
                return None

        if not wait_for(lambda: node("bin"), 40, 0.2):
            raise RuntimeError("no panel")
        time.sleep(1)
        source = desk.app("dragOut", "360x640")
        app, window = source

        def centre(id):
            x, y, wide, high = node(id)["bounds"]
            return int(x + wide / 2), int(800 - 160 + y + high / 2)

        bin_at, beside = centre("bin"), centre("beside")

        def told(since):
            return said_after(inspect, "over", "over")[since:]

        def carried(path, at_end):
            since, before = len(told(0)), len(said_after(inspect, "got", "got"))
            _, began = desk.begin(source, "things-file")
            for point in path:
                desk.move((point[0] - 1, point[1]))
                desk.move(point)
                time.sleep(0.6)
            during = told(since)
            at_end(path[-1])
            time.sleep(1)
            return began, during, told(since), said_after(inspect, "got", "got")[before:]

        def release(at):
            desk.button(at, "release")

        def escape(at):
            desk.ok(cmd="test_key", code=ESCAPE)
            time.sleep(0.5)
            desk.button(at, "release")

        here, gone = ["bin true"], ["bin true", "bin false"]
        began, during, after, got = carried([bin_at], release)
        check("drag-out.panel.drop", began and during == here and after == gone and [d.get("files") for d in got] == [[file]],
              {"began": began, "during": during, "after": after, "got": got, "bin": bin_at})
        began, during, after, got = carried([bin_at], escape)
        check("drag-out.panel.escape", began and during == here and after == gone and got == [],
              {"began": began, "during": during, "after": after, "got": got})
        began, during, after, got = carried([bin_at, beside], release)
        check("drag-out.panel.beside", began and after == gone and got == [], {"began": began, "after": after, "got": got, "beside": beside})
    finally:
        if failures and os.path.exists(desk.log_path):
            print("--- %s\n%s" % (desk.log_path, open(desk.log_path, errors="replace").read()[-4000:]), flush=True)
        desk.stop()


def gtk_window(desk, root, heard):
    """A GTK 4 window that takes files and text and writes what it got into `heard`, with the GTK
    unpacked in `root` (desktop/compositor/test/toolkits/fetch.sh). The process and its window."""
    lib = os.path.join(root, "usr/lib64")
    with open(os.path.join(root, "libdirs")) as f:
        more = f.read().split()
    before = desk.windows()
    env = dict(os.environ, **desk.environment(), GDK_BACKEND="wayland", GSK_RENDERER="cairo", GTK_A11Y="none", NO_AT_BRIDGE="1",
               LD_LIBRARY_PATH=":".join([lib] + more), PYTHONPATH=":".join(glob.glob(os.path.join(root, "usr/lib*/python3*/site-packages"))),
               GI_TYPELIB_PATH=os.path.join(lib, "girepository-1.0"), XDG_DATA_DIRS=os.path.join(root, "usr/share") + ":/usr/share",
               GSETTINGS_SCHEMA_DIR=os.path.join(root, "usr/share/glib-2.0/schemas"), HOME=desk.work)
    with open(heard, "w") as out:
        target = subprocess.Popen(["python3", os.path.join(HERE, "drag_target_gtk.py")], env=env, stdout=out, stderr=subprocess.STDOUT)
    return target, desk.opened(before)


def gtk(desk, root, file):
    """The same row on a GTK 4 window."""
    heard = os.path.join(desk.work, "gtk.txt")
    target, taking = gtk_window(desk, root, heard)
    try:
        source = desk.app("dragOut", "360x640")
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
    for letter in "tgl":
        for key in "abcd":
            with open(os.path.join(work, f"{letter}-{key}"), "w") as f:
                f.write("dragged\n")
    desk = None
    try:
        desk = Desk(work)
        ours(desk, file)
        too_many(desk)
        panel(work)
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
