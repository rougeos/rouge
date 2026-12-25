#!/usr/bin/env python3
"""T1550 trial, never landed: what a press held on a menu's trigger does today, in a window and in a
surface of its own, with the client's Wayland messages."""
import os, re, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import overlay_surfaces as ovs  # noqa: E402
from kitapp import CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402
from pixels import pixel, png_rows  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

# The app's own wire messages, with the overlay app's.
_App = ovs.App
ovs.App = lambda **kw: _App(**{**kw, "env": {**kw["env"], "WAYLAND_DEBUG": "1"}})

DONE = []


def say(*a):
    print(*a, flush=True)


def send(ctl, **cmd):
    r = ask(ctl, cmd)
    if not r.get("ok", True):
        raise RuntimeError(f"{cmd}: {r}")
    return r


class Rig:
    """One session: where the app's log is, how to read its tree and what it picked."""

    def __init__(self, ctl, log, tree, origin, picked):
        self.ctl, self.log, self.tree, self.origin, self.picked = ctl, log, tree, origin, picked

    def text(self):
        return open(self.log, errors="replace").read()

    def centre(self, key):
        o, b = self.origin(), find(self.tree(), key)["bounds"]
        return (o[0] + b[0] + b[2] / 2, o[1] + b[1] + b[3] / 2)

    def rows(self):
        """The open menu's rows: label, then its box on the screen."""
        o = self.origin()
        return [(n.get("label"), [o[0] + n["bounds"][0], o[1] + n["bounds"][1], n["bounds"][2], n["bounds"][3]])
                for n in ovs.walk(self.tree()) if n.get("role") in ("menuitem", "option")]

    def open_ids(self):
        state = {}
        for m in re.finditer(r"kit: overlay-(?:step id=(\d+) opened|closed id=(\d+)|dismissed id=(\d+))", self.text()):
            state[m.group(1) or m.group(2) or m.group(3)] = bool(m.group(1))
        return [k for k, v in state.items() if v]

    def is_open(self):
        if self.open_ids():
            return True
        return bool(self.rows())

    def lit(self):
        """The rows drawn unlike the others, from the screen: a pixel at each row's start."""
        rows = self.rows()
        if not rows:
            return "no rows"
        img = png_rows(send(self.ctl, cmd="picture")["png"])
        got = [(label, tuple(pixel(img, int(b[0] + 4), int(b[1] + b[3] / 2)))) for label, b in rows]
        usual = max(set(c for _, c in got), key=[c for _, c in got].count)
        return [label for label, c in got if c != usual]

    def button(self, p, state):
        send(self.ctl, cmd="test_button", x=p[0], y=p[1], state=state)

    def glide(self, p0, p1, step=3):
        n = max(1, int(((p1[0] - p0[0]) ** 2 + (p1[1] - p0[1]) ** 2) ** 0.5 / step) + 1)
        for i in range(1, n + 1):
            send(self.ctl, cmd="test_motion", x=p0[0] + (p1[0] - p0[0]) * i / n, y=p0[1] + (p1[1] - p0[1]) * i / n)
            time.sleep(0.01)
        return p1


WIRE = re.compile(r"t1550:|kit: overlay-window-|wl_keyboard#\d+\.(?:enter|leave)|wl_pointer|xdg_popup|get_popup|get_toplevel|get_layer_surface|get_xdg_surface|kit: overlay-(?:step id=\d+ opened|closed|dismissed|placed)|shell-menus: picked")


def wire(text):
    """The telling lines of a stretch of the log, runs of motions and frames folded."""
    out, last, n = [], None, 0
    for l in text.splitlines():
        if not WIRE.search(l):
            continue
        kind = None
        if "wl_pointer" in l:
            if re.search(r"\.frame\b|set_cursor|set_shape", l):
                continue
            if re.search(r"\.motion\b", l):
                kind = "motion"
        l = re.sub(r"^.*?\.mjs`: ", "", l.strip())
        if kind and kind == last:
            n += 1
            out[-1] = f"{out[-1].split('  (x')[0]}  (x{n}, last: {l.split('.motion', 1)[-1][:80]})"
            continue
        last, n = kind, 1
        out.append(l[:260])
    return out


def step(rig, name, what):
    """Runs `what`, then says what came of it and what went over the wire meanwhile."""
    say(f"\n=== {name}")
    at = len(rig.text())
    before = rig.picked()
    try:
        what()
    except Exception as e:
        say(f"ERROR {type(e).__name__}: {e}")
        # A button left held would spoil the next one.
        rig.button((600, 600), "release")
    time.sleep(0.6)
    after = rig.picked()
    say(f"RESULT {name}: picked {before} -> {after}; open={rig.is_open()} popups={rig.open_ids()}")
    for l in wire(rig.text()[at:]):
        say("  | " + l)
    DONE.append(name)
    # Closed for the next one.
    for _ in range(3):
        if rig.is_open():
            send(rig.ctl, cmd="test_key", code=ovs.ESC)
            time.sleep(0.4)


def held(rig, trigger, target, release=True):
    """Press on the trigger, wait, glide to `target(rows)` with the button down, let go there."""
    p = rig.centre(trigger)
    send(rig.ctl, cmd="test_motion", x=p[0], y=p[1])
    time.sleep(0.3)
    rig.button(p, "press")
    time.sleep(0.5)
    rows = rig.rows()
    say(f"  press at {p}: rows {[(l, [round(v) for v in b]) for l, b in rows]} lit {rig.lit()}")
    q = target(rows)
    for way in q if isinstance(q, list) else [q]:
        p = rig.glide(p, way)
        time.sleep(0.3)
        say(f"  held at ({p[0]:.0f}, {p[1]:.0f}): lit {rig.lit()} open={rig.is_open()} popups={rig.open_ids()}")
    if release:
        rig.button(p, "release")


def mid(b):
    return (b[0] + b[2] / 2, b[1] + b[3] / 2)


def click(rig, trigger):
    p = rig.centre(trigger)
    send(rig.ctl, cmd="test_motion", x=p[0], y=p[1])
    time.sleep(0.3)
    rig.button(p, "press")
    time.sleep(0.2)
    rig.button(p, "release")
    time.sleep(0.5)
    say(f"  after the click: open={rig.is_open()} popups={rig.open_ids()}")


def gestures(rig, path, trigger, away):
    step(rig, f"{path}: held to the third item", lambda: held(rig, trigger, lambda rows: mid(rows[2][1])))
    step(rig, f"{path}: held into the menu, released outside", lambda: held(rig, trigger, lambda rows: [mid(rows[2][1]), away]))
    step(rig, f"{path}: a click", lambda: click(rig, trigger))


def overlay_app(work, surfaces):
    path = "surface" if surfaces else "window"
    comp, log, log_path, ctl, a = ovs.session(work, surfaces)
    try:
        w = ovs.window(ctl)
        rig = Rig(ctl, a.err_path, a.tree, lambda: (w["x"], w["y"]), lambda: ovs.readout(a, "out-picked"))
        away = (w["x"] + w["width"] + 200, w["y"] + 40)
        gestures(rig, f"(b) window menu, {path}", "edge", away)
        gestures(rig, f"(c) select, {path}", "edge-select", away)
    finally:
        ovs.end(comp, log, log_path, a, "t1550-" + path)


def bar(work):
    rt = os.path.join(work, "bar")
    os.mkdir(rt, 0o700)
    inspect = Inspect(inspect_path(os.path.join(rt, "bar.sock")))
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SHELL="1", KIT_OVERLAY_TRACE="1",
               KIT_INSPECT=inspect.path, DO_NOT_TRACK="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "KIT_OVERLAY_SURFACES", "SHELL_TEST_STATE"):
        env.pop(k, None)
    log_path = os.path.join(rt, "compositor.log")
    ctl = os.path.join(rt, "t1550.control")
    bundle = os.path.join(HERE, "app", "dist", "shell_menus.mjs")
    with open(log_path, "w") as log:
        comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "t1550",
                                 "--control", "--no-shell-folders", "--shell", f"env WAYLAND_DEBUG=1 {NODE} {CLI} start --bundle {bundle}"],
                                cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        if not (wait_for(lambda: os.path.exists(ctl), 15) and wait_for(lambda: "shell_menus" and find(inspect.tree(), "status") is not None, 40)):
            raise RuntimeError("no bar: " + open(log_path, errors="replace").read()[-2000:])
        time.sleep(1)
        picks = lambda: re.findall(r"shell-menus: picked=(\S+)", open(log_path, errors="replace").read())
        rig = Rig(ctl, log_path, inspect.tree, lambda: (0, 0), lambda: (len(picks()), picks()[-1:]))
        away = (700, 400)
        file, edit = "bar-file", "bar-edit"
        gestures(rig, "(a) the bar's File", file, away)
        step(rig, "(a) the bar's File: held to the next title, then its third item",
             lambda: held(rig, file, lambda rows: rig.centre(edit), release=False) or slide_on(rig))
        gestures(rig, "(a) the bar's Status (not a menu bar's)", "status", away)
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()


def slide_on(rig):
    """The button still down on the next title: down to the third item of what is open, and let go."""
    time.sleep(0.3)
    rows = rig.rows()
    say(f"  on the next title: rows {[l for l, _ in rows]}")
    q = mid(rows[2][1])
    rig.glide((q[0], 14), q)
    time.sleep(0.3)
    say(f"  held at the third row: lit {rig.lit()}")
    rig.button(q, "release")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        say("FAIL no compositor")
        return 1
    with tempfile.TemporaryDirectory(prefix="t1550-", dir="/tmp") as work:
        for name, run in (("window", lambda: overlay_app(work, False)), ("surface", lambda: overlay_app(work, True)), ("bar", lambda: bar(work))):
            try:
                run()
            except Exception as e:
                say(f"ERROR {name}: {type(e).__name__}: {e}")
    say(f"DONE {len(DONE)} gestures")
    return 0


if __name__ == "__main__":
    sys.exit(main())
