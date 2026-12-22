#!/usr/bin/env python3
"""Word breaks in Japanese come from the system's dictionaries (`word-breaks`; T042). On Linux the
renderer finds Japanese, Chinese, Thai, Lao, Khmer and Burmese word boundaries through the system's
ICU (libicuuc, loaded by name when such text is first met); without it, it falls back to rules
that make each ideograph a word, and says nothing. So this is the reading that ICU is there and
found, for the image's graphics run as for the workflow.

- `word-breaks.japanese`: test/app/wordBreaks.tsx, a field holding 東京 five times with no space.
  A double-click on its third character, then "X" typed over the selection: the field reads the
  text with one 東京 replaced by X (with ICU), not one ideograph (without).

Its failing form is argued, not seen: without ICU the renderer's rules make each ideograph a word
(rune-text's segmenter/unix.rs), so one character would be replaced ("東京X京東京..."); no build
without ICU was run (T042).

UNJUDGED, not PASS, when the machine has no libicuuc (ldconfig -p): then the fallback is what is
expected.
Linux, in the headless session (tests/lib/session.sh).
  python3 word_breaks.py"""
import os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, pointer, window_rect  # noqa: E402
from behaviour import check, failures  # noqa: E402

TEXT = "東京東京東京東京東京"


def has_icu():
    out = subprocess.run(["ldconfig", "-p"], capture_output=True, text=True, timeout=30).stdout
    return re.search(r"\blibicuuc\.so\.\d+", out) is not None


def typed(a):
    lines = [line for line in open(a.err_path) if "wb-typed: " in line]
    return lines[-1].split("wb-typed: ", 1)[1].rstrip("\n") if lines else None


def main():
    if not has_icu():
        print("UNJUDGED word-breaks.japanese: no libicuuc on this machine (ldconfig -p)", flush=True)
        sys.exit(0)
    a = App(bundle=os.path.join(HERE, "app", "dist", "wordBreaks.mjs"), size="480x200", n=62)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        b = find(a.tree(), "wb-field")["bounds"]
        o = window_rect(a.p.pid)
        # The third character: the text starts a few points in, and an ideograph at the field's
        # size is about 13 points wide; any character but the first two would do.
        x, y = o["x"] + b[0] + 8 + 13 * 2.5, o["y"] + b[1] + b[3] / 2
        pointer("move", int(x), int(y))
        time.sleep(0.15)
        pointer("click")
        pointer("click")
        time.sleep(0.3)
        subprocess.run(["wtype", "X"], capture_output=True, timeout=5)
        time.sleep(0.3)
        a.inspect.idle(5)
        value = typed(a)
    finally:
        a.stop()
    word = value is not None and value.count("X") == 1 and value.replace("X", "東京") == TEXT
    check("word-breaks.japanese", word, {"value": value, "word_replaced": "東京" if word else None})
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
