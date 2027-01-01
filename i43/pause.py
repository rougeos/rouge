"""Notes (T3099): typing, a short pause, typing again and Quit right after the last key; nothing may be missing."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
NOTES = "com.rougeos.Notes"


def said():
    p.ui()
    return " ".join(str(t) for t in p.texts("Notes"))


def chords(text):
    return ["spc" if c == " " else "ret" if c == "\n" else c for c in text]


launch(p, "notes", NOTES, settle=6)
d.key("ctrl+n")
time.sleep(2)
# Two lines the list shows, then the body below them, where writes are held.
d.keys(*chords("head line\nsecond line\nthird line\n"), gap=0.04)
time.sleep(3)
p.shot("pause-start")
words = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel"]
# (pause before the last burst, gap between its keys): a pause shorter and longer than the held write, and no gap at all.
for i, (rest, gap) in enumerate([(0.2, 0.04), (0.6, 0.04), (1.0, 0.04), (0.1, 0.01), (0.45, 0.01), (2.5, 0.04), (0.3, 0.005), (0.4, 0.02)]):
    first, last = words[i] + " one ", words[i] + " two\n"
    d.keys(*chords(first), gap=0.04)
    time.sleep(rest)
    d.keys(*chords(last), "ctrl+q", gap=gap)
    end = time.monotonic() + 15
    while wins(p, NOTES) and time.monotonic() < end:
        time.sleep(0.5)
    gone = not wins(p, NOTES)
    time.sleep(2)
    launch(p, "notes", NOTES, settle=6)
    got = said()
    p.shot(f"pause-{i + 1}")
    verdict(f"notes: nothing missing after pause {rest} s and Quit on the last key ({i + 1})",
            gone and (first + words[i] + " two").strip() in got.replace("\n", " "), quit=gone, tail=got[-300:])
    # The caret goes to the end again, as a person would press there.
    d.key("ctrl+end")
    time.sleep(0.5)
got = said()
say("at the end:", got[-900:])
verdict("notes: every burst is there at the end", all(w + " one" in got and w + " two" in got for w in words), tail=got[-600:])
summary()
