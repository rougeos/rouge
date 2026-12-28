#!/usr/bin/env python3
"""Where lines of Korean break (`korean-lines`; T2236): at its spaces, and inside a word only where
the word alone is wider than the line.

test/app/koreanLines.tsx draws each case twice: wrapping in a box, and with its lines given by hand
in a box of the same width. `korean-lines.NAME` passes when the two are the same picture and the
one given by hand is as many lines tall as it was written with (so none of them wrapped again).

The names: `words`, `long` (a word wider than its line), `latin`, `digits`, the two brackets,
`percent`, `quotes`, `full-stop` (Hangul touching other things), `han` (Chinese before Korean),
`chinese`, `chinese-comma` and `japanese` (as before the rule), `rich` (a text with a bold word),
`clamp` (cut after two lines), `area-words`, `area-long` and `area-latin` (a text area, the last
two with a word wider than it) and `area-typed` (the sentence while it is typed).

Linux, in the headless session (tests/lib/session.sh), with Noto Sans CJK.
  python3 korean_lines.py"""
import os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
import caret as C  # noqa: E402

# Lines of each case as written by hand.
CASES = {
    "words": 3, "long": 3, "latin": 2, "digits": 2, "after-bracket": 2, "before-bracket": 2,
    "percent": 2, "quotes": 2, "full-stop": 2, "han": 2, "chinese": 3, "chinese-comma": 2,
    "japanese": 3, "rich": 3, "clamp": 2, "area-words": 3, "area-long": 2, "area-latin": 2,
    "area-typed": 3,
}
SENTENCE = "오늘은 날씨가 정말 좋아서 산책을 갔어요"


def node(a, id):
    return find(a.tree(), id) or {}


def click(a, id):
    b = node(a, id)["bounds"]
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2))
    time.sleep(0.15)
    pointer("click")


def picture(a, id, shots):
    path = os.path.join(shots, f"{id}.png")
    a.inspect.call("snapshot", path=path, id=id)
    return C.read_png(path)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "koreanLines.mjs"), size="1100x640", n=63)
    shots = os.environ.get("KIT_SHOTS") or tempfile.mkdtemp()
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        click(a, "area-typed-field")
        time.sleep(0.3)
        subprocess.run(["wtype", SENTENCE], check=True, capture_output=True, timeout=10)
        time.sleep(0.3)
        click(a, "elsewhere")
        time.sleep(0.5)
        a.inspect.idle(5)
        # The height of one line, from a case of each size that cannot wrap again.
        line = {"label": node(a, "latin-want")["bounds"][3] / 2, "area": 16}
        for name, lines in CASES.items():
            got = picture(a, name, shots)
            want = picture(a, f"{name}-want", shots)
            height = node(a, f"{name}-want")["bounds"][3]
            if name.startswith("area-"):
                height -= 8  # The area's height is its lines and 8 points around them.
                told = round(height / line["area"])
            else:
                told = round(height / line["label"])
            same = got[:2] == want[:2] and got[2] == want[2]
            differing = None if got[:2] != want[:2] else sum(p != q for r, s in zip(got[2], want[2]) for p, q in zip(r, s))
            check(f"korean-lines.{name}", same and told == lines,
                  {"size": got[:2], "want_size": want[:2], "pixels_differing": differing, "lines_by_hand": told, "expected": lines})
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
