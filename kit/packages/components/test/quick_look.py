#!/usr/bin/env python3
"""Quick Look over a list, with real keys, a real pointer and real files (T102;
test/app/quickLook.tsx): the list lies under the panel, and its first picture's file opens 1.5 s
after it is asked for, the others' after 0.1 s. The orders a late file can come in are in
quickLook.test.mjs; here is what only a window shows:

  - Space shows the panel with the thumbnail while the file is not there, and dismisses it; Escape
    dismisses it;
  - the arrows go on moving the list's selection, and the panel follows;
  - the late first picture is not drawn over the item stepped to, and its file is closed;
  - a press on the panel does not reach the row under it, and the list keeps the keys after a press
    on the picture and after one on a control; a row beside the panel still takes its press;
  - Space held down shows the panel once, however often the key repeats;
  - from a list and from a table, on a row the app selected and on one pressed: Up and Down move the
    selection a row at a time with the panel open, and after it is dismissed; the picture drawn is
    each row's own;
  - the picture drawn is the file's (its color, from the window's pixels);
  - dismissed and shown again at once, on the same item, the thumbnail is drawn again, whether its
    picture was still loading or on screen; a step to an item whose file opens late keeps the
    picture before it until its own is there;
  - in a window with a Cancel button, Escape goes from the top down, one thing at each: a menu or a
    dialog over the panel, then the panel, then Cancel (T1070).

Linux, in the headless session (tests/lib/session.sh).
  python3 quick_look.py"""
import os, shutil, sys, tempfile, time
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find, centre, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import bounds, focused, out  # noqa: E402

RED, BLUE, GREEN = (0xc0, 0x30, 0x30), (0x30, 0x50, 0xc0), (0x30, 0xa0, 0x40)


def near(c, want):
    return max(abs(c[i] - want[i]) for i in range(3)) <= 6


def picture_color(a, work):
    """The color in the middle of the panel's picture area, from the window's pixels."""
    b = bounds(a, "ql")
    path = os.path.join(work, "shot.png")
    a.inspect.call("snapshot", path=path, rect=[int(b[0]), int(b[1]), int(b[2]), int(b[3])])
    im = Image.open(path).convert("RGB")
    return im.getpixel((im.width // 2, int(im.height * 0.55)))


def run(a, work):
    shown = lambda id="ql": find(a.tree(), id) is not None
    name = lambda: (find(a.tree(), "ql-name") or {}).get("label") or (find(a.tree(), "ql-name") or {}).get("text")

    color = lambda: picture_color(a, work)

    key("space")
    check("quick-look.space-shows", wait_for(shown) and out(a, "selected") == "f0", {"name": name()})
    seen = color()
    check("quick-look.thumbnail-first", near(seen, GREEN) and not shown("ql-size"), {"color": seen})

    # Stepped away from while its file is not open yet: 1.5 s later it must not be drawn.
    key("Down")
    wait_for(lambda: shown("ql-size"))
    first = (out(a, "selected"), color())
    time.sleep(2)
    later = (out(a, "selected"), color(), out(a, "open"))
    check("quick-look.arrow-steps", first[0] == "f1" and near(first[1], BLUE), first)
    check("quick-look.late-picture-dropped", later[0] == "f1" and near(later[1], BLUE) and later[2] == "0", later)

    # The panel lies over the rows.
    p, l = bounds(a, "ql"), bounds(a, "files")
    x, y = centre(a, "ql")
    check("quick-look.over-the-list", l[1] < p[1] and l[0] + l[2] > p[0] + p[2] and l[1] + l[3] > p[1] + 60, {"panel": p, "list": l})
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.3)
    check("quick-look.press-stops-at-panel", out(a, "selected") == "f1" and shown(), out(a, "selected"))
    key("Down")
    wait_for(lambda: out(a, "selected") == "f2")
    check("quick-look.keys-after-press-on-picture", out(a, "selected") == "f2", out(a, "selected"))
    # The panel has no buttons of its own to step or to open with: the list's arrows step.
    check("quick-look.no-step-or-open-buttons", not any(shown(f"ql-{id}") for id in ("previous", "next", "open")), None)
    key("Down")
    key("Down")
    wait_for(lambda: out(a, "selected") == "f4")
    key("Up")
    wait_for(lambda: out(a, "selected") == "f3")
    check("quick-look.keys-go-on", out(a, "selected") == "f3", out(a, "selected"))

    # A row beside the panel.
    lx = centre(a, "ql")[0] - p[2] / 2 - 40
    ly = centre(a, "ql")[1]
    pointer("move", int(lx), int(ly))
    pointer("click")
    time.sleep(0.3)
    beside = out(a, "selected")
    check("quick-look.row-beside-takes-press", beside not in ("f3", None) and shown(), beside)

    key("Escape")
    dismissed = wait_for(lambda: not shown())
    time.sleep(0.3)
    # Once: the panel hears Escape as an overlay, and the same key is in the shortcut table.
    check("quick-look.escape-dismisses", dismissed and out(a, "said").endswith("close") and out(a, "said").count("close") == 1, out(a, "said"))
    # Space alone would not tell: with no focus at all it still reaches the window's commands.
    key("Up")
    moved = wait_for(lambda: out(a, "selected") != beside)
    check("quick-look.keys-after-escape", moved and focused(a) == ["files"], {"selected": out(a, "selected"), "before": beside, "focused": focused(a)})
    key("space")
    again = wait_for(shown)
    key("space")
    check("quick-look.space-dismisses", bool(again) and wait_for(lambda: not shown()), {"shown again": bool(again)})
    key("space")
    wait_for(shown)
    click(a, "ql-close")
    check("quick-look.close-button", wait_for(lambda: not shown()), out(a, "said"))
    before = out(a, "selected")
    key("Down")
    check("quick-look.keys-after-close-button", wait_for(lambda: out(a, "selected") != before), {"before": before, "after": out(a, "selected"), "focused": focused(a)})
    # The key Space (evdev 57) of the session's keyboard with a desktop's keymap, whose keys repeat
    # (after 600 ms, 25 a second); wtype's never do.
    runs = int(out(a, "runs"))
    pointer("key", 57, "down")
    time.sleep(1.4)
    pointer("key", 57, "up")
    time.sleep(0.3)
    held = {"runs": int(out(a, "runs")) - runs, "repeats": int(out(a, "repeats")), "shown": shown()}
    check("quick-look.held-space-shows-once", held["runs"] == 1 and held["repeats"] >= 5 and held["shown"], held)
    key("Escape")
    wait_for(lambda: not shown())
    check("quick-look.no-file-left-open", wait_for(lambda: out(a, "open") == "0"), out(a, "open"))


def arrows(a, work, what):
    """Up and Down with the panel open, over `what`, from the row "f3" the app selected at the
    start; then again from a row pressed. Each step says what had the focus and the color drawn:
    red in even rows' pictures, blue in odd rows', the thumbnail green."""
    shown = lambda: find(a.tree(), "ql") is not None

    def steps(name, start):
        seen = [("start", out(a, "selected"), focused(a))]
        key("space")
        opened = wait_for(shown)
        drawn = []

        def look(row):
            want = BLUE if row % 2 else RED
            wait_for(lambda: near(picture_color(a, work), want))
            drawn.append((f"f{row}", picture_color(a, work), near(picture_color(a, work), want)))

        seen.append(("space", out(a, "selected"), focused(a)))
        if opened:
            look(start)
        for k, by in (("Down", 1), ("Down", 1), ("Up", -1)):
            start += by
            key(k)
            wait_for(lambda: out(a, "selected") == f"f{start}")
            seen.append((k, out(a, "selected"), focused(a)))
            if opened:
                look(start)
        key("space")
        closed = wait_for(lambda: not shown())
        key("Up")
        wait_for(lambda: out(a, "selected") == f"f{start - 1}")
        seen.append(("closed, Up", out(a, "selected"), focused(a)))
        want = ["f%d" % n for n in (start - 1, start - 1, start, start + 1, start, start - 1)]
        check(f"quick-look.arrows-{what}-{name}", bool(opened) and bool(closed) and [s[1] for s in seen] == want, seen)
        check(f"quick-look.pictures-{what}-{name}", len(drawn) == 4 and all(d[2] for d in drawn), drawn)

    steps("row-selected", 3)
    # The row pressed: the selected one's place, two rows down, left of the panel.
    b, o = bounds(a, "files"), window_rect(a.p.pid)
    pointer("move", int(o["x"] + b[0] + 40), int(o["y"] + b[1] + b[3] * 0.4))
    pointer("click")
    wait_for(lambda: out(a, "selected") != "f3")
    steps("row-pressed", int(out(a, "selected")[1:]))


def reopened(a, work):
    """The thumbnail of an item shown again just after the panel that drew it has left, and a step
    to the next one. It starts on the row "f18": it and the last open late, so that what is drawn
    before is the thumbnail."""
    shown = lambda id="ql": find(a.tree(), id) is not None

    def thumbnail(name):
        # Drawn before the file's own picture is there, not after it.
        drawn = wait_for(lambda: near(picture_color(a, work), GREEN), 6)
        check(f"quick-look.thumbnail-{name}", drawn and not shown("ql-size"), {"color": picture_color(a, work), "picture shown": shown("ql-size")})

    def again():
        runs = int(out(a, "runs"))
        key("space")
        key("space")
        wait_for(lambda: int(out(a, "runs")) == runs + 2 and shown())

    key("space")
    wait_for(shown)
    thumbnail("first-time")
    again()
    thumbnail("again-while-loading")
    drawn = wait_for(lambda: shown("ql-size") and near(picture_color(a, work), RED), 30)
    check("quick-look.picture-after-again", drawn, picture_color(a, work))
    again()
    thumbnail("again-after-the-picture")
    drawn = wait_for(lambda: shown("ql-size") and near(picture_color(a, work), RED), 30)
    check("quick-look.picture-after-again-twice", drawn, picture_color(a, work))
    key("Down")
    stepped = wait_for(lambda: out(a, "selected") == "f19")
    check("quick-look.stepped-to-the-last", stepped, out(a, "selected"))
    # Its file opens late: the picture before it stands until its own is there (T650).
    time.sleep(1)
    check("quick-look.the-last-picture-stands", near(picture_color(a, work), RED), picture_color(a, work))
    drawn = wait_for(lambda: shown("ql-size") and near(picture_color(a, work), BLUE), 30)
    check("quick-look.picture-after-step", drawn, picture_color(a, work))


def escapes(a, work):
    """What each Escape does, and nothing beside it, in a window with a Cancel button."""
    there = lambda id: find(a.tree(), id) is not None

    def escape(gone, said):
        # Long enough that what one Escape did too much is there to see.
        key("Escape")
        went = wait_for(lambda: not there(gone)) if gone else True
        wait_for(lambda: out(a, "said") == said)
        time.sleep(0.3)
        return went and out(a, "said") == said

    key("space")
    wait_for(lambda: there("ql"))
    panel = escape("ql", "close")
    seen = out(a, "said")
    check("quick-look.escape-panel-then-cancel", panel and escape(None, "close,cancel"), {"after_one": seen, "after_two": out(a, "said")})

    key("space")
    wait_for(lambda: there("ql"))
    click(a, "menu")
    opened = wait_for(lambda: there("menu-menu"))
    menu = escape("menu-menu", "close,cancel") and there("ql")
    check("quick-look.escape-menu-over-the-panel", bool(opened) and menu, {"opened": bool(opened), "panel": there("ql"), "said": out(a, "said")})
    click(a, "ask")
    opened = wait_for(lambda: there("dialog"))
    dialog = escape("dialog", "close,cancel,dialog") and there("ql")
    check("quick-look.escape-dialog-over-the-panel", bool(opened) and dialog, {"opened": bool(opened), "panel": there("ql"), "said": out(a, "said")})
    down = escape("ql", "close,cancel,dialog,close") and escape(None, "close,cancel,dialog,close,cancel")
    check("quick-look.escape-the-rest-of-the-way", down, out(a, "said"))


def launched(check_app, env):
    work = tempfile.mkdtemp(prefix="kit-quick-look-")
    a = App(bundle=os.path.join(HERE, "app", "dist", "quick_look.mjs"), size="760x560", env={"QL_DIR": work, **env})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        check_app(a, work)
    finally:
        a.stop()
        shutil.rmtree(work, ignore_errors=True)


def main():
    for what in ("table", "list"):
        launched(lambda a, work, what=what: arrows(a, work, what), {"QL_FROM": what, "QL_START": "f3"})
    launched(run, {})
    launched(escapes, {"QL_CANCEL": "1"})
    launched(reopened, {"QL_LATE": "3000", "QL_START": "f18"})
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
