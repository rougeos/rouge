#!/usr/bin/env python3
"""A shell gets one size from a window that attaches with the size of its view (`terminal-size`;
T2918), test/app/terminalSize.tsx.

- `terminal-size.guessed`: attached with 24 rows by 80 columns, the shell is told one more size, the
  view's.
- `terminal-size.one`: attached with `measured()`, it is told none, and what it was attached with is
  the view's size, the same as above.
- `terminal-size.later`: a change of the view after that is still told.
- `terminal-size.prompt`: the prompt is not much later than when nothing is measured. The figures of
  five windows each are printed ("FIGURE").

Linux, in the headless session (tests/lib/session.sh).
  python3 terminal_size.py"""
import json, os, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402
from checks import check, failures  # noqa: E402


def said(a, what):
    return [json.loads(line.split(what + ": ", 1)[1]) for line in open(a.err_path) if what + ": " in line]


def until(value, timeout=15):
    end = time.time() + timeout
    while time.time() < end:
        got = value()
        if got:
            return got
        time.sleep(0.02)
    return None


def window(mode, then=lambda a: None):
    """What one window's shell was attached with and told, after a second with no more."""
    a = App(bundle=os.path.join(HERE, "app", "dist", "terminalSize.mjs"), size="640x420", n=64, env={"TS_MODE": mode})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        attached = until(lambda: said(a, "ts-attached"))
        time.sleep(1)
        resized = said(a, "ts-resized")
        more = then(a)
        if not attached:
            raise RuntimeError(f"{mode}: never attached: " + open(a.err_path).read()[-2000:])
        return attached[0], resized, more
    finally:
        a.stop()


def larger(a):
    before = len(said(a, "ts-resized"))
    a.action("larger")
    until(lambda: len(said(a, "ts-resized")) > before)
    time.sleep(0.5)
    return said(a, "ts-resized")[before:]


def grid(size):
    return {name: size[name] for name in ("columns", "rows")}


def main():
    guessed = [window("guessed") for _ in range(5)]
    measured = [window("measured", larger if at == 0 else lambda a: None) for at in range(5)]
    was, told = grid(guessed[0][0]), guessed[0][1]
    check("terminal-size.guessed", was == {"columns": 80, "rows": 24} and len(told) == 1 and told[0] != was, {"attached": was, "told": told})
    view = told[0] if told else None
    all_measured = [(grid(m[0]), m[1]) for m in measured]
    check("terminal-size.one", all(m == (view, []) for m in all_measured), {"view": view, "attached_and_told": all_measured})
    later = measured[0][2]
    check("terminal-size.later", len(later) == 1 and later[0] != view, {"told": later})
    ms = {name: [w[0]["ms"] for w in runs] for name, runs in (("guessed", guessed), ("measured", measured))}
    for name, times in ms.items():
        print(f"FIGURE terminal-size: {name}: from the app's first effect to the prompt written, ms {times}, median {statistics.median(times)}", flush=True)
    check("terminal-size.prompt", statistics.median(ms["measured"]) - statistics.median(ms["guessed"]) < 250, ms)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
