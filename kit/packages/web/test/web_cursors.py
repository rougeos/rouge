#!/usr/bin/env python3
"""Every CSS cursor over a real page, under our compositor, is our own cursor of that name (T3006).

A page with one box for every `cursor` value, in the real engine (test/app/webCursors.tsx), with real
pointer input from the compositor's test input. For each box the compositor is asked which of our
cursors it shows, and its picture of the screen must hold that cursor from our theme, its hot spot on
the pointer's pixel, at scale 1 and 2. Then from the page to the window and back, with no old shape
left, and a page that changes its cursor under a still pointer.

The cases are the CSS values and say nothing of the engine: another engine's program, named by
KIT_WEB_ENGINE, runs the same check.

Needs the native module with web views, the engine's program and our compositor with its test hooks
(KIT_COMPOSITOR, or target/compositor/rouge-compositor). Linux only.

    KIT_WEB_ENGINE=…/kit-web-engine python3 packages/web/test/web_cursors.py     # after building the app

No run of the workflow has the engine: test/web_cursors.sh builds it and runs this, in a hosted job.
Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import base64, http.server, math, os, signal, struct, subprocess, sys, tempfile, threading, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402
from png import packed  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "webCursors.mjs")
THEME = os.path.abspath(os.path.join(KIT, "..", "desktop", "cursor-theme", "rouge"))
# The theme's nominal size at each scale.
SIZES = {1: 24, 2: 48}
# Every value of CSS's `cursor` and our cursor it is (desktop/compositor/docs/cursors.md); None: no pointer.
CSS = {
    "auto": "default", "default": "default", "none": None, "context-menu": "context-menu", "help": "help",
    "pointer": "pointer", "progress": "progress", "wait": "wait", "cell": "cell", "crosshair": "crosshair",
    "text": "text", "vertical-text": "vertical-text", "alias": "alias", "copy": "copy", "move": "move",
    "no-drop": "not-allowed", "not-allowed": "not-allowed", "grab": "grab", "grabbing": "grabbing",
    "e-resize": "ew-resize", "n-resize": "ns-resize", "ne-resize": "nesw-resize", "nw-resize": "nwse-resize",
    "s-resize": "ns-resize", "se-resize": "nwse-resize", "sw-resize": "nesw-resize", "w-resize": "ew-resize",
    "ew-resize": "ew-resize", "ns-resize": "ns-resize", "nesw-resize": "nesw-resize", "nwse-resize": "nwse-resize",
    "col-resize": "ew-resize", "row-resize": "ns-resize", "all-scroll": "move", "zoom-in": "zoom-in",
    "zoom-out": "zoom-out",
}
GROUND = "#3355aa"


def picture_url():
    """A page's own cursor picture: a red square of 16 pixels."""
    chunk = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    rows = (b"\0" + b"\xff\0\0\xff" * 16) * 16
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 16, 16, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")
    return "data:image/png;base64," + base64.b64encode(png).decode()


# The other boxes: (id, what is in it, its style, our cursor there, whether the picture is looked at).
OTHERS = (
    ("auto-text", "words words words words words words words words", "", "text", False),
    ("auto-link", "<a href='#x' style='display:block;width:88px;height:68px'></a>", "", "pointer", True),
    ("auto-field", "<input style='display:block;width:100%;height:68px;border:0;padding:0;outline:0;background:#3355aa'>", "", "text", True),
    # A picture that cannot be loaded: the page's next choice, as CSS says.
    ("url-missing", "", "cursor:url(/nothing.png), pointer", "pointer", True),
    # A picture that can: not taken over yet, so our arrow, and never the engine's drawing of anything.
    ("url-own", "", f"cursor:url({picture_url()}), pointer", "default", True),
)
BOXES = [(css, "", f"cursor:{css}", ours, True) for css, ours in CSS.items()] + list(OTHERS)
# Boxes whose cursor goes back and forth while the pointer is on them: (id, the two values).
TURNING = (("still", "wait", "zoom-in"), ("still-none", "none", "help"))


def page():
    cells = []
    ids = [b[0] for b in BOXES] + [t[0] for t in TURNING]
    for n, name in enumerate(ids):
        body, style = next(((b[1], b[2]) for b in BOXES if b[0] == name), ("", ""))
        cells.append(f"<div id='{name}' style='position:absolute;left:{n % 8 * 90 + 1}px;top:{n // 8 * 76 + 4}px;"
                     f"width:88px;height:68px;overflow:hidden;background:{GROUND};color:#fff;{style}'>{body}</div>")
    turning = "".join(f"turn('{i}', '{a}', '{b}');" for i, a, b in TURNING)
    return f"""<!doctype html><meta charset="utf-8"><body style="margin:0;height:100vh;overflow:hidden;background:{GROUND};font:14px sans-serif">
{''.join(cells)}<script>
addEventListener("mouseover", e => {{ const box = e.target.closest("div"); document.title = box ? box.id : "body"; }});
function turn(id, one, other) {{
  const box = document.getElementById(id);
  let timer, n = 0;
  box.style.cursor = one;
  box.onmouseenter = () => {{ timer = setInterval(() => {{ box.style.cursor = ++n % 2 ? other : one; }}, 700); }};
  box.onmouseleave = () => {{ clearInterval(timer); n = 0; box.style.cursor = one; }};
}}
{turning}
document.title = "ready";
</script>"""


class Server(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = page().encode() if self.path == "/" else b""
        self.send_response(200 if body else 404)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


def frames_of(kind, size):
    """The theme's pictures of `kind` at the nominal `size`: (width, height, hot x, hot y, its ARGB bytes)."""
    with open(os.path.join(THEME, "cursors", kind), "rb") as f:
        d = f.read()
    u = lambda at: struct.unpack_from("<I", d, at)[0]
    found = []
    for k in range(u(12)):
        if u(16 + 12 * k + 4) == size:
            at = u(16 + 12 * k + 8)
            w, h, x, y = (u(at + i) for i in (16, 20, 24, 28))
            found.append((w, h, x, y, d[at + 36:at + 36 + w * h * 4]))
    return found


class Screen:
    """The compositor's picture: pixels by their place."""

    def __init__(self, ctl):
        _, self.channels, self.rows = packed(ask(ctl, {"cmd": "picture"})["png"])

    def at(self, x, y):
        return tuple(self.rows[y][x * self.channels:x * self.channels + 3])

    def off_by(self, frame, px, py, ground):
        """How many pixels of `frame`, its hot spot at (px, py) over `ground`, are not in the picture."""
        w, h, hx, hy, data = frame
        wrong = 0
        for y in range(h):
            for x in range(w):
                b, g, r, a = data[(y * w + x) * 4:(y * w + x) * 4 + 4]
                got = self.at(px - hx + x, py - hy + y)
                wrong += any(abs(got[i] - (c + ground[i] * (255 - a) / 255)) > 3 for i, c in enumerate((r, g, b)))
        return wrong

    def untouched(self, px, py, scale, ground):
        """How many pixels around (px, py), where any of our cursors would be, are not the ground's."""
        return sum(any(abs(a - b) > 3 for a, b in zip(self.at(x, y), ground))
                   for y in range(py - 14 * scale, py + 38 * scale) for x in range(px - 14 * scale, px + 26 * scale))


class Run:
    def __init__(self, app, ctl, scale):
        self.app, self.ctl, self.scale = app, ctl, scale
        [self.window] = [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w.get("mapped")]
        x, y, _, _ = find(app.tree(), "page")["bounds"]
        self.page = (self.window["x"] + x, self.window["y"] + y)
        self.ids = [b[0] for b in BOXES] + [t[0] for t in TURNING]

    def box(self, name):
        """The middle of a box of the page, on the screen; `blank` is the page beside its boxes."""
        if name == "blank":
            return (self.page[0] + 360, self.page[1] + 510)
        n = self.ids.index(name)
        return (self.page[0] + n % 8 * 90 + 45, self.page[1] + n // 8 * 76 + 38)

    def native(self, id):
        x, y, w, h = find(self.app.tree(), id)["bounds"]
        return (self.window["x"] + x + w / 2, self.window["y"] + y + h / 2)

    def move(self, point):
        answer = ask(self.ctl, {"cmd": "test_motion", "x": point[0], "y": point[1]})
        if not answer.get("ok"):
            raise RuntimeError(f"the compositor refused a motion: {answer}")
        return answer["cursor"]

    def to(self, point, want, timeout=6):
        """The pointer at `point` until the compositor shows `want` there: whether it did, and every
        shape it showed on the way, in order."""
        seen = []
        end = time.monotonic() + timeout
        while True:
            got = self.move(point)
            if not seen or seen[-1] != got:
                seen.append(got)
            if got == want or time.monotonic() > end:
                return got == want, seen
            time.sleep(0.02)

    def watch(self, point, seconds=0.8):
        """The pointer moved to `point` and left there: every shape shown for `seconds`, in order."""
        seen = []
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            got = self.move(point)
            if not seen or seen[-1] != got:
                seen.append(got)
            time.sleep(0.01)
        return seen

    def button(self, point, state):
        answer = ask(self.ctl, {"cmd": "test_button", "x": point[0], "y": point[1], "state": state, "still": True})
        if not answer.get("ok"):
            raise RuntimeError(f"the compositor refused a button: {answer}")

    def pixels(self, point):
        return Screen(self.ctl), math.floor(point[0] * self.scale + 0.5), math.floor(point[1] * self.scale + 0.5)

    def shows(self, kind, point, timeout=3):
        """Whether the screen has our `kind` with its hot spot at `point` (None: no pointer at all);
        and how many pixels are off."""
        seen = []

        def look():
            screen, px, py = self.pixels(point)
            ground = screen.at(px - 30 * self.scale, py)
            if kind is None:
                seen.append(screen.untouched(px, py, self.scale, ground))
            else:
                seen.append(min(screen.off_by(f, px, py, ground) for f in frames_of(kind, SIZES[self.scale])))
            return seen[-1] == 0

        ok = bool(wait_for(look, timeout, 0.05))
        return ok, seen[-1]

    def kind_at(self, point, kinds):
        """Which of `kinds` the screen has at `point` now, without moving the pointer."""
        screen, px, py = self.pixels(point)
        ground = screen.at(px - 30 * self.scale, py)
        for kind in kinds:
            if kind is None:
                if screen.untouched(px, py, self.scale, ground) == 0:
                    return None
            elif any(screen.off_by(f, px, py, ground) == 0 for f in frames_of(kind, SIZES[self.scale])):
                return kind
        return "?"


def cases(run):
    at = f"{run.scale}x"
    for name, _, _, want, looks in BOXES:
        # The engine's last word is the arrow (the blank page), and the window's own shape is another:
        # neither can stand in for what this box asks.
        run.to(run.box("blank"), "default")
        park = ("n-text", "text") if want == "grab" else ("n-grab", "grab")
        parked, _ = run.to(run.native(park[0]), park[1])
        point = run.box(name)
        named, seen = run.to(point, want)
        there = wait_for(lambda: out(run.app, "title") == name, 5)
        if want == "default":
            time.sleep(0.5)
            named = run.move(point) == want
        drawn, off = run.shows(want, point) if looks else (True, None)
        shown = run.move(point)
        print(f"MEASURE cursor {at} {name}: {shown or 'no pointer'}", flush=True)
        check(f"web.cursor.{name}.{at}", parked and there and named and drawn,
              {"want": want, "shown": shown, "on the way": seen, "pixels off": off, "page says": out(run.app, "title")})


def crossings(run):
    """From the page to the window and back: what is shown goes straight to what is under the pointer.
    For the moment it takes the page to answer a motion, what was there before may stay, or the arrow;
    any other shape on the way is an old one of the page's coming back."""
    at = f"{run.scale}x"
    steps = (
        # (name, where to, our cursor there, the button)
        ("start", ("box", "wait"), "wait", None),
        ("to-window-plain", ("native", "n-plain"), "default", None),
        ("back-to-blank", ("box", "blank"), "default", None),
        ("page", ("box", "grabbing"), "grabbing", None),
        ("to-window-text", ("native", "n-text"), "text", None),
        ("back-to-another", ("box", "cell"), "cell", None),
        ("to-window-grab", ("native", "n-grab"), "grab", None),
        ("back-to-the-same", ("box", "cell"), "cell", None),
        ("outside-the-window", ("outside", None), "default", None),
        ("in-again-to-blank", ("box", "blank"), "default", None),
        ("page-again", ("box", "none"), None, None),
        ("from-hidden-to-window", ("native", "n-plain"), "default", None),
        ("back-to-hidden", ("box", "none"), None, None),
        ("from-hidden-to-page", ("box", "crosshair"), "crosshair", None),
        # A button held from the page: its shape stays beside it, until the button lets go there.
        ("held-on-the-page", ("box", "grab"), "grab", "press"),
        ("held-beside-the-page", ("native", "n-plain"), "grab", None),
        ("let-go-beside-the-page", ("native", "n-plain"), "default", "release"),
        ("back-after-letting-go", ("box", "cell"), "cell", None),
    )
    last = "default"
    for name, (kind, which), want, button in steps:
        point = run.box(which) if kind == "box" else run.native(which) if kind == "native" else (run.window["x"] + run.window["width"] + 40, 40)
        if button == "release":
            run.button(point, button)
        seen = run.watch(point)
        if button == "press":
            run.button(point, button)
            seen += run.watch(point, 0.3)
        drawn, off = run.shows(want, point) if kind != "outside" else (True, None)
        old = [s for s in seen if s not in (want, last, "default")]
        check(f"web.cursor.cross.{name}.{at}", seen[-1] == want and drawn and not old,
              {"want": want, "on the way": seen, "pixels off": off})
        print(f"MEASURE cursor {at} cross {name}: before {last}, on the way {seen}", flush=True)
        last = want


def still(run):
    at = f"{run.scale}x"
    for name, one, other in TURNING:
        kinds = (CSS[one], CSS[other])
        point = run.box(name)
        run.to(run.box("blank"), "default")
        run.to(run.native("n-grab"), "grab")
        run.move(point)
        seen = set()
        end = time.monotonic() + 8
        # The screen alone is read: the pointer does not move.
        while time.monotonic() < end and seen != set(kinds):
            kind = run.kind_at(point, kinds)
            if kind != "?":
                seen.add(kind)
            time.sleep(0.1)
        check(f"web.cursor.{name}.{at}", seen == set(kinds), {"want": list(kinds), "seen": list(seen)})


def at_scale(scale, base, work):
    rt = os.path.join(work, f"rt{scale}")
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    name = f"kit-web-cursor-{scale}"
    with open(log_path, "w") as log:
        comp = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", f"{1000 * scale}x{800 * scale}", "--scale", str(scale), "--renderer", "pixman",
             "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "none", "--cursor-theme", THEME],
            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
        app = None
        try:
            ctl = os.path.join(rt, name + ".control")
            if not wait_for(lambda: os.path.exists(ctl), 15):
                raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-2000:])
            token = ask(ctl, {"cmd": "test_token"})["token"]
            app = App(bundle=BUNDLE, size="760x700", painter="shipped", n=40 + scale, cwd=KIT, args=("--title-bar", "hidden"),
                      env=dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=name, XDG_ACTIVATION_TOKEN=token, WEB_START=f"{base}/",
                               KIT_WEB_ENGINE_ERRORS="1"))
            app.wait_first_frame(60)
            app.wait_sockets()
            if not wait_for(lambda: out(app, "title") == "ready", 60):
                raise RuntimeError(f"the page did not load: {out(app, 'title')!r}\n" + open(app.err_path, errors="replace").read()[-3000:])
            run = Run(app, ctl, scale)
            # Moved until the page is drawn and hears the pointer.
            if not wait_for(lambda: run.move(run.box("pointer")) == "pointer" and out(app, "title") == "pointer", 30, 0.3):
                print(open(app.err_path, errors="replace").read()[-3000:], flush=True)
                check(f"web.cursor.start.{scale}x", False, {"title": out(app, "title"), "window": run.window, "page": run.page})
            cases(run)
            crossings(run)
            still(run)
        finally:
            if app:
                app.stop()
            comp.send_signal(signal.SIGTERM)
            try:
                comp.wait(10)
            except subprocess.TimeoutExpired:
                comp.kill()


def main():
    if not os.path.exists(COMPOSITOR) or not os.environ.get("KIT_WEB_ENGINE"):
        print(f"UNJUDGED web.cursor: needs our compositor ({COMPOSITOR}) and the engine's program (KIT_WEB_ENGINE)", flush=True)
        return 0
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Server)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_port}"
    with tempfile.TemporaryDirectory(prefix="kit-web-cursor-") as work:
        for scale in SIZES:
            at_scale(scale, base, work)
    print(f"web.cursor: {len(failures)} failed", flush=True)
    return min(len(failures), 100)


sys.exit(main())
