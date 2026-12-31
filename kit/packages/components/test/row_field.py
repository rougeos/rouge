#!/usr/bin/env python3
"""A field whose line is longer than its room, in test/app/rowField.tsx (T2791), read from pictures,
with the session's own keyboard and pointer:

- a settings row's password, typed far past the row: the caret stays in sight while typing, at Home,
  at End and where a press puts it, and at rest the line fades at its end;
- a long value in such a row rests at its start, faded at its end, and Home and End keep the caret
  in sight;
- a short value still ends at the row's end, and a field aligned at its start is as before.

Linux, in the shard's session:

    python3 packages/components/test/row_field.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import key, typed  # noqa: E402
from reading import node  # noqa: E402
from kitapp import App, pointer, screenshot, window_rect  # noqa: E402
import png  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "rowField.mjs")
OUT = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "row-field")


def picture(a, name):
    path = os.path.join(OUT, f"{name}.png")
    screenshot(a, path)
    return png.read(path)[2]


def box(a, id):
    """The field's left, top, right and bottom in the window's picture."""
    x, y, w, h = node(a, id)["bounds"]
    return round(x), round(y), round(x + w), round(y + h)


def is_caret(p):
    r, g, b = p
    return r > 180 and g > 110 and b < 140 and r - b > 90


def caret(a, id, name, edge=-2):
    """The caret's column, from the field's left edge, in any picture of a second of its blink; None.
    A field with a box draws its focus ring in the caret's colour: `edge` keeps off it."""
    x0, y0, x1, y1 = box(a, id)
    for _ in range(10):
        rows = picture(a, name)
        for x in range(x0 + edge, x1 - edge + 1):
            if sum(is_caret(rows[y][x]) for y in range(y0, y1)) >= 8:
                return x - x0
        time.sleep(0.1)
    return None


def ink(rows, x0, x1, y0, y1):
    """How dark the darkest pixel of each column is, against the panel."""
    paper = max(sum(rows[y][x]) for y in range(y0, y1) for x in range(x0, x1))
    return [max(paper - sum(rows[y][x]) for y in range(y0, y1)) for x in range(x0, x1)]


def press(a, id, at):
    """A press at `at` points from the field's left (from its right, below zero)."""
    x0, y0, x1, y1 = box(a, id)
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + (x0 + at if at >= 0 else x1 + at)), int(o["y"] + (y0 + y1) // 2))
    time.sleep(0.1)
    pointer("click")
    time.sleep(0.6)


def shows_start(a, id, name):
    """The block at the start of the long value is drawn at the field's start."""
    x0, y0, x1, y1 = box(a, id)
    rows = picture(a, name)
    paper = max(sum(rows[y][x]) for y in range(y0, y1) for x in range(x0, x1))
    tall = [sum(paper - sum(rows[y][x]) > 300 for y in range(y0, y1)) for x in range(x0 + 2, x0 + 8)]
    return min(tall) >= 9, tall


def fades(a, id, name):
    """The line's last points are fainter than its middle."""
    x0, y0, x1, y1 = box(a, id)
    dark = ink(picture(a, name), x0, x1, y0, y1)
    end, middle = max(dark[-4:]), max(dark[len(dark) // 3:2 * len(dark) // 3])
    return end < middle * 0.5, {"end": end, "middle": middle}


def main():
    if not os.path.exists(BUNDLE):
        check("row-field.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    os.makedirs(OUT, exist_ok=True)
    a = App(bundle=BUNDLE, size="520x300", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        width = {i: box(a, i)[2] - box(a, i)[0] for i in ("secret", "name", "short", "plain")}

        ok, seen = shows_start(a, "name", "rest")
        check("row-field.long.rests-at-its-start", ok, seen)
        ok, seen = fades(a, "name", "rest")
        check("row-field.long.fades-at-its-end", ok, seen)
        x0, y0, x1, y1 = box(a, "short")
        dark = ink(picture(a, "rest"), x0, x1, y0, y1)
        last = max(x for x, d in enumerate(dark) if d > 200)
        check("row-field.short.ends-at-the-rows-end", width["short"] - last <= 3, {"last": last, "width": width["short"]})

        press(a, "secret", -10)
        typed("correct horse battery staple and a much longer line of words after it, so that it runs far past the row")
        time.sleep(0.5)
        w = width["secret"]
        at = caret(a, "secret", "password-typed")
        check("row-field.password.caret-while-typing", at is not None and at >= w - 6, {"caret": at, "width": w})
        key("Home")
        at = caret(a, "secret", "password-home")
        check("row-field.password.caret-at-home", at is not None and at <= 6, {"caret": at, "width": w})
        key("End")
        at = caret(a, "secret", "password-end")
        check("row-field.password.caret-at-end", at is not None and at >= w - 6, {"caret": at, "width": w})

        # Away to another field: the password rests at its start, faded.
        press(a, "short", -2)
        ok, seen = fades(a, "secret", "password-rest")
        check("row-field.password.rests-faded", ok, seen)
        press(a, "secret", w // 3)
        at = caret(a, "secret", "password-pressed")
        check("row-field.password.caret-where-pressed", at is not None and abs(at - w // 3) <= 12, {"caret": at, "pressed": w // 3})

        w = width["name"]
        press(a, "name", w // 3)
        at = caret(a, "name", "long-pressed")
        check("row-field.long.caret-where-pressed", at is not None and abs(at - w // 3) <= 12, {"caret": at, "pressed": w // 3})
        key("End")
        at = caret(a, "name", "long-end")
        check("row-field.long.caret-at-end", at is not None and at >= w - 6, {"caret": at, "width": w})
        key("Home")
        at = caret(a, "name", "long-home")
        check("row-field.long.caret-at-home", at is not None and at <= 6, {"caret": at, "width": w})

        w = width["plain"]
        press(a, "plain", w // 3)
        key("Home")
        at = caret(a, "plain", "plain-home", edge=4)
        check("row-field.start-aligned.caret-at-home", at is not None and at <= 14, {"caret": at, "width": w})
        key("End")
        at = caret(a, "plain", "plain-end", edge=4)
        check("row-field.start-aligned.caret-at-end", at is not None and at >= w - 14, {"caret": at, "width": w})
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
