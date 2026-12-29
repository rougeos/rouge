#!/usr/bin/env python3
"""The smallest size a window gives itself (`<Window minSize>`, T439), on Linux in the session's
compositor and on macOS. The app (app/minSize.tsx) declares a first size of 600 by 450 and a
minimum of 500 by 400. Sizes are the window's own, in points.

- `window.min-prop.person`: with 360 by 280 given, a person's drag of the window's corner stops
  there: the window's own minimum goes over the declared one.
- `.asked`: a size asked under it is given the minimum.
- `.grows`: 700 by 500 given to the open window: it grows to it, with nothing else asked.
- `.held`: and a drag leaves it there.
- `.rests`: a change of the minimum alone, which draws nothing new, leaves the window at rest.
- `.declared`: none given any more: the window keeps its size, and a drag stops at the declared one.
- `.opens`: a window whose minimum is larger than the first size opens at the minimum.
- `.next` (Linux): the window closed and opened again with none given opens at the first size, not
  at the size that minimum made it.

The drag is real input: sway's own on Linux, posted through the system on macOS
(../tools/tasks/test/macpointer.swift). There a drag that moved nothing at all, in a session that takes
no posted input, is UNJUDGED. Linux, in the headless session, or macOS with KIT_ADDON:

    python3 packages/components/test/window_min_prop.py   # after building test/app/minSize.tsx

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import App, InspectError  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "minSize.mjs")
POINTER_SRC = os.path.join(KIT, "..", "tools", "tasks", "test", "macpointer.swift")
IS_MAC = sys.platform == "darwin"
FIRST, DECLARED, GIVEN, LARGER = (600, 450), (500, 400), (360, 280), (700, 500)
KIT_SECTION = {"id": "com.rougeos.test.MinSize", "runsWithoutWindow": True, "size": list(FIRST), "minSize": list(DECLARED)}


class Window:
    """An app's window, and a person's drag of its corner (kept_size.py's too)."""

    def __init__(self, folder, pointer, env, bundle=BUNDLE, size=None):
        self.pointer = pointer
        self.a = App(bundle=bundle, size=size, painter="cpu", n=0, cwd=folder, env={"KIT_NEW_INSTANCE": "test", **env})
        self.a.wait_first_frame(60)
        self.a.wait_sockets()

    def size(self):
        return tuple(round(x) for x in self.a.inspect.call("layout")["window"])

    def reaches(self, want, timeout=5):
        """The window's size once it is `want` and stays so, or the last seen."""
        end = time.time() + timeout
        while time.time() < end:
            if self.size() == want:
                time.sleep(0.3)
                if self.size() == want:
                    return want
            time.sleep(0.02)
        return self.size()

    def drag(self):
        """A person's drag of the bottom right corner, up and left: by 300 by 250 on Linux, and on
        macOS by 400 by 350."""
        if not IS_MAC:
            from window_min_size import user_resize
            return user_resize(self.a.p.pid)
        run = lambda *a: subprocess.run([self.pointer, *map(str, a)], capture_output=True, text=True, timeout=30)
        x, y, w, h = (float(n) for n in run("win", self.a.p.pid).stdout.split())
        run("drag", x + w - 2, y + h - 2, x + w - 402, y + h - 352)

    def dragged(self, name, want):
        before = self.size()
        self.drag()
        got = self.reaches(want)
        if IS_MAC and got == before and got != want:
            not_judged(f"window.min-prop.{name}", "the drag did not move the window", {"window": got})
        else:
            check(f"window.min-prop.{name}", got == want, {"before": before, "after": got, "wanted": want})

    def stop(self):
        self.a.stop()


def run(folder, pointer):
    w = Window(folder, pointer, {"MIN_FIRST": "%dx%d" % GIVEN})
    try:
        opened = w.reaches(FIRST)
        check("window.min-prop.first", opened == FIRST, {"window": opened, "wanted": FIRST})
        w.dragged("person", GIVEN)

        given = w.a.inspect.call("resize", width=200, height=200)
        got = w.reaches(GIVEN)
        check("window.min-prop.asked", got == GIVEN and (round(given["width"]), round(given["height"])) == GIVEN,
              {"asked": [200, 200], "answer": given, "window": got})

        w.a.action("ms-larger")
        got = w.reaches(LARGER)
        check("window.min-prop.grows", got == LARGER, {"window": got, "wanted": LARGER})
        w.dragged("held", LARGER)

        w.a.action("ms-none")
        try:
            w.a.inspect.idle(5)
            check("window.min-prop.rests", True, {})
        except InspectError as e:
            check("window.min-prop.rests", False, {"error": str(e)})
        kept = w.reaches(LARGER, 1)
        if kept != LARGER:
            check("window.min-prop.declared", False, {"kept": kept, "wanted": LARGER})
        else:
            w.dragged("declared", DECLARED)
    finally:
        w.stop()

    w = Window(folder, pointer, {"MIN_FIRST": "%dx%d" % LARGER})
    try:
        opened = w.reaches(LARGER)
        check("window.min-prop.opens", opened == LARGER, {"window": opened, "wanted": LARGER, "first": FIRST})
        if not IS_MAC:
            w.a.action("ms-none")
            w.a.action("ms-again")
            got = w.reaches(FIRST)
            check("window.min-prop.next", got == FIRST, {"window": got, "wanted": FIRST})
    finally:
        w.stop()


def build_pointer(work):
    """macOS: the program that posts the drag; None, and a FAIL line, where it does not compile."""
    pointer = os.path.join(work, "macpointer")
    built = subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], capture_output=True, text=True)
    if built.returncode != 0:
        check("window.drag-helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
        return None
    return pointer


def main():
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="mp-", dir=os.path.join(KIT, "build")) as work:
        with open(os.path.join(work, "package.json"), "w") as f:
            json.dump({"name": "min-size-prop", "private": True, "kit": KIT_SECTION}, f)
        pointer = build_pointer(work) if IS_MAC else None
        if IS_MAC and not pointer:
            return 1
        try:
            run(work, pointer)
        finally:
            if not IS_MAC:
                subprocess.run(["swaymsg", "floating_modifier none"], capture_output=True, timeout=5)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
