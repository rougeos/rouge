"""A window whose app takes another size (T2309, T3070; dialogs.rs, rule 7): a dialog keeps its top
edge and horizontal middle, a window with no parent its top left corner; one is put whole on the
screen only if it was whole before, and nothing moves for a size that was asked of it, while the
person moves or resizes it, or for one pushed partly off. The client only commits a larger or
smaller picture, as a toolkit of any kind may."""
import os

SECONDS = (8, 12)
CTRL, LOGO = 29, 125
RIGHT = 0x111
SMALL, LARGE = (200, 120), (400, 260)


def step(hc, renderer, target, work):
    dialogs(hc, renderer, target, work)
    no_parent(hc, renderer, target, work)


def dialogs(hc, renderer, target, work):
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

        a(f"d open remap {SMALL[0]} {SMALL[1]} 55aa33 over=main modal")
        size("remap", SMALL)
        # (By its number: a window that was taken off the screen has lost its title.)
        number = next(w["id"] for w in ask(cmd="windows")["windows"] if w["title"] == "remap")
        a("d hide remap")
        a("d over remap main")
        main = frame("probe")
        a(f"d show remap {LARGE[0]} {LARGE[1]}")
        back = frame(number)
        says(back[0] == main[0] + (main[2] - LARGE[0]) // 2,
             f"one that is shown again at another size is over its window's middle, as a new one is: {main}, then {back}")
        says(comp.poll() is None, "the compositor still runs")
    finally:
        a.close()
        hc.stop(comp, log)


def no_parent(hc, renderer, target, work):
    """The Save dialog of a program with no window (T3070), on the screen it was seen on."""
    rt = os.path.join(work, f"{renderer}-grown-alone")
    os.mkdir(rt, 0o700)
    size0, hc.SIZE = hc.SIZE, (1280, 800)
    try:
        comp, ctl, cenv, log = hc.start(renderer, target, rt, "grown", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    finally:
        hc.SIZE = size0
    a = hc.Probe(target, cenv)
    try:
        ask = lambda **m: hc.ask(ctl, m)

        def window(title):
            return next(w for w in ask(cmd="windows")["windows"] if w["title"] == title)

        def frame(title):
            w = window(title)
            return (w["x"], w["y"], w["width"], w["height"])

        def says(ok, what):
            hc.check(ok, f"{renderer}: a window with no parent: {what} (T3070)")

        def opened(title, w, h):
            a(f"d open {title} {w} {h} aa5533")
            return frame(title)

        def size(title, w, h):
            a(f"d size {title} {w} {h}")
            return frame(title)

        def keys(state):
            for code in (CTRL, LOGO):
                ask(cmd="test_key", code=code, state=state)

        def drag(title, to):
            x, y, _, _ = frame(title)
            keys("press")
            ask(cmd="test_drag", x=x + 150, y=y + 20, to_x=to[0] + 150, to_y=to[1] + 20)
            keys("release")
            return frame(title)

        # Where the compositor put it, and nobody moved it.
        new = opened("new", 440, 183)
        large = size("new", 600, 400)
        says(large == (*new[:2], 600, 400), f"one that grows where it fits keeps its top left: {new}, then {large}")
        a("d hide new")
        new = opened("big", 440, 183)
        large = size("big", 1275, 700)
        says(new[0] > 5 and new[1] > 100 and large == (5, 100, 1275, 700), f"one that would leave the screen is moved as far as it takes: {new}, then {large}")
        says(window("big")["untouched"] is False, f"and counts as one that took a size of its own: untouched {window('big')['untouched']}")
        a("d hide big")

        opened("save", 440, 183)
        before = drag("save", (420, 282))
        large = size("save", 980, 600)
        says(before == (420, 282, 440, 183) and large == (300, 200, 980, 600), f"a Save dialog that opens out is whole on the screen: {before}, then {large}")
        small = size("save", 440, 183)
        says(small == (300, 200, 440, 183), f"small again, it stays where that put it: {small}")
        large = size("save", 1400, 900)
        says(large == (0, 0, 1400, 900), f"one larger than the screen has its top left on it: {large}")
        size("save", 440, 183)

        for at, side in (((-100, 200), "left"), ((1000, 300), "right")):
            half = drag("save", at)
            large = size("save", 980, 600)
            says(half[:2] == at and large == (*at, 980, 600), f"one pushed partly off to the {side} stays there: {half}, then {large}")
            size("save", 440, 183)

        x, y, _, _ = drag("save", (400, 300))
        keys("press")
        ask(cmd="test_button", x=x + 20, y=y + 20, state="press")
        ask(cmd="test_motion", x=x + 420, y=y + 220)
        held = frame("save")
        large = size("save", 980, 600)
        says(held[:2] == (800, 500) and large == (800, 500, 980, 600), f"one the person is moving is left where their hand has it: {held}, then {large}")
        ask(cmd="test_button", x=x + 420, y=y + 220, state="release")
        keys("release")
        size("save", 440, 183)

        x, y, w, h = drag("save", (400, 300))
        keys("press")
        ask(cmd="test_button", x=x + w - 3, y=y + h - 3, button=RIGHT, state="press")
        ask(cmd="test_motion", x=x + w + 17, y=y + h + 17)
        large = size("save", 980, 600)
        says(large == (400, 300, 980, 600), f"one the person is resizing is not moved: {large}")
        ask(cmd="test_button", x=x + w + 17, y=y + h + 17, button=RIGHT, state="release")
        keys("release")
        a("d fit save")
        size("save", 440, 183)

        # Resized by its left edge, by an app that draws the new size late: a size that was asked.
        x, y, w, h = drag("save", (840, 300))
        keys("press")
        ask(cmd="test_button", x=x + 3, y=y + h // 2, button=RIGHT, state="press")
        ask(cmd="test_motion", x=x - 197, y=y + h // 2)
        ask(cmd="test_button", x=x - 197, y=y + h // 2, button=RIGHT, state="release")
        keys("release")
        # Twice: the first may go out before the app has read what it is asked; the resize is over
        # with the second.
        size("save", 440, 183)
        size("save", 440, 183)
        a("d fit save")
        late = frame("save")
        says(late == (840, 300, 640, 183), f"one that draws late the size it was asked for is not moved: {late}")
        a("d hide save")

        # The compositor asks for a size (the screen's scale back to 1), and the app draws another.
        opened("scaled", 1000, 600)
        drag("scaled", (100, 100))
        ask(cmd="set_scale", scale=2)
        a("d fit scaled")
        fitted = frame("scaled")
        ask(cmd="set_scale", scale=1)
        before = frame("scaled")
        large = size("scaled", 1270, 600)
        says(large == (*before[:2], 1270, 600) and before[0] > 10,
             f"one that answers a size it was asked for with another is not moved: {fitted}, {before}, then {large}")
        a("d hide scaled")

        # Near the edge to a second screen: by its own screen, the one it was on.
        ask(cmd="test_screen_add", width=1280, height=800)
        opened("two", 440, 183)
        before = drag("two", (800, 300))
        large = size("two", 980, 600)
        says(before[:2] == (800, 300) and large == (300, 200, 980, 600), f"one that grows towards a second screen stays on its own: {before}, then {large}")
        says(comp.poll() is None, "the compositor still runs")
    finally:
        a.close()
        hc.stop(comp, log)
