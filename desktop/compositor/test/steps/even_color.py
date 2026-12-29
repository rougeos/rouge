"""What a see-through window has behind it where it is given no blur (T1608; fill.rs, wallpaper.rs):
one even color, as near as one is to a blur of the wallpaper there, and never the sharp desktop. Over
blocks of color and the desktop's own gradient, with the shell's surfaces holding every blur there
is: a window whose color the compositor fills, light and dark, and one that paints its own, its menu,
full screen; the color of the window's own place, which follows it with no jump; the picture of one
that closes; at rest no frame; and the blur back once there is room for it.

Each of these is a fault that was put back and seen here:
1. nothing under the color, as before;
2. nothing under the color of a client that paints its own;
3. one color for the whole wallpaper, wherever the window is;
4. the wallpaper's color as it is, without a blur's saturation;
5. on pixman, a window's corners left in the color of the place it was moved from."""
import os
import socket
import time

SECONDS = (18, 20)  # pixman and gles on a hosted runner, as the check prints them


def step(hc, renderer, target, work):
    LIGHT, DARK, OWN = "f2f2f2d6", "1b1b1bd9", "ccffffff"
    MOST, REACH = 32, 30  # schedule.rs, `ADMIT_MAX`; blur.rs, `SIGMA_PT`
    probe_bin = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    size0 = hc.SIZE

    def run_at(scale):
        name = f"{renderer} s{scale}"
        rt = os.path.join(work, f"{renderer}-even-s{scale}")
        os.mkdir(rt, 0o700)
        sock = os.path.join(rt, "probe.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(2)
        hc.SIZE = (round(size0[0] * scale), round(size0[1] * scale))
        try:
            comp, ctl, cenv, log = hc.start(renderer, target, rt, f"{renderer}-even-s{scale}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                            ("--no-shell-folders", "--scale", str(scale), "--shell", f"{probe_bin} --connect {sock}"), plain=False, corners=False)
        finally:
            hc.SIZE = size0
        probes = []
        say = lambda ok, what: hc.check(bool(ok), f"{name}: {what} (T1608)")
        do = lambda cmd, **more: hc.told_to(ctl, {"cmd": cmd, **more})
        windows = lambda: do("windows")["windows"]
        rows = lambda **part: hc.png_rgba(hc.ask(ctl, {"cmd": "picture", **part}, timeout=30)["png"])[2]
        stats = lambda: do("material")["stats"]

        def new(cmd, *then):
            pr = hc.Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in windows()}
            said = [pr("material version 2"), pr(cmd)]
            wid = hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before and w["mapped"]), None), 5)
            said += [pr(c) for c in then]
            assert all(s.startswith("ok") for s in said[2:]), said
            return pr, wid

        def gone(pr):
            pr.close()
            probes.remove(pr)

        def place(wid):
            w = next(w for w in windows() if w["id"] == wid)
            return w["x"], w["y"], w["width"], w["height"]

        def moved(wid, x, y):
            """The window dragged there, by the keys that move one from anywhere in it."""
            x0, y0, w, h = place(wid)
            for code in (29, 125):
                do("test_key", code=code, state="press")
            do("test_drag", x=x0 + w / 2, y=y0 + h / 2, to_x=x + w / 2, to_y=y + h / 2)
            for code in (125, 29):
                do("test_key", code=code, state="release")
            do("test_motion", x=1, y=size0[1] - 1)

        def seen(at):
            """The colors of a part of the screen, but for its edges and its corners; the last, one in its
            first corner, inside the curve."""
            x, y, w, h = (round(v * scale) for v in at)
            r, side, edge = rows(rect=[x, y, w, h]), round(3 * scale), round(24 * scale)
            inside = [(i, j) for j in range(side, h - side, 5) for i in range(side, w - side, 5) if min(i, w - i) >= edge or min(j, h - j) >= edge]
            return [hc.pixel(r, *p) for p in (*inside, (round(8 * scale),) * 2)]

        def under(at):
            """The one color of a blur of the wallpaper there: the mean of what it reads, its saturation raised."""
            x0, y0 = (max(0, round((v - REACH) * scale)) for v in at[:2])
            x1, y1 = (min(round(s * scale), round((v + n + REACH) * scale)) for s, v, n in zip(size0, at[:2], at[2:]))
            lines = [wall[y] for y in range(y0, y1, 4)]
            return hc.saturate([sum(sum(line[x0 * 4 + c:x1 * 4:4]) for line in lines) / (len(lines) * (x1 - x0)) for c in range(3)])

        def filled(at, fill):
            return hc.over(fill[6:] + fill[:6], under(at)) if fill != OWN else hc.over(OWN, under(at))

        def is_even(at, fill, part=None):
            """Whether all of that place, or a part of it, is the color it is to have there; what it is; and one
            pixel of it."""
            want, got = filled(at, fill), [None]

            def ok():
                got[0] = seen(part or at)
                return all(hc.close(c, want, 2) for c in got[0])
            ok_ = hc.wait_for(ok, 4, 0.1)
            return bool(ok_), f"from {min(got[0])} to {max(got[0])}, want {want}", got[0][0]

        def full(is_full):
            """The shell's small surfaces, as many as there are blurs, or none of them."""
            for k in range(MOST):
                if is_full:
                    bg(f"layer cap{k} overlay 20 12 10ffffff anchor=tl margin=4,0,0,{8 + 24 * k}")
                    bg(f"material layer:cap{k} rects 0 0 20 12 0")
                    bg(f"material layer:cap{k} commit")
                else:
                    bg(f"layer-destroy cap{k}")

        shaped = ("shape radius 18", "shape commit")
        fills = lambda fill, w, h: (f"material win rects 0 0 {w} {h} 0", *([f"material win fill {fill}"] if fill != OWN else []), "material win commit")
        try:
            bg = hc.ShellProbe(listener)
            do("test_motion", x=1, y=size0[1] - 1)
            do("set_alignment", hold=0)
            # (What the tint does to a fill is the step `fills`'s.)
            do("set_tint", color=None)
            assert hc.wait_for(lambda: do("wallpaper")["wallpaper"]["size"] != [0, 0], 5)
            wall = rows()

            # The blur itself over the wallpaper alone, and the even color in its place.
            p, wid = new("toplevel 300 200 03000000", *shaped, *fills(LIGHT, 300, 200))
            at = place(wid)
            hc.wait_for(lambda: stats()["admitted"] == 1, 5)
            time.sleep(0.3)
            blurred = seen(at)
            mean = [sum(c[k] for c in blurred) / len(blurred) for k in range(3)]
            full(True)
            st = hc.wait_for(lambda: (lambda s: s if s["materials"] == MOST + 1 and s["admitted"] == MOST else None)(stats()), 5)
            ok, what, one = is_even(at, LIGHT)
            say(st and ok, f"past the blurs a window is one even color: {what}")
            apart = max(abs(a - b) for a, b in zip(mean, one))
            say(apart <= 2, f"which is as its blur was over the wallpaper alone: {one}, and the mean of that one {[round(v, 1) for v in mean]}, {apart:.1f} apart")
            say(p("material state") == "drawn 1", f"and its app is told nothing: {p('material state')}")
            gone(p)

            # Over a window of blocks of color, which it would show sharp.
            blocks, bid = new("toplevel 700 500 02000000")
            sharp = len(set(seen(place(bid))))
            for fill, look in ((LIGHT, "light"), (DARK, "dark"), (OWN, "painted by its app")):
                p, wid = new(f"toplevel 300 200 {OWN if fill == OWN else '03000000'}", *shaped, *fills(fill, 300, 200))
                ok, what, _ = is_even(place(wid), fill)
                say(ok and sharp > 3, f"{look}, over a window of {sharp} colors: {what}")
                if fill == DARK:
                    gone(p)
                    continue
                # Across the screen, in steps: the color of each place, and little more from one to the next.
                bad, tones = [], []
                for k in range(9):
                    moved(wid, 20 + 55 * k, 60 + 35 * k)
                    here = place(wid)
                    ok, what, tone = is_even(here, fill)
                    tones.append(tone)
                    bad += [] if ok else [(here[:2], what)]
                steps = [max(abs(a - b) for a, b in zip(*two)) for two in zip(tones, tones[1:])]
                whole = max(abs(a - b) for a, b in zip(tones[0], tones[-1]))
                say(not bad and whole >= 5 and max(steps) <= 3, f"{look}, moved across: {tones[0]} to {tones[-1]}, by {steps}; not of their place: {bad[:2]}")
                if fill == OWN:
                    # Its menu, which paints its own too.
                    moved(wid, 200, 180)
                    x, y = place(wid)[:2]
                    p(f"popup-at 140 90 160 120 {OWN}")
                    dx, dy = (int(v) for v in p("popup-xy").split()[-2:])
                    for c in ("rects 0 0 160 120 12", "commit"):
                        p(f"material popup {c}")
                    ok, what, _ = is_even((x + dx, y + dy, 160, 120), OWN)
                    say(ok, f"its menu, over it: {what}")
                    p("popup-destroy")
                else:
                    # At rest no frame of its own.
                    time.sleep(0.4)
                    f0 = hc.frames(ctl)
                    time.sleep(1.0)
                    say(hc.frames(ctl) == f0, f"a second at rest: {hc.frames(ctl) - f0} frames")
                    # One that closes is as it was, in the picture it leaves with.
                    here = place(wid)
                    was = seen(here)[0]
                    do("hold_leaving", ms=0)
                    p("close")
                    time.sleep(0.3)
                    left, after = len(do("leaving")["leaving"]["windows"]), seen(here)
                    say(left == 1 and all(hc.close(c, was, 2) for c in after), f"as it closes: from {min(after)} to {max(after)}, {was} before ({left} leaving)")
                    do("hold_leaving", ms=None)
                gone(p)
            # Full screen, where no window is blurred, with room for its blur or without.
            p, wid = new("toplevel 300 200 03000000", *fills(DARK, 300, 200))
            # (It is refused for a while after a window was moved by the keys, but to one pressed in since.)
            x, y, w, h = place(wid)
            do("test_click", x=x + w / 2, y=y + h / 2)
            do("test_motion", x=1, y=size0[1] - 1)
            p("fullscreen on")
            w, h = hc.wait_for(lambda: (lambda s: s if min(s) > 0 else None)([int(v) for v in p("states").split()[-2:]]), 5) or (300, 200)
            for c in (f"buffer {w} {h}", *fills(DARK, w, h)):
                p(c)
            # (But for the strip that the small surfaces are over.)
            ok, what, _ = is_even((0, 0, *size0), DARK, part=(0, 20, size0[0], size0[1] - 20))
            say(ok and (w, h) == tuple(size0), f"full screen ({w} by {h}): {what}")
            gone(p)

            # Room again: the blur is back, of what is behind.
            p, wid = new("toplevel 300 200 03000000", *shaped, *fills(LIGHT, 300, 200))
            ok, what, _ = is_even(place(wid), LIGHT)
            full(False)
            back = hc.wait_for(lambda: stats()["admitted"] == 1 and len(set(seen(place(wid)))) > 3, 5, 0.1)
            now = seen(place(wid))
            say(ok and back, f"one even color, {what}; and with room for a blur, the blur: from {min(now)} to {max(now)}")
        finally:
            for pr in list(probes):
                pr.close()
            hc.stop(comp, log)

    for scale in (1, 1.5):
        run_at(scale)
