"""Our corners and shadow around a window that draws its own frame (T2535; decorations.rs,
`own_frame_radius`), in place of what it draws outside its geometry."""
import os

SECONDS = (5, 6)  # pixman and gles on a hosted runner

APP, SUB = (0xcc, 0x22, 0x00), (0x77, 0x77, 0x77)


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-own-frames")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-own-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, corners=False)
    probes = []
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2535)")

    def picture():
        return hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]

    def window(w=300, h=200):
        p = hc.Probe(target, cenv)
        probes.append(p)
        before = {v["id"] for v in hc.ask(ctl, {"cmd": "windows"})["windows"]}
        p(f"toplevel {w} {h} cc2200")
        return p, next(v["id"] for v in hc.ask(ctl, {"cmd": "windows"})["windows"] if v["id"] not in before)

    def place(i):
        v = next(v for v in hc.ask(ctl, {"cmd": "windows"})["windows"] if v["id"] == i)
        return v["x"], v["y"]

    def look(i, w=300, h=200):
        """The window's four corner pixels, its middle, and the pixel 5 points left of it."""
        x, y = place(i)
        rows = picture()
        at = lambda px, py: hc.pixel(rows, px, py)
        return [at(x, y), at(x + w - 1, y), at(x + w - 1, y + h - 1), at(x, y + h - 1)], at(x + w // 2, y + h // 2), at(x - 5, y + h // 2)

    def is_cut(i, **size):
        corners, middle, _ = look(i, **size)
        return hc.close(middle, APP) and not any(hc.close(c, APP) for c in corners)

    def is_square(i):
        corners, _, beside = look(i)
        return all(hc.close(c, APP) for c in corners) and hc.close(beside, hc.BG)

    def is_shadowed(i):
        beside = look(i)[2]
        return not hc.close(beside, hc.BG, 2) and not hc.close(beside, APP)

    def only(p):
        """The one before is closed, so that no window covers another."""
        for q in probes:
            if q is not p:
                q.close()

    try:
        # Neither said nor drawn outside: as it draws.
        p, i = window()
        hc.wait_for(lambda: is_square(i), 5)
        say(is_square(i), f"a window that says nothing and draws nothing outside its geometry is square, with no shadow: {look(i)}")
        # Its geometry comes later, with its own shadow around it.
        p("geometry 20 20 260 160")
        ok = hc.wait_for(lambda: is_cut(i, w=260, h=160), 5)
        x, y = place(i)
        beside = hc.pixel(picture(), x - 5, y + 80)
        say(ok, f"once it declares a geometry inside its surface, its corners are cut: {look(i, 260, 160)}")
        say(not hc.close(beside, APP), f"and what it draws outside its geometry is not drawn: {beside}")
        say(not hc.close(beside, hc.BG, 2), f"with our shadow there instead: {beside} on {hc.BG}")
        before = int(p("pointer").split()[3])
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": x - 5, "y": y + 80, "state": state})
        after = int(p("pointer").split()[3])
        say(after > before, f"a press outside its geometry, on its own resize edge, reaches it: {before} then {after} buttons")
        # A part of its frame made of a subsurface (libdecor).
        p("subsurface -10 -10 60 60")
        x, y = place(i)
        inside, corner, outside = (lambda r: (hc.pixel(r, x + 20, y + 20), hc.pixel(r, x, y), hc.pixel(r, x - 5, y - 5)))(picture())
        say(hc.close(inside, SUB) and not hc.close(corner, SUB) and not hc.close(outside, SUB),
            f"its subsurface is cut with it: inside {inside}, at the corner {corner}, outside {outside}")

        # It says it draws its own frame and has nothing around it.
        q, j = window()
        only(q)
        q("decoration")
        ok = hc.wait_for(lambda: is_cut(j), 5)
        say(ok and is_shadowed(j), f"a window that says it draws its own frame has our corners and shadow: {look(j)}")
        q("maximize")
        got = hc.wait_for(lambda: hc.close(hc.pixel(picture(), *place(j)), APP), 5)
        say(got, f"maximized, its corners are square: {hc.pixel(picture(), *place(j))}")
        q("unmaximize")
        say(hc.wait_for(lambda: is_cut(j), 5), f"and cut again out of it: {look(j)}")
        q("fullscreen on")
        q(f"buffer {hc.SIZE[0]} {hc.SIZE[1]}")
        got = hc.wait_for(lambda: hc.close(hc.pixel(picture(), *place(j)), APP), 5)
        say(got, f"full screen, nothing of it is cut: {hc.pixel(picture(), *place(j))} at {place(j)}")
        q("fullscreen off")
        q("buffer 300 200")
        say(hc.wait_for(lambda: is_cut(j), 5), f"and it is cut again after: {look(j)}")
        # Our frame instead: the top corners are the bar's.
        q("decoration server")
        inner = lambda: hc.pixel(picture(), place(j)[0] + 2, place(j)[1] + 1)
        got = hc.wait_for(lambda: hc.close(inner(), APP), 5)
        say(got, f"asked for our frame, its content's top corner under the bar is not cut: {inner()}")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
