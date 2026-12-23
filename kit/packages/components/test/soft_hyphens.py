#!/usr/bin/env python3
"""Soft hyphens (U+00AD; T958), read from pictures of test/app/softHyphens.tsx's boxes: a word may be
broken at one, and the line that ends there shows a hyphen.

- `soft-hyphens.lines.<case>`: a text with marks is the same picture as the lines it must take,
  written out one by one with a hyphen of their own: one mark, one in every syllable, a line set to
  the end or to the center (so the hyphen is a part of the line's width), Finnish, two marks in a row
  with one at the text's end, a mark before a space.
- `....room.tight`, `....room.loose`: in a box one point too narrow for the word and its hyphen the
  word is cut without one, and in a box that has the room it has it.
- `....clamp`: a text cut at its third line shows the hyphen of its second.
- `....width`: made wide, the box shows the text on one line with no hyphen; narrow again, with it.
- `....unbroken`: with room for all of it, a marked text is the same picture as one without marks.
- `....said-whole`: a screen reader is given the text, and an accessibility label, without the marks.
- `....area.<state>`: in a text area the marked text is the same picture as one with a hyphen written
  in it: at rest, with the line that ends at the mark selected, and with the hyphen alone selected.
- `....copied-as-written`: selected and pasted into a field, the text still has its marks.
- `....no-font-looked-up`: a word with a mark opens no more font files than one without.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/soft-hyphens/.
  python3 soft_hyphens.py"""
import ctypes, json, os, struct, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find, pointer, window_rect  # noqa: E402
from checks import check, failures, not_judged  # noqa: E402
from driving import click, key  # noqa: E402
from truncate_middle import differing, is_inked  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "soft-hyphens")
CASES = ("one", "every", "end", "center", "finnish", "two", "space")
MARK = "\u00ad"
TEXT = f"Keine Wiederherstellungs{MARK}punkte"
IN_OPEN = 0x20


def start(n, **env):
    a = App(bundle=os.path.join(HERE, "app", "dist", "softHyphens.mjs"), size="800x900", n=n, env=env)
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def picture(a, id):
    p = os.path.join(SHOTS, f"{id}.png")
    a.inspect.call("snapshot", path=p, id=id)
    return C.read_png(p)


def same(a, name, id, want=None):
    got, want = picture(a, f"sh-{id}-box"), picture(a, f"sh-{want or id}-want-box")
    d = differing(got, want)
    check(f"soft-hyphens.{name}", d == 0 and is_inked(want), {"pixels that differ": d, "size": got[:2], "want": want[:2]})


def pasted(a):
    lines = [line for line in open(a.err_path) if "sh-into: " in line]
    return json.loads(lines[-1].split("sh-into: ", 1)[1]) if lines else None


def copied(a):
    """The text selected from its first letter to past its last, copied, and pasted into the field."""
    x, y, w, h = find(a.tree(), "sh-read")["bounds"]
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + x + 1), int(o["y"] + y + 6))
    pointer("down")
    for i in range(1, 9):
        pointer("move", int(o["x"] + x + 1 + (w - 4) * i / 8), int(o["y"] + y + 6 + (h - 12) * i / 8))
    pointer("up")
    key("ctrl+c")
    click(a, "sh-into")
    key("ctrl+v")
    end = time.time() + 5
    while pasted(a) is None and time.time() < end:
        time.sleep(0.05)
    return pasted(a)


def area(a):
    """The marked text area against the one with a written hyphen, each brought to the same state."""
    states = {"rest": (), "line": ("ctrl+Home", "Down", "shift+End"), "hyphen": ("Left", "End", "shift+Left")}
    got = {}
    for id in ("sh-area", "sh-area-want"):
        for state, keys in states.items():
            if state == "line":
                click(a, id)
            for k in keys:
                key(k)
            a.inspect.idle(5)
            p = os.path.join(SHOTS, f"{id}-{state}.png")
            a.inspect.call("snapshot", path=p, id=f"{id}-box")
            got[id, state] = C.read_png(p)
    # Both are focused, so what differs between them is the highlight: a line's against a hyphen's.
    highlight = differing(got["sh-area", "line"], got["sh-area", "hyphen"])
    for state in states:
        d = differing(got["sh-area", state], got["sh-area-want", state])
        check(f"soft-hyphens.area.{state}", d == 0 and (state == "rest" or highlight > 500), {"pixels that differ": d, "highlighted beside the hyphen": highlight})


class Opened:
    """The font files of the system opened by anyone since the last read."""

    def __init__(self):
        libc = ctypes.CDLL(None)
        self.fd = libc.inotify_init1(os.O_NONBLOCK)
        self.folders = [d for d, _, names in os.walk("/usr/share/fonts") if names]
        for d in self.folders:
            libc.inotify_add_watch(self.fd, d.encode(), IN_OPEN)

    def read(self):
        got = set()
        while True:
            try:
                b = os.read(self.fd, 1 << 16)
            except BlockingIOError:
                return got
            while b:
                _, _, _, n = struct.unpack("iIII", b[:16])
                name = b[16:16 + n].rstrip(b"\0").decode()
                if name:
                    got.add(name)
                b = b[16 + n:]


def fonts():
    watch = Opened()
    if not watch.folders:
        return not_judged("soft-hyphens.no-font-looked-up", "no fonts under /usr/share/fonts", {})
    got = {}
    for only in ("plain", "marked"):
        watch.read()
        a = start(64, SH_ONLY=only)
        try:
            time.sleep(0.5)
            got[only] = watch.read()
        finally:
            a.stop()
    more = sorted(got["marked"] - got["plain"])
    check("soft-hyphens.no-font-looked-up", not more, {"without": len(got["plain"]), "with": len(got["marked"]), "more": more[:6]})


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = start(63)
    try:
        tree = a.tree()
        for c in CASES:
            same(a, f"lines.{c}", c)
        same(a, "clamp", "clamp")
        same(a, "unbroken", "wide")
        for step, want in (("narrow", "one"), ("wide", None), ("narrow-again", "one")):
            if step != "narrow":
                a.action("sh-width")
                a.inspect.idle(5)
            same(a, f"width.{step}", "width", want)
        said = {id: (find(tree, id) or {}).get("label") for id in ("sh-one", "sh-every", "sh-named")}
        want = {"sh-one": TEXT.replace(MARK, ""), "sh-every": TEXT.replace(MARK, ""), "sh-named": "Benannt"}
        check("soft-hyphens.said-whole", said == want, {k: ascii(v) for k, v in said.items()})
        area(a)
        got = copied(a)
        check("soft-hyphens.copied-as-written", got == TEXT, ascii(got))
        line = find(tree, "sh-line")["bounds"][2]
        a.inspect.snapshot(os.path.join(SHOTS, "window.png"))
    finally:
        a.stop()
    # Room for the word and not its hyphen, and for both.
    a = start(63, SH_TIGHT=str(line - 1), SH_LOOSE=str(line + 1))
    try:
        for room in ("tight", "loose"):
            same(a, f"room.{room}", room)
    finally:
        a.stop()
    fonts()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
