"""A dialog whose app takes another size (T2309; dialogs.rs, rule 7): its top edge and horizontal
middle stay, it is put whole on the screen only if it was whole before, and the rule is not applied
while the person moves it. A window with no parent stays as it is. The client only commits a larger
or smaller picture, as a toolkit of any kind may."""
import os

SECONDS = (3, 4)
CTRL, LOGO = 29, 125
SMALL, LARGE = (200, 120), (400, 260)


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-dialog-grown")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "grown", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    a = hc.Probe(target, cenv)
    try:
        ask = lambda **m: hc.ask(ctl, m)

        def frame(which):
            w = next(w for w in ask(cmd="windows")["windows"] if which in (w["id"], w["title"]))
            return (w["x"], w["y"], w["width"], w["height"])

        def says(ok, what):
            hc.check(ok, f"{renderer}: {what} (T2309)")

        def size(of, to):
            a(f"d size {of} {to[0]} {to[1]}")
            return frame(of)

        def grown(before, to):
            """Where the rule puts a window at `before` that takes the size `to`."""
            return (before[0] + (before[2] - to[0]) // 2, before[1], *to)

        def keys(state):
            for code in (CTRL, LOGO):
                ask(cmd="test_key", code=code, state=state)

        def drag(of, to):
            """The window moved by the person, so that its top left is at `to`."""
            x, y, _, _ = frame(of)
            keys("press")
            # Held far enough in that the pointer stays on the screen.
            ask(cmd="test_drag", x=x + 150, y=y + 20, to_x=to[0] + 150, to_y=to[1] + 20)
            keys("release")

        a("toplevel 600 400 3355aa")
        a(f"d open ask {SMALL[0]} {SMALL[1]} aa5533 over=main modal")
        first = frame("ask")
        large = size("ask", LARGE)
        says(large == grown(first, LARGE), f"a dialog that grows keeps its top and its middle: {first}, then {large}")
        again = size("ask", SMALL)
        says(again == first, f"and is where it was once it is small again: {again}")

        drag("ask", (10, 200))
        near = frame("ask")
        large = size("ask", LARGE)
        says(near[0] == 10 and large == (0, near[1], *LARGE), f"one near the screen's edge that grows is whole on it: {near}, then {large}")
        size("ask", SMALL)

        drag("ask", (-100, 200))
        half = frame("ask")
        large = size("ask", LARGE)
        says(half[0] == -100 and large == grown(half, LARGE), f"one pushed half off stays half off: {half}, then {large}")
        size("ask", SMALL)

        drag("ask", (300, 200))
        x, y, _, _ = frame("ask")
        keys("press")
        ask(cmd="test_button", x=x + 20, y=y + 20, state="press")
        ask(cmd="test_motion", x=x + 60, y=y + 50)
        held = frame("ask")
        large = size("ask", LARGE)
        says(held[:2] == (x + 40, y + 30) and large == (*held[:2], *LARGE), f"one the person is moving is left where their hand has it: {held}, then {large}")
        ask(cmd="test_button", x=x + 60, y=y + 50, state="release")
        keys("release")

        a("d open alone 200 120 55aa33")
        before = frame("alone")
        large = size("alone", LARGE)
        says(large == (*before[:2], *LARGE), f"a window with no parent keeps its top left, as before: {before}, then {large}")
        says(comp.poll() is None, "the compositor still runs")
    finally:
        a.close()
        hc.stop(comp, log)
