#!/usr/bin/env python3
"""Fallback fonts are loaded before the frame that needs them is drawn (`fallback-fonts`; D70, the
first frame is the settled one; T356). Text in a script none of the window's loaded fonts covers
must draw in its fallback font from its first frame: never a frame of missing-glyph boxes that a
later frame corrects. Our backend asks the renderer for this (`fallback_fonts_before_drawing`);
without it, a live window draws such text at once with the fonts it has and loads the fallback
on a background thread, and the box shows the boxes until it arrives.

- `fallback-fonts.first-frame`: in each of STARTS (12) fresh starts of test/app/fallbackFonts.tsx, held
  to two cores with a busy loop on each (a loaded runner, where the background load is late),
  Hebrew lines are shown, then Arabic lines, then Korean and Thai ones (each drawn in our own file
  for its script, opened then: KIT_FONT_SCRIPTS, D232), each the first text of its script in the process;
  every sampled picture of each change is the one before it or the settled one
  (tests/lib/frames.py, `watch`).
- `fallback-fonts.own-file.korean`, `.thai`: in the same starts, the lines open our own file and none
  of the system's (T857). Without `script_fonts.rs`'s question to the text system, the first Korean line
  opened the system's fonts of Han characters too, 38.6 MB, and drew nothing with them. The files are
  the ones the app holds mapped (/proc/<pid>/maps) before the lines and after.

How strong a pass is. This catches a race, so it could pass without the fix by chance. Measured
on the remote build machine (T356, 2026-12-21), 60 starts each: without the renderer's option,
51 starts of 60 showed the boxes (85%); with it, none. So all STARTS starts pass without the fix
with probability about 0.15 ** STARTS there (below one in a billion for 12); a runner's rate may
differ. A green run with the fix is not proof that the fix is there; a run of the check on a
build without it, failing, is (its task's log).

UNJUDGED, not PASS, when the machine has no font for Hebrew or for Arabic (fc-list): then there is
no fallback to load, and the boxes are the settled picture. `own-file` is UNJUDGED for a script it has none
for: then there is nothing of the system's to open.
Linux, in the headless session (tests/lib/session.sh).
  python3 fallback_fonts.py"""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN  # noqa: E402
from frames import Window, watch  # noqa: E402
from checks import check, failures  # noqa: E402

STARTS = 12
CORES = "0-1"
# Our own files (packages/cli/node/fonts.mjs), each with its script's language.
OWN = {"korean": ("ko", "RougeSystemKorean.ttf"), "thai": ("th", "RougeSystemThai.ttf")}


def has_font(lang):
    out = subprocess.run(["fc-list", f":lang={lang}", "family"], capture_output=True, text=True, timeout=30).stdout
    return bool(out.strip())


def pids_of(a):
    """The app's process and its children."""
    pids, i = [a.p.pid], 0
    while i < len(pids):
        pids += [int(p) for p in subprocess.run(["pgrep", "-P", str(pids[i])], capture_output=True, text=True).stdout.split()]
        i += 1
    return pids


def hold(a):
    """Every thread of the app's process and of its children on CORES."""
    for pid in pids_of(a):
        subprocess.run(["taskset", "-a", "-p", "-c", CORES, str(pid)], capture_output=True)


def fonts_open(a):
    """The font files the app's process, or a child of its, holds mapped."""
    out = set()
    for pid in pids_of(a):
        with open(f"/proc/{pid}/maps") as f:
            out |= {line.split(None, 5)[5].strip() for line in f if line.rstrip().endswith((".ttf", ".ttc", ".otf"))}
    return out


def one(i):
    a = App(bundle=os.path.join(HERE, "app", "dist", "fallbackFonts.mjs"), size="520x320", n=40)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        hold(a)
        time.sleep(0.3)
        win = Window(a.inspect.path, os.path.join(RUN, "fallback-fonts", f"{i:02}"))
        bad, opened = {}, {}
        for script in ("hebrew", "arabic", *OWN):
            before = fonts_open(a)
            r = watch(win, lambda: a.action(f"ff-{script}"), f"{script}")
            if not r["ok"]:
                bad[script] = r.get("bad")
            opened[script] = sorted(fonts_open(a) - before)
        return bad, opened
    finally:
        a.stop()


def main():
    missing = [lang for lang in ("he", "ar") if not has_font(lang)]
    if missing:
        print(f"UNJUDGED fallback-fonts.first-frame: no font for {', '.join(missing)} on this machine (fc-list)", flush=True)
        sys.exit(0)
    busy = [subprocess.Popen(["taskset", "-c", str(c), "sh", "-c", "while :; do :; done"]) for c in CORES.split("-")]
    try:
        bad, errors, opened = {}, [], []
        for i in range(STARTS):
            try:
                b, files = one(i)
            except Exception as x:  # noqa: BLE001
                errors.append(f"start {i}: {x}")
                continue
            opened.append(files)
            if b:
                bad[i] = b
    finally:
        for p in busy:
            p.kill()
    check("fallback-fonts.first-frame", not bad and not errors,
          {"starts": STARTS, "starts_with_a_frame_between": len(bad), "bad": bad, "errors": errors[:3]})
    for script, (lang, name) in OWN.items():
        if not has_font(lang):
            print(f"UNJUDGED fallback-fonts.own-file.{script}: no font for {lang} on this machine (fc-list)", flush=True)
            continue
        files = [f[script] for f in opened]
        own = [[os.path.basename(x) for x in f] == [name] for f in files]
        check(f"fallback-fonts.own-file.{script}", len(own) == STARTS and all(own),
              {"starts": STARTS, "our_file_alone": sum(own), "opened": sorted({x for f in files for x in f})})
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
