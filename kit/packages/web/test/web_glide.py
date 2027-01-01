#!/usr/bin/env python3
"""A flick of two fingers over a web view glides as one over a list does (docs/web-view.md, "The momentum after a
flick"), where the system sends no momentum: Linux. With the stand-in engine in test/app/webGlide.tsx, whose
title ends in what its page was given of the wheel.

- `list` and `page`: the same strokes over the list and over the page; after the lift the page is given within
  TOLERANCE of what the list goes, and one end;
- `still`: once it has ended no frame is drawn and the page is given nothing more;
- `stops`: a touch, a press and a mouse wheel's click each stop it at once, with its end.

    python3 packages/web/test/web_glide.py   # Linux, after building test/app/webGlide.tsx

Exit status: the number of failures."""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import wait_for  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "webGlide.mjs")
ENGINE = os.environ.get("KIT_WEB_ENGINE") or os.path.join(KIT, "target", "release", "kit-web-stand-in")
# Flicks down the content: points each movement, how many, ms apart. Stamped with those times (vinput `flick`).
STROKES = [(6, 8, 8), (20, 6, 8), (45, 5, 8)]
TOLERANCE = 0.05


def said(a):
    """What the page was given: by the fingers, by momentum, and the momentum's ends."""
    words = (out(a, "title") or "").split(" ")
    return (float(words[2]), float(words[3]), int(words[4])) if len(words) == 5 else None


def over(a, id):
    x, y = centre(a, id)
    pointer("move", int(x), int(y) + 1)
    pointer("move", int(x), int(y))
    time.sleep(0.2)


def settled(a):
    time.sleep(0.3)
    a.inspect.idle(10)


def glided_out(a, was):
    """What the page was given once its glide has ended. The app can be idle for a moment before that, on a busy machine (T2959)."""
    wait_for(lambda: said(a)[2] > was[2], 10)
    settled(a)
    return said(a)


def top(a):
    return find(a.tree(), "content")["bounds"][1]


def main():
    cwd = tempfile.mkdtemp(prefix="web-glide-")
    a = App(bundle=BUNDLE, size="760x420", painter="shipped", cwd=cwd, env={"KIT_WEB_ENGINE": ENGINE, "KIT_WEB_DATA": None})
    a.wait_first_frame()
    a.wait_sockets()
    check("glide.loads", wait_for(lambda: said(a) is not None), out(a, "title"))
    for dy, n, ms in STROKES:
        name = f"{dy}x{n}"
        over(a, "list")
        settled(a)
        before = top(a)
        pointer("flick", dy, n, ms)
        settled(a)
        # The list goes with the fingers, then on by itself.
        glided = before - top(a) - dy * n
        over(a, "page")
        settled(a)
        was = said(a)
        pointer("flick", dy, n, ms)
        now = glided_out(a, was)
        fingers, momentum, ends = (now[i] - was[i] for i in range(3))
        check(f"glide.page.{name}", glided > 40 and ends == 1 and abs(fingers + dy * n) <= 1 and abs(-momentum / glided - 1) <= TOLERANCE,
              {"list after the lift": round(glided, 1), "page by momentum": round(-momentum, 1), "page by fingers": round(-fingers, 1), "ends": ends})
    # Nothing goes on: no frame, and nothing for the page.
    frames, still = a.inspect.frames(), said(a)
    time.sleep(1.5)
    check("glide.still", a.inspect.frames() - frames <= 1 and said(a) == still, {"frames in 1.5 s": a.inspect.frames() - frames, "page": said(a)})
    dy, n, ms = STROKES[-1]
    whole = None
    for how in ("none", "touch", "press", "wheel"):
        over(a, "page")
        settled(a)
        was = said(a)
        pointer("flick", dy, n, ms)
        time.sleep(0.15)
        if how == "touch":
            pointer("swipe", 1, 1, 8)
        elif how == "press":
            pointer("click")
        elif how == "wheel":
            pointer("scroll", 1)
        now = glided_out(a, was)
        momentum, ends = -(now[1] - was[1]), now[2] - was[2]
        if how == "none":
            whole = momentum
            continue
        check(f"glide.stops.{how}", ends == 1 and 0 < momentum < 0.75 * whole, {"went": round(momentum, 1), "left alone": round(whole, 1), "ends": ends})
    a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
