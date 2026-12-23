"""A window that loses focus with the pointer resting over it (T071), as classic macOS has it: a
scroll over the inactive window scrolls what is under the pointer, and after focus comes back
with the pointer still, a scroll does too; a press held when the window loses focus is cancelled
(no activation on release) and its pressed look is gone from the next frame. Read from the frames
the window draws (KIT_WATCH_DRAWN, through the inspect request `lists`). The session takes the
focus away and gives it back (tests/lib/session.sh blur, focus); the pointer does not move
between its first move and the scroll. Linux, in the headless session:

    python3 packages/components/test/blur.py     # after building test/app/lists.tsx and app.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, re, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, blurred, centre, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from behaviour import out  # noqa: E402

ROW = re.compile(r"^plain-[in]\d+$")


def frames(a, act, settle=1.0):
    a.inspect.idle(5)
    a.inspect.call("lists", record=True)
    t0 = time.time() * 1000
    act()
    a.inspect.idle(5)
    time.sleep(settle)
    return (a.inspect.call("lists", record=False) or {}).get("drawn") or [], t0


def scrolls(fr):
    """The plain list's scroll on each frame that draws its rows."""
    out = []
    for f in fr:
        ys = [(v.get("scrolled") or [0, 0])[1] for k, v in f["nodes"].items() if ROW.match(k)]
        if ys:
            out.append(round(statistics.median(ys), 1))
    return out


def scroll_checks():
    a = App(bundle=os.path.join(HERE, "app", "dist", "lists.mjs"), size="1340x360", env={"KIT_WATCH_DRAWN": "plain-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        x, y = centre(a, "plain-scroll")
        # The pointer comes to rest over the list: two moves, so the window hears one.
        pointer("move", int(x), int(y) + 1)
        pointer("move", int(x), int(y))
        time.sleep(0.3)

        def flick():
            pointer("swipe", 48, 6, 16)

        def back():
            a.inspect.call("scroll", id="plain-scroll", y=0)
            a.inspect.idle(5)
            time.sleep(0.3)

        back()
        with blurred():
            time.sleep(0.3)
            fr, _ = frames(a, flick)
            s = scrolls(fr)
            check("blur.scroll-inactive-window", len(set(s)) > 1 and max(s) > 20,
                  {"frames": len(fr), "scroll": s[:1] + s[-1:], "max": max(s) if s else None})
            back()
        # Focus is back; the pointer has not moved since before the blur.
        time.sleep(0.3)
        fr, _ = frames(a, flick)
        s = scrolls(fr)
        check("blur.scroll-after-refocus-without-moving", len(set(s)) > 1 and max(s) > 20,
              {"frames": len(fr), "scroll": s[:1] + s[-1:], "max": max(s) if s else None})
    finally:
        a.stop()


def press_checks():
    a = App(bundle=os.path.join(HERE, "app", "dist", "app.mjs"), size="720x960", env={"KIT_WATCH_DRAWN": "btn"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        x, y = centre(a, "btn")
        pointer("move", int(x), int(y) + 1)
        pointer("move", int(x), int(y))
        time.sleep(0.4)
        before = out(a, "presses")
        shown = lambda f: (f["nodes"].get("btn") or {}).get("shown") or (f["nodes"].get("btn") or {}).get("fill")
        t = {}

        def act():
            pointer("down")
            time.sleep(0.4)
            t["blur"] = time.time() * 1000
            with blurred():
                time.sleep(0.4)
                t["up"] = time.time() * 1000
                pointer("up")
                time.sleep(0.3)
        fr, t0 = frames(a, act, settle=0.5)
        # The recorder starts with the press (a window still under a resting pointer draws
        # nothing), so the frames before the blur show the pressed look.
        pressed = [shown(f) for f in fr if f["at"] < t["blur"]]
        after = [(round(f["at"] - t["blur"]), shown(f)) for f in fr if f["at"] >= t["blur"]]
        # A frame is drawn after the blur and before the release, and from the first of them on the
        # pressed look is gone; the release then activates nothing. With none before the release,
        # the window did not lose the focus: a fault of the session, not of the app.
        release = round(t["up"] - t["blur"])
        ok = bool(pressed) and bool(after) and after[0][0] < release and all(c != pressed[-1] for _, c in after)
        check("blur.press-cancelled-look", ok, {"pressed": pressed[-1:], "after_blur": after[:3], "release": release})
        time.sleep(0.3)
        check("blur.press-cancelled-no-activation", out(a, "presses") == before, [before, out(a, "presses")])
    finally:
        a.stop()


def main():
    scroll_checks()
    press_checks()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
