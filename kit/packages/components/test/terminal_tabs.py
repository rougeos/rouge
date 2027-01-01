#!/usr/bin/env python3
"""A terminal that no view shows keeps its screen and its place (`terminal-tabs`; T2819), drawn:
test/app/terminalTabs.tsx, two tabs, each with its own `useTerminal` above its view.

- `terminal-tabs.scrolled`: the first tab, printed past its screen, is scrolled up.
- `terminal-tabs.title-hidden`: a line and a title are printed into it while the second is shown; the
  first tab's button says the title then.
- `terminal-tabs.kept`: back on the first tab the picture is the one from before, so the place and
  the text are.
- `terminal-tabs.new-line`: scrolled to the end, the line printed meanwhile is the last one.

It runs with whichever engine the module has and says which ("tt-engine"). Pictures:
tests/results/terminal-tabs-*.png.
Linux, in the headless session (tests/lib/session.sh).
  python3 terminal_tabs.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, pointer, results_folder, screenshot, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
import png  # noqa: E402


def until(said, timeout=15):
    end = time.time() + timeout
    while time.time() < end:
        value = said()
        if value:
            return value
        time.sleep(0.05)
    return None


def engine(a):
    lines = [line for line in open(a.err_path) if "tt-engine: " in line]
    return lines[-1].split("tt-engine: ", 1)[1].strip() if lines else None


def picture(a, name):
    """The terminal's part of the window as the compositor shows it: its rows of pixels."""
    a.inspect.idle(5)
    time.sleep(0.3)
    path = os.path.join(results_folder(), f"terminal-tabs-{name}.png")
    screenshot(a, path)
    x, y, w, h = [round(v) for v in find(a.tree(), "body")["bounds"]]
    return [row[x:x + w] for row in png.read(path)[2][y:y + h]]


def red_rows(rows):
    """The heights at which the red ground of the line printed while hidden is seen."""
    return [at for at, row in enumerate(rows) if sum(r > 140 and g < 110 and b < 110 for r, g, b in row) > 40]


def ink_rows(rows):
    ground = rows[-1][-1]
    return [at for at, row in enumerate(rows) if any(abs(p[0] - ground[0]) > 60 for p in row)]


def press(a, id):
    a.action(id)
    a.inspect.idle(5)
    time.sleep(0.2)


def wheel(a, dy, times):
    b = find(a.tree(), "body")["bounds"]
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2))
    time.sleep(0.15)
    for _ in range(times):
        pointer("scroll", dy)
        time.sleep(0.05)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "terminalTabs.mjs"), size="640x420", n=63)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        which = until(lambda: engine(a))
        print(f"terminal-tabs: the engine is {which}", flush=True)
        end = picture(a, "end")
        wheel(a, -40, 4)
        before = picture(a, "before")
        check("terminal-tabs.scrolled", before != end and not red_rows(before), {"engine": which, "changed": before != end})
        press(a, "tab-second")
        picture(a, "second")
        press(a, "print")
        titled = until(lambda: "Hidden" in str(find(a.tree(), "tab-first")))
        check("terminal-tabs.title-hidden", bool(titled), {"tab": find(a.tree(), "tab-first")})
        press(a, "tab-first")
        # The pointer where it was before, so that nothing under it looks otherwise.
        wheel(a, 0, 0)
        after = picture(a, "after")
        differ = [at for at, (p, q) in enumerate(zip(before, after)) if p != q]
        check("terminal-tabs.kept", not differ, {"rows_that_differ": len(differ), "first": differ[:3]})
        wheel(a, 120, 12)
        bottom = picture(a, "bottom")
        red, ink = red_rows(bottom), ink_rows(bottom)
        # The last text on the screen: nothing inked lower than the red line but by the cursor's row.
        check("terminal-tabs.new-line", bool(red) and bool(ink) and ink[-1] - red[-1] < 2 * (red[-1] - red[0] + 1), {"red": red[:1] + red[-1:], "last_ink": ink[-1:]})
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
