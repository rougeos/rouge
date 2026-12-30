"""Our cursors from the theme on the image, while no painter has them to give (T2741; theme_cursor.rs):
with no painter at all, as on the sign-in screen, the arrow over nothing and the shapes a client names are
the theme's own pixels, at scale 1, 1.5 and 2, and the busy cursors turn; a painter that has died leaves what
it painted, and the theme gives what it never did; a theme that cannot be read leaves the built-in arrow.

Each was seen red with `Comp::cursor_themed` giving nothing."""

import math
import os
import signal
import struct
import time

SECONDS = (18, 22)
THEME = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "cursor-theme", "rouge"))
WINDOW = (0x33, 0x55, 0xAA)


def frames_of(kind, size):
    """The theme's pictures of `kind` at the nominal `size`: (width, height, hot x, hot y, its ARGB bytes)."""
    with open(os.path.join(THEME, "cursors", kind), "rb") as f:
        d = f.read()
    u = lambda at: struct.unpack_from("<I", d, at)[0]
    out = []
    for k in range(u(12)):
        nominal, pos = u(16 + 12 * k + 4), u(16 + 12 * k + 8)
        if nominal == size:
            w, h, x, y = (u(pos + i) for i in (16, 20, 24, 28))
            out.append((w, h, x, y, d[pos + 36:pos + 36 + w * h * 4]))
    return out


def off_by(hc, rows, frame, px, py, under):
    """How many pixels of `frame`, its hot spot at the pixel (px, py) over the color `under`, are not in the picture."""
    w, h, hx, hy, data = frame
    wrong = 0
    for y in range(h):
        for x in range(w):
            b, g, r, a = data[(y * w + x) * 4:(y * w + x) * 4 + 4]
            want = [c + u * (255 - a) / 255 for c, u in zip((r, g, b), under)]
            got = hc.pixel(rows, px - hx + x, py - hy + y)
            wrong += any(abs(g_ - w_) > 3 for g_, w_ in zip(got[:3], want))
    return wrong


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-theme-cursor")
    os.mkdir(rt, 0o700)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2741)")

    def shows(ctl, kinds, scale, x, y, under, within=3):
        """Whether the pointer at (x, y), in points, is a picture of the theme's `kinds` over `under`; and what was off."""
        px, py = math.floor(x * scale + 0.5), math.floor(y * scale + 0.5)
        size = {1: 24, 1.5: 36, 2: 48}[scale]
        seen = {}

        def look():
            rows = hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]
            for kind in kinds:
                seen[kind] = min(off_by(hc, rows, f, px, py, under) for f in frames_of(kind, size))
            return min(seen.values()) == 0

        return bool(hc.wait_for(look, within, 0.05)), seen

    # No painter.
    for scale in (1, 1.5, 2):
        at = f"no painter, at {scale}x"
        args = ("--no-shell-folders", "--cursor-theme", THEME) + (("--scale", str(scale)) if scale != 1 else ())
        comp, ctl, cenv, log = hc.start(renderer, target, rt, f"{renderer}-theme{scale}", env, args)
        pr = None
        try:
            lw, lh = int(hc.SIZE[0] / scale), int(hc.SIZE[1] / scale)
            move = lambda x, y: hc.ask(ctl, {"cmd": "test_motion", "x": x, "y": y})
            move(lw - 40, lh - 40)
            ok, seen = shows(ctl, ["default"], scale, lw - 40, lh - 40, hc.BG)
            say(ok, f"{at}: over nothing, our arrow from the theme: pixels off {seen}")
            pr = hc.Probe(target, cenv)
            pr("toplevel 300 200 3355aa")
            w = hc.window(ctl)
            mx, my = w["x"] + 150, w["y"] + 100
            move(mx, my)
            hc.wait_for(lambda: pr("pointer").split()[1] != "0", 2)
            for asked, kind in (("text", "text"), ("pointer", "pointer"), ("col-resize", "ew-resize"), ("wait", "wait"), ("progress", "progress")):
                pr(f"cursor-shape {asked}")
                ok, seen = shows(ctl, [kind], scale, mx, my, WINDOW)
                say(ok, f"{at}: a client asks for {asked}: the theme's {kind}: pixels off {seen}")
                if kind in ("wait", "progress"):
                    n0 = hc.frames(ctl)
                    time.sleep(0.5)
                    n = hc.frames(ctl) - n0
                    say(n >= 8, f"{at}: {kind} turns: {n} frames in 0.5 s")
            pr("cursor-shape text")
            shows(ctl, ["text"], scale, mx, my, WINDOW)
            n0 = hc.frames(ctl)
            time.sleep(0.5)
            n = hc.frames(ctl) - n0
            say(n <= 2, f"{at}: back to text, nothing turns: {n} frames in 0.5 s")
            move(lw - 40, lh - 40)
            ok, seen = shows(ctl, ["default"], scale, lw - 40, lh - 40, hc.BG)
            say(ok, f"{at}: off the window, the arrow again: pixels off {seen}")
        finally:
            if pr:
                pr.close()
            hc.stop(comp, log)

    # A painter that dies. It is started once: the compositor starts its command again, which then only waits.
    painter = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    once, script = os.path.join(rt, "once"), os.path.join(rt, "painter.sh")
    with open(script, "w") as f:
        f.write(f"mkdir {once} 2>/dev/null && exec {painter} --set s\nexec sleep 1000\n")
    args = ("--no-shell-folders", "--cursor-theme", THEME, "--scale", "2", "--shell", f"/bin/sh {script}")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"{renderer}-theme-died", env, args)
    pr = None
    try:
        move = lambda x, y: hc.ask(ctl, {"cmd": "test_motion", "x": x, "y": y})
        move(360, 260)
        arrow = lambda: shows(ctl, ["default"], 2, 360, 260, hc.BG, 0.1)[0]
        picture = lambda: hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]
        # The stand-in: a box of the name's color, with a white pixel at the hot spot.
        painted = lambda: all(c > 250 for c in hc.pixel(picture(), 720, 520)[:3]) and not arrow()
        say(bool(hc.wait_for(painted, 10, 0.1)), "with a painter, its arrow")
        pids = []
        for p in filter(str.isdigit, os.listdir("/proc")):
            try:
                with open(f"/proc/{p}/cmdline", "rb") as f:
                    if f.read().split(b"\0")[0] == painter.encode():
                        pids.append(int(p))
            except OSError:
                pass
        for p in pids:
            os.kill(p, signal.SIGKILL)
        time.sleep(1)
        say(len(pids) == 1 and painted(), f"the painter killed ({pids}): what it painted stays")
        pr = hc.Probe(target, cenv)
        pr("toplevel 300 200 3355aa")
        w = hc.window(ctl)
        mx, my = w["x"] + 150, w["y"] + 100
        move(mx, my)
        hc.wait_for(lambda: pr("pointer").split()[1] != "0", 2)
        pr("cursor-shape text")
        ok, seen = shows(ctl, ["text"], 2, mx, my, WINDOW)
        say(ok, f"the painter dead: a shape it never painted is the theme's: pixels off {seen}")
    finally:
        if pr:
            pr.close()
        hc.stop(comp, log)

    # A theme that cannot be read: the built-in arrow, and the compositor goes on.
    broken = os.path.join(rt, "broken")
    os.makedirs(os.path.join(broken, "cursors"))
    with open(os.path.join(broken, "cursors", "default"), "wb") as f:
        f.write(b"Xcur\x10\x00\x00\x00\x00\x00\x01\x00\xff\xff\xff\xff")
    name = f"{renderer}-theme-broken"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, env, ("--no-shell-folders", "--cursor-theme", broken))
    try:
        hc.ask(ctl, {"cmd": "test_motion", "x": 400, "y": 300})
        time.sleep(0.5)
        rows = hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]
        # The built-in arrow's outline at the hot spot is black.
        tip = hc.pixel(rows, 400, 300)[:3]
        said = open(os.path.join(rt, name + ".log"), errors="replace").read().count("the built-in arrow is drawn for it")
        say(max(tip) < 8 and comp.poll() is None and said == 1, f"a theme that cannot be read: the built-in arrow ({tip}), said once ({said})")
    finally:
        hc.stop(comp, log)
