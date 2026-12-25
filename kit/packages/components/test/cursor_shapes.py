"""The pointer's shape on our compositor (the `cursor-*` classes; T100), as the app asks for it
through cursor-shape: the requests of the app's own tracing (WAYLAND_DEBUG=client), with real
pointer input from the compositor's test input, in test/app/cursorShapes.tsx:

- each kind's box asks for its shape (context-menu and vertical-text ask for the arrow: the
  renderer's element has no such shape); `none` sets a cursor picture of its own;
- inside an element that names a shape, one that names none has it (a box, a button), one that
  names its own keeps it, a text field and selectable text keep the I-beam, a link in text the hand;
- with the pointer resting on a box, a change of state (checked, disabled, dark) changes the
  shape without a move;
- through a drag that began on an element, and through a table column's edge, the shape stays
  until the button lets go.

Before each point the pointer rests on a spot with another shape, whose own shape is checked: a
point whose shape did not arrive cannot pass. The compositor's binary as for the painter's check
(painter.py): KIT_COMPOSITOR, or target/compositor/rouge-compositor; without one an UNJUDGED line,
except on arm64 in the workflow, where a missing one is a FAIL.

Linux:

    python3 packages/components/test/cursor_shapes.py     # after building test/app/cursorShapes.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "cursorShapes.mjs")
# cursor-shape-v1's numbers.
SHAPE = {"default": 1, "context-menu": 2, "help": 3, "pointer": 4, "progress": 5, "wait": 6, "cell": 7, "crosshair": 8,
         "text": 9, "vertical-text": 10, "alias": 11, "copy": 12, "move": 13, "not-allowed": 15, "grab": 16,
         "grabbing": 17, "ew-resize": 26, "ns-resize": 27, "nesw-resize": 28, "nwse-resize": 29, "col-resize": 30,
         "row-resize": 31, "zoom-in": 33, "zoom-out": 34}
# What each kind's box asks for. The renderer's element has no context-menu or vertical-text.
ASKS = dict(SHAPE, **{"context-menu": 1, "vertical-text": 1, "none": "own"})
# A request that sets the pointer's shape, in either library's way of writing it.
SET = re.compile(r"->\s+(?:wp_cursor_shape_device_v1[@#]\d+\.set_shape\(\d+, (\d+)\)|wl_pointer[@#]\d+\.set_cursor\(\d+, (\w+))")


def start(work):
    rt = os.path.join(work, "rt")
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", "1000x800", "--scale", "1", "--renderer", "pixman",
         "--socket", "kit-cursor", "--control", "--no-shell-folders", "--wallpaper", "none"],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, "kit-cursor.control")
    if not wait_for(lambda: os.path.exists(ctl), 15):
        raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-2000:])
    return comp, log, log_path, rt, ctl


class Pointer:
    """The compositor's test input over the app's window, and what the app asked since."""

    def __init__(self, app, ctl):
        self.app, self.ctl = app, ctl
        [self.window] = [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w.get("mapped")]

    def send(self, req):
        answer = ask(self.ctl, req)
        if not answer.get("ok"):
            raise RuntimeError(f"the compositor refused {req}: {answer}")
        return answer

    def at(self, id, dx=0.5, dy=0.5):
        """A point of the element `id`, on the output; it lies in the window."""
        x, y, w, h = find(self.app.tree(), id)["bounds"]
        px, py = x + w * dx, y + h * dy
        assert 0 <= px < self.window["width"] and 0 <= py < self.window["height"], (id, px, py, self.window)
        return self.window["x"] + px, self.window["y"] + py

    def move(self, point):
        answer = self.send({"cmd": "test_motion", "x": point[0], "y": point[1]})
        assert answer["client"], (point, answer)

    def button(self, point, state):
        self.send({"cmd": "test_button", "x": point[0], "y": point[1], "state": state, "still": True})

    def mark(self):
        return os.path.getsize(self.app.err_path)

    def asked(self, since=0):
        """The last shape asked for since that place in the app's log: a number, "own" for a
        cursor surface of the app's, or None when nothing was asked."""
        with open(self.app.err_path, errors="replace") as f:
            f.seek(since)
            got = [m for m in map(SET.search, f) if m]
        return None if not got else int(got[-1][1]) if got[-1][1] else "own"

    def shape(self, want, since=0, timeout=3):
        wait_for(lambda: self.asked(since) == want, timeout, 0.05)
        return self.asked(since)

    def rest(self, want):
        """The pointer on a spot whose shape is not `want`; whether that spot's shape arrived."""
        spot, shape = ("bg", 1) if want != 1 else ("k-crosshair", SHAPE["crosshair"])
        self.move(self.at(spot))
        return self.shape(shape) == shape

    def over(self, name, id, want, dx=0.5, dy=0.5):
        rested = self.rest(want)
        since = self.mark()
        self.move(self.at(id, dx, dy))
        got = self.shape(want, since)
        check(name, rested and got == want, {"element": id, "want": want, "got": got, "rested": rested})


def run(work):
    comp, log, log_path, rt, ctl = start(work)
    app = None
    try:
        token = ask(ctl, {"cmd": "test_token"})["token"]
        env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="kit-cursor", XDG_ACTIVATION_TOKEN=token, WAYLAND_DEBUG="client")
        app = App(bundle=BUNDLE, size="900x700", n=30, env=env, cwd=KIT, args=("--title-bar", "hidden"))
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        p = Pointer(app, ctl)

        for kind, want in ASKS.items():
            p.over(f"cursor.kind.{kind}", f"k-{kind}", want)

        help_ = SHAPE["help"]
        # The parent's own padding, then what is inside it.
        p.over("cursor.inherit.parent", "parent", help_, dx=0.004)
        for id, want in (("i-plain", help_), ("i-button", help_), ("i-own", SHAPE["copy"]), ("i-default", 1),
                         ("i-field", SHAPE["text"]), ("i-selectable", SHAPE["text"]), ("i-link", SHAPE["pointer"])):
            p.over(f"cursor.inherit.{id}", id, want)
        for id, want in (("o-button", 1), ("o-field", SHAPE["text"]), ("o-selectable", SHAPE["text"]), ("o-link", SHAPE["pointer"])):
            p.over(f"cursor.alone.{id}", id, want)

        # A state flipped by assistive technology's press: the pointer rests where it is.
        for name, id, off, on in (("checked", "c-checked", SHAPE["grab"], SHAPE["grabbing"]),
                                  ("disabled", "c-disabled", SHAPE["pointer"], SHAPE["not-allowed"]),
                                  ("dark", "c-dark", SHAPE["cell"], SHAPE["copy"])):
            p.over(f"cursor.rest.{name}.before", id, off)
            for step, want in (("on", on), ("off", off)):
                since = p.mark()
                app.inspect.act("toggle")
                got = p.shape(want, since)
                check(f"cursor.rest.{name}.{step}", got == want, {"want": want, "got": got})

        # A drag: the button held on the element, the pointer on a spot that asks for the arrow.
        for name, id, want in (("held", "d-grab", SHAPE["grab"]), ("column", "t-resize-name", SHAPE["col-resize"])):
            p.over(f"cursor.drag.{name}.over", id, want)
            start_ = p.at(id)
            away = p.at("bg") if name == "held" else (start_[0] + 60, start_[1] - 40)
            p.button(start_, "press")
            since = p.mark()
            p.move(away)
            time.sleep(0.5)
            app.inspect.idle(3)
            got = p.asked(since)
            check(f"cursor.drag.{name}.kept", got in (None, want), {"want": want, "asked_while_held": got})
            since = p.mark()
            p.button(away, "release")
            got = p.shape(1, since)
            check(f"cursor.drag.{name}.released", got == 1, {"want": 1, "got": got})
    finally:
        if app:
            app.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "cursor")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))
        if app:
            shutil.copy(app.err_path, os.path.join(saved, "app.err"))


if not os.path.exists(COMPOSITOR):
    if os.environ.get("CI") and os.uname().machine == "aarch64":
        check("cursor.compositor", False, f"no compositor at {COMPOSITOR}")
    else:
        print(f"UNJUDGED cursor.compositor: no compositor at {COMPOSITOR}", flush=True)
else:
    with tempfile.TemporaryDirectory(prefix="kit-cursor-") as work:
        run(work)
sys.exit(len(failures))
