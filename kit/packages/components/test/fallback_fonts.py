#!/usr/bin/env python3
"""Fallback fonts are loaded before the frame that needs them is drawn (`fallback-fonts`; D70, the
first frame is the settled one; T356). Text in a script none of the window's loaded fonts covers
must draw in its fallback font from its first frame: never a frame of missing-glyph boxes that a
later frame corrects. Our backend asks the renderer for this (`fallback_fonts_before_drawing`);
without it, a live window draws such text at once with the fonts it has and loads the fallback
on a background thread, and the box shows the boxes until it arrives.

- `fallback-fonts.first-frame`: in each of STARTS fresh starts of test/app/fallbackFonts.tsx, held
  to two cores with a busy loop on each (a loaded runner, where the background load is late),
  Hebrew lines are shown, then Arabic lines, each the first text of its script in the process;
  every sampled picture of each change is the one before it or the settled one
  (tests/lib/frames.py, `watch`).

How strong a pass is. This catches a race, so it can pass without the fix. Measured on the remote
build machine without it (18 cores, the window held to two of them beside busy loops): a canvas
start showed the boxes in 3 of 60 starts; this check's own rate is in its task's log (T356).
At the rate this check was measured at (p a start, below), STARTS starts all pass with
probability (1 - p) ** STARTS; with p = 0.1 and 30 starts that is 4%, so a run without the fix
fails with 96% probability, and one green run is not proof that the fix is there: a run of the
check on a build without the fix, failing, is.

UNJUDGED, not PASS, when the machine has no font for Hebrew or for Arabic (fc-list): then there is
no fallback to load, and the boxes are the settled picture.
Linux, in the headless session (tests/lib/session.sh).
  python3 fallback_fonts.py"""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN  # noqa: E402
from frames import Window, watch  # noqa: E402
from behaviour import check, failures  # noqa: E402

STARTS = int(os.environ.get("KIT_FALLBACK_STARTS", "30"))
CORES = "0-1"


def has_font(lang):
    out = subprocess.run(["fc-list", f":lang={lang}", "family"], capture_output=True, text=True, timeout=30).stdout
    return bool(out.strip())


def hold(a):
    """Every thread of the app's process and of its children on CORES."""
    pids, i = [a.p.pid], 0
    while i < len(pids):
        pids += [int(p) for p in subprocess.run(["pgrep", "-P", str(pids[i])], capture_output=True, text=True).stdout.split()]
        i += 1
    for pid in pids:
        subprocess.run(["taskset", "-a", "-p", "-c", CORES, str(pid)], capture_output=True)


def one(i):
    a = App(bundle=os.path.join(HERE, "app", "dist", "fallbackFonts.mjs"), size="520x320", n=40)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        hold(a)
        time.sleep(0.3)
        win = Window(a.inspect.path, os.path.join(RUN, "fallback-fonts", f"{i:02}"))
        bad = {}
        for script in ("hebrew", "arabic"):
            r = watch(win, lambda: a.action(f"ff-{script}"), f"{script}")
            if not r["ok"]:
                bad[script] = r.get("bad")
        return bad
    finally:
        a.stop()


def main():
    missing = [lang for lang in ("he", "ar") if not has_font(lang)]
    if missing:
        print(f"UNJUDGED fallback-fonts.first-frame: no font for {', '.join(missing)} on this machine (fc-list)", flush=True)
        sys.exit(0)
    busy = [subprocess.Popen(["taskset", "-c", str(c), "sh", "-c", "while :; do :; done"]) for c in CORES.split("-")]
    try:
        bad, errors = {}, []
        for i in range(STARTS):
            try:
                b = one(i)
            except Exception as x:  # noqa: BLE001
                errors.append(f"start {i}: {x}")
                continue
            if b:
                bad[i] = b
    finally:
        for p in busy:
            p.kill()
    check("fallback-fonts.first-frame", not bad and not errors,
          {"starts": STARTS, "starts_with_a_frame_between": len(bad), "bad": bad, "errors": errors[:3]})
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
