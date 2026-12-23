#!/usr/bin/env python3
"""A field that gets shorter keeps the line with its caret in view (T900), in
test/app/shorterField.tsx, with the session's own keyboard and pointer and no key pressed after the
change, on both painters:

- a notice under a text whose caret is on its last line, or on the last line in view, moves the
  text by just what the line needs;
- a caret whose line stays in view moves nothing, and neither does the notice as it leaves;
- a person who scrolled the caret out of view stays where they are;
- a notice above the text is the same, and so is a window made smaller;
- a one-line field on the last row of a scrolled form stays in view too.

Linux, in the shard's session:

    python3 packages/components/test/shorter_field.py
"""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import key  # noqa: E402
from behaviour import node  # noqa: E402
from kitapp import App, pointer, window_rect  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "shorterField.mjs")
LINE = 20  # a line's height, in test/app/shorterField.tsx
NOTICE = 70
HEIGHT = 420  # the window's
SLACK = 4  # the caret is a little shorter than its line


class Text:
    """The long text in its room: how far it is scrolled, and a press on one of its lines."""

    def __init__(self, a):
        self.a = a

    def room(self):
        return node(self.a, "text/box")["bounds"]

    def offset(self):
        self.a.inspect.idle(3)
        return self.room()[1] - node(self.a, "text")["bounds"][1]

    def at(self, y):
        """The pointer over the text, `y` points down its room."""
        x, top, w, _ = self.room()
        o = window_rect(self.a.p.pid)
        pointer("move", int(o["x"] + x + w / 3), int(o["y"] + top + y))

    def press_line(self, line):
        self.at((line + 0.5) * LINE - self.offset())
        pointer("click")
        time.sleep(0.3)

    def scroll(self, by):
        self.at(60)
        pointer("scroll", by)
        time.sleep(0.8)

    def focused(self):
        return "focused" in (node(self.a, "text").get("states") or [])


def notice(a, where="under"):
    """The notice comes or goes, by an assistive press: the keyboard stays with the field."""
    a.inspect.act(f"do-{where}")
    a.inspect.idle(3)
    time.sleep(0.3)


def tall(a, height):
    """The window made that tall, by the session's compositor."""
    subprocess.run(["swaymsg", f"[pid={a.p.pid}]", "resize", "set", "height", str(height), "px"], check=True, capture_output=True, timeout=10)
    time.sleep(0.6)
    a.inspect.idle(3)


def below(text, line):
    """How much of the room is left under the line: negative when the line is cut."""
    return text.room()[3] - ((line + 1) * LINE - text.offset())


def judge(painter, n):
    a = App(bundle=BUNDLE, size=f"640x{HEIGHT}", n=n, painter=painter, cwd=KIT)
    text = Text(a)
    name = f"shorter-field.{painter}"
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        on = (a.inspect.call("window").get("drawnOn") or {}).get("on")
        check(f"{name}.drawn-on-it", on in {"cpu": ("cpu",), "gpu": ("gpu", "gpu-software")}[painter], on)

        # The caret on the text's last line.
        text.press_line(2)
        key("ctrl+End")
        height, before = text.room()[3], text.offset()
        notice(a)
        after = text.offset()
        seen = {"before": before, "after": after, "room": [height, text.room()[3]], "under the line": below(text, 59)}
        check(f"{name}.the-room-gets-shorter", text.focused() and abs(height - text.room()[3] - NOTICE) <= 1, seen)
        check(f"{name}.at-the-end.its-line-stays", before > 100 and below(text, 59) >= -SLACK and abs(after - before - NOTICE) <= SLACK, seen)
        notice(a)

        # On the last whole line in view, in the middle of the text: moved by no more than it needs.
        text.scroll(-300)
        before = text.offset()
        line = int((before + text.room()[3]) // LINE) - 1
        text.press_line(line)
        left = below(text, line)
        notice(a)
        after = text.offset()
        seen = {"line": line + 1, "before": before, "after": after, "under the line": [left, below(text, line)]}
        check(f"{name}.in-the-middle.its-line-stays", 100 < before < 900 and text.focused() and below(text, line) >= -SLACK and abs(after - before - (NOTICE - left)) <= SLACK, seen)
        notice(a)
        check(f"{name}.the-notice-leaves.nothing-moves", abs(text.offset() - after) <= 1, {"with": after, "without": text.offset()})

        # On a line that the shorter room still shows.
        before = text.offset()
        text.press_line(int(before // LINE) + 3)
        notice(a)
        check(f"{name}.a-line-still-in-view.nothing-moves", text.focused() and abs(text.offset() - before) <= 1, {"before": before, "after": text.offset()})
        notice(a)

        # Above the text: its room starts lower, and is shorter by as much.
        before = text.offset()
        line = int((before + text.room()[3]) // LINE) - 1
        text.press_line(line)
        notice(a, "above")
        seen = {"line": line + 1, "before": before, "after": text.offset(), "under the line": below(text, line)}
        check(f"{name}.a-notice-above.its-line-stays", below(text, line) >= -SLACK and text.offset() > before + 30, seen)
        notice(a, "above")

        # The window made smaller.
        before, height = text.offset(), text.room()[3]
        line = int((before + height) // LINE) - 1
        text.press_line(line)
        tall(a, HEIGHT - 80)
        seen = {"line": line + 1, "before": before, "after": text.offset(), "room": [height, text.room()[3]], "under the line": below(text, line)}
        check(f"{name}.a-smaller-window.its-line-stays", abs(height - text.room()[3] - 80) <= 1 and below(text, line) >= -SLACK and text.offset() > before + 40, seen)
        tall(a, HEIGHT)

        # Scrolled away from the caret: the person stays where they are.
        text.scroll(-400)
        before = text.offset()
        notice(a)
        check(f"{name}.scrolled-away.nothing-moves", text.focused() and before < 700 and below(text, line) < 0 and abs(text.offset() - before) <= 1,
              {"caret's line": line + 1, "before": before, "after": text.offset(), "under the line": below(text, line)})
        notice(a)

        # A form's last row, with the keyboard in it.
        a.action("last", "focus")
        time.sleep(0.4)
        x, y, w, h = node(a, "form")["bounds"]
        o = window_rect(a.p.pid)
        pointer("move", int(o["x"] + x + w / 2), int(o["y"] + y + 60))
        pointer("scroll", 900)
        time.sleep(0.8)
        notice(a)
        form, last = node(a, "form")["bounds"], node(a, "last")["bounds"]
        check(f"{name}.a-form.its-field-stays", "focused" in (node(a, "last").get("states") or []) and last[1] >= form[1] and last[1] + last[3] <= form[1] + form[3] + 8,
              {"form": form, "field": last})
    finally:
        a.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("shorter-field.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    for n, painter in enumerate(("cpu", "gpu")):
        try:
            judge(painter, n)
        except Exception as e:  # noqa: BLE001
            check(f"shorter-field.{painter}.ran", False, repr(e))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
