#!/usr/bin/env python3
"""The framed list (`<List variant="framed">`, T2834), in app/framedList.tsx, with the session's
keyboard and pointer. Linux, in the headless session.

- `framed-list.height`: as high as its rows where they fit, a 60-character id among them, each row
  36 pt; with 150 items, cut through the middle of a row, at most 268 pt.
- `framed-list.mounted`: of 150 items only those near the view are built.
- `framed-list.keys`: the arrows pass over headings and the row that cannot be chosen; Home and End
  scroll to the ends and choose nothing; typing goes to a name.
- `framed-list.return`: Return is not taken, with a row chosen or none, and opens nothing.
- `framed-list.press`: one press chooses, two open; a press on a heading or on the row that cannot be
  chosen does neither.
- `framed-list.room`: a row cut at an edge, pressed, ends 4 pt from it.
- `framed-list.ring`: with the keyboard's focus, and not after a press, a ring is around the frame.
- `framed-list.right-to-left`: in a language read from the right, the picture leads at the right and
  the note ends at the left.
- `framed-list.read`: assistive technology is told the list, each row by its words, its place among
  the items, and no heading as a row.

    python3 framed_list.py

Exit status: the number of failures."""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed  # noqa: E402
from reading import bounds, focused, node, out, text_in  # noqa: E402
import png  # noqa: E402
from kitapp import App, pointer, window_rect  # noqa: E402
from atspi import Client  # noqa: E402
from assistive import told  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "framedList.mjs")
# Half a point: an edge the display's pixels may round.
NEAR = 0.6
LONG = "de.beispiel.Fotobearbeitungsprogramm.Testfassung.Anwendung02"
APPS = ["books", "preview", "shut", "browser", "photo"]


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.3)


def press(a, x, y, times=1):
    window = window_rect(a.p.pid)
    pointer("move", int(window["x"] + x), int(window["y"] + y))
    for _ in range(times):
        pointer("click")
    time.sleep(0.6)
    a.inspect.idle(5)


def middle(a, id):
    x, y, w, h = bounds(a, id)
    return x + w / 2, y + h / 2


def built(a):
    return sorted((b[1], b[3], i) for i in range(150) if (b := bounds(a, f"many-i{i}")))


def heights(a):
    rows = {i: bounds(a, f"apps-{i}")[3] for i in APPS}
    frame = bounds(a, "apps")[3]
    want = 4 + 2 * 28 + 5 * 36 + 4
    check("framed-list.height.fits", abs(frame - want) <= NEAR and all(abs(h - 36) <= NEAR for h in rows.values()), {"frame": frame, "want": want, "rows": rows, "long": len(LONG)})
    frame = bounds(a, "many")[3]
    check("framed-list.height.cut", abs(frame - 266) <= NEAR, {"frame": frame, "want": 266})
    check("framed-list.mounted", 6 <= len(built(a)) <= 30, {"built": len(built(a))})


def keys(a):
    click(a, "apps-books")
    settle(a)
    check("framed-list.keys.focus", focused(a) == ["apps"] and out(a, "chosen") == "books", [focused(a), out(a, "chosen")])
    went = []
    for name in ("Down", "Down", "Down", "Down", "Up"):
        key(name)
        settle(a)
        went.append(out(a, "chosen"))
    check("framed-list.keys.arrows", went == ["preview", "browser", "photo", "photo", "browser"], went)
    typed("pre")
    settle(a)
    named = out(a, "chosen")
    time.sleep(1.2)
    typed("ro")
    settle(a)
    check("framed-list.keys.typing", named == "preview" and out(a, "chosen") == "preview", [named, out(a, "chosen")])
    time.sleep(1.2)

    click(a, "many-i0")
    settle(a)
    key("End")
    settle(a)
    rows, frame = built(a), bounds(a, "many")
    last = bounds(a, "many-i149")
    space = last and frame[1] + frame[3] - last[1] - last[3]
    check("framed-list.keys.end", last is not None and 3.4 <= space <= 5.1 and out(a, "many") == "i0", {"space": space, "chosen": out(a, "many"), "built": len(rows)})
    key("Home")
    settle(a)
    first = bounds(a, "many-i0")
    space = first and first[1] - bounds(a, "many")[1]
    # The heading and the room above it.
    check("framed-list.keys.home", first is not None and abs(space - 32) <= 1.1 and out(a, "many") == "i0", {"space": space, "chosen": out(a, "many")})


def returns(a):
    click(a, "apps-books")
    settle(a)
    before = int(out(a, "returns"))
    key("Return")
    settle(a)
    check("framed-list.return.chosen", int(out(a, "returns")) == before + 1 and out(a, "opened") == "-" and out(a, "chosen") == "books", [before, out(a, "returns"), out(a, "opened")])


def presses(a):
    press(a, *middle(a, "apps-browser"))
    check("framed-list.press.one", out(a, "chosen") == "browser" and out(a, "opened") == "-", [out(a, "chosen"), out(a, "opened")])
    press(a, *middle(a, "apps-shut"), times=2)
    check("framed-list.press.disabled", out(a, "chosen") == "browser" and out(a, "opened") == "-", [out(a, "chosen"), out(a, "opened")])
    x, y, w, h = bounds(a, "apps-books")
    press(a, x + w / 2, y - 14, times=2)
    check("framed-list.press.heading", out(a, "chosen") == "browser" and out(a, "opened") == "-", [out(a, "chosen"), out(a, "opened")])
    press(a, *middle(a, "apps-preview"), times=2)
    check("framed-list.press.two", out(a, "chosen") == "preview" and out(a, "opened") == "preview", [out(a, "chosen"), out(a, "opened")])


def room(a):
    for name, edge, wheel in (("below", "end", 0), ("above", "start", 1000)):
        a.inspect.call("scroll", id="many-list", y=wheel + 10 if edge == "start" else 0)
        settle(a)
        frame = bounds(a, "many")
        top, end = frame[1], frame[1] + frame[3]
        cut = [(y, h, i) for y, h, i in built(a) if (min(y + h, end) - max(y, top)) >= 6 and (y + h > end + 1 if edge == "end" else y < top - 1)]
        if not cut:
            check(f"framed-list.room.{name}", False, {"no row is cut": built(a)[:8], "view": [top, end]})
            continue
        y, h, i = cut[0]
        press(a, frame[0] + frame[2] / 2, (max(y, top) + min(y + h, end)) / 2)
        now = bounds(a, f"many-i{i}")
        space = end - now[1] - now[3] if edge == "end" else now[1] - top
        # The frame's hairline is within the room.
        check(f"framed-list.room.{name}", 3.4 <= space <= 5.1 and out(a, "many") == f"i{i}", {"space": space, "row": now, "view": [top, end]})


def blue(a):
    """How many blue points lie along the left edge of the Apps frame, 3 points to each side."""
    path = os.path.join(os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results"), "framed-list.png")
    a.inspect.snapshot(path)
    x, y, _, h = bounds(a, "apps")
    _, _, rows = png.read(path)
    return sum(1 for row in rows[int(y) + 20:int(y + h) - 20] if any(b > r + 60 for r, _, b in row[max(int(x) - 3, 0):int(x) + 4]))


def ring(a):
    click(a, "apps-books")
    settle(a)
    pressed = blue(a)
    key("Down")
    settle(a)
    keyed = blue(a)
    check("framed-list.ring", pressed == 0 and keyed > 100, {"after_a_press": pressed, "after_a_key": keyed})


def turned():
    # A language is taken only with a catalog beside the bundle; an empty one keeps the English words.
    locales = os.path.splitext(BUNDLE)[0] + ".locales"
    os.makedirs(locales, exist_ok=True)
    with open(os.path.join(locales, "ar.json"), "w") as f:
        f.write('{"messages":{}}')
    a = App(bundle=BUNDLE, size="700x420", n=1, cwd=KIT, env={"KIT_LANG": "ar"})
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        settle(a)
        row = node(a, "apps-preview")
        name, note = text_in(row, "Preview"), text_in(row, "Your default")
        check("framed-list.right-to-left", bool(name and note) and note[0] + note[2] < name[0] and name[0] + name[2] < row["bounds"][0] + row["bounds"][2] - 30,
              {"row": row.get("bounds"), "name": name, "note": note})
        a.inspect.snapshot(os.path.join(os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results"), "framed-list-rtl.png"))
    finally:
        a.stop()


def read(a):
    c = Client(a.p.pid)
    time.sleep(1.0)
    box = c.find("Apps", role=None)
    rows = told(c, box["path"]) if box else []
    want = [("Books", 1), ("Preview, Your default", 2), ("Robot, Not available", 3), ("Browser", 4), (f"Fotostudio, {LONG}", 5)]
    got = [(name, place) for place, _, name, _ in rows]
    check("framed-list.read.rows", got == want and all(size == 5 for _, size, _, _ in rows), {"box": bool(box), "got": got, "sizes": [r[1] for r in rows]})


def main():
    if not os.path.exists(BUNDLE):
        check("framed-list.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    session = os.path.join(KIT, "tests", "lib", "session.sh")
    subprocess.run([session, "assistive", "on"], check=True, capture_output=True, timeout=10)
    a = None
    try:
        a = App(bundle=BUNDLE, size="700x420", cwd=KIT)
        a.wait_first_frame(30)
        a.wait_sockets()
        settle(a)
        for part in (heights, ring, keys, returns, presses, room, read):
            try:
                part(a)
            except Exception as e:
                check(f"framed-list.{part.__name__}", False, repr(e))
    finally:
        if a:
            a.stop()
        subprocess.run([session, "assistive", "off"], capture_output=True, timeout=10)
    try:
        turned()
    except Exception as e:
        check("framed-list.right-to-left", False, repr(e))
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
