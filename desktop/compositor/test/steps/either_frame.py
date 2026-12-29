"""An app that leaves it to the desktop who draws its window's frame gets ours (T1680, docs/window-frames.md,
section 2): it makes the decoration object and names no mode, or takes back the one that it named."""
import os

SECONDS = (2, 2)
# A server frame's bar.
BAR = 32


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: an app that leaves its frame to the desktop: {what} (T1680)")
    rt = os.path.join(work, f"{renderer}-either-frame")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-either-frame", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    p = hc.Probe(target, cenv)
    try:
        window = lambda: hc.ask(ctl, {"cmd": "windows"})["windows"][0]
        p("toplevel 300 200 3355aa either")
        p("frame 500")
        w = window()
        x, y = w["x"], w["y"]
        hc.told_to(ctl, {"cmd": "test_drag", "x": x + 150, "y": y - BAR / 2, "to_x": x + 190, "to_y": y - BAR / 2 + 30})
        moved = window()["x"] - x, window()["y"] - y
        say(w["decorated"] and moved == (40, 30), f"it names no mode, and has our frame, whose bar moves it: {w['decorated']}, {w['frame']}, moved by {moved}")
        got = []
        for mode in ("client", "either"):
            p(f"decoration {mode}")
            p("frame 500")
            got.append(window()["decorated"])
        say(got == [False, True], f"none while it says that it draws its own, and ours again as it takes that back: {got}")
    finally:
        p.close()
        hc.stop(comp, log)
