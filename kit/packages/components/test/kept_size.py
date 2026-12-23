#!/usr/bin/env python3
"""A window opens at the size the person left it (`<Window initialSize onResizeEnd>`, T565), on Linux
in the session's compositor and on macOS. The app (app/keptSize.tsx) declares a first size of 720 by
560 and a minimum of 400 by 300, keeps every size it is told, and gives the last to its next window.
Sizes are the window's own, in points.

- `kept-size.told`: a person's drag of the window's corner is told once, with the size it ends at.
- `.not-told`: nothing is told of the window's first size, of a size asked, or of the one it grew to
  when its minimum did.
- `.again` (Linux): closed and rendered again in the same process, it opens at the size kept, from
  its first frame.
- `.next-start`: so does the first window of the app's next start.
- `.not-kept` (Linux): a window the person has resized, in an app that gives nothing back, opens the
  next time at the app's first size.
- `.over-content`: the size kept goes over the one of the window's content.
- `.minimum`: one under the window's smallest size opens at that.
- `.screen`: one larger than the screen is cut to it, from the first frame, and the app is not told.
  On Linux in our compositor, which tells a window the room it has; sway does not.
- `.flag`: `--size` wins.
- `.full-screen` (Linux): a window made full screen and back is not told.

The drag is real input, as in window_min_prop.py; where the session takes none, on macOS, what needs it
is UNJUDGED. Linux, in the headless session, or macOS with KIT_ADDON:

    python3 packages/components/test/kept_size.py   # after building test/app/keptSize.tsx

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from window_min_prop import IS_MAC, KIT, Window, build_pointer, check, failures, not_judged, unjudged  # noqa: E402
if not IS_MAC:  # content_size.py is of the Linux checks alone: the macOS machine lacks what it needs (PIL)
    from content_size import COMPOSITOR, Session, windows  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "keptSize.mjs")
FIRST, MIN, LARGER, KEPT = (720, 560), (400, 300), (700, 500), (740, 520)
KIT_SECTION = {"id": "com.rougeos.test.KeptSize", "runsWithoutWindow": True, "size": list(FIRST), "minSize": list(MIN)}
# What our compositor gives a window of its screen (content_size.py), under the bar it draws over this
# one (28, desktop/compositor/src/decorations.rs).
ROOM = (1440, 820 - 28)
# How long a size too many is waited for: one that does not come cannot be waited for.
QUIET_S = 0.5


class Kept(Window):
    def __init__(self, folder, pointer, name, env=None, size=None):
        self.out = os.path.join(folder, name + ".jsonl")
        super().__init__(folder, pointer, {"KEPT_OUT": self.out, **({} if IS_MAC else {"WAYLAND_DEBUG": "client"}), **(env or {})}, BUNDLE, size)

    def told(self):
        try:
            return [tuple(round(x) for x in json.loads(l)) for l in open(self.out).read().splitlines()]
        except (OSError, ValueError):  # nothing yet, or half a line
            return []

    def settled(self):
        """The window's size once it has held for a moment."""
        last, since = self.size(), time.time()
        while time.time() - since < QUIET_S:
            time.sleep(0.02)
            now = self.size()
            if now != last:
                last, since = now, time.time()
        return last


    def next_window(self):
        """Closed and rendered again (Linux): returns once the second window is drawn."""
        self.a.action("ks-again")
        end = time.time() + 5
        while time.time() < end and len([f for f in windows(self.a.err_path) if f]) < 2:
            time.sleep(0.02)


def judge_drag(folder, pointer):
    w = Kept(folder, pointer, "drag")
    try:
        opened = w.reaches(FIRST)
        w.a.inspect.call("resize", width=690, height=480)
        asked = w.reaches((690, 480))
        w.a.action("ks-larger")
        grown = w.reaches((700, 500))
        w.a.action("ks-less")
        time.sleep(QUIET_S)
        check("kept-size.not-told", (opened, asked, grown) == (FIRST, (690, 480), LARGER) and w.told() == [],
              {"opened": opened, "asked": asked, "grown": grown, "told": w.told()})

        w.drag()
        left = w.settled()
        if IS_MAC and left == grown:
            not_judged("kept-size.told", "the drag did not move the window", {"window": left})
            return
        check("kept-size.told", left != grown and w.told() == [left], {"before": grown, "after": left, "told": w.told()})
        if IS_MAC:
            return

        w.next_window()
        got = w.settled()
        frames = [sorted(set(f), key=f.index) for f in windows(w.a.err_path)]
        check("kept-size.again", got == left and len(frames) == 2 and frames[-1] == [left] and w.told() == [left],
              {"kept": left, "window": got, "frames": frames[-1:], "windows": len(frames), "told": w.told()})
    finally:
        w.stop()


def opens(name, folder, pointer, want, env, size=None):
    w = Kept(folder, pointer, name, env, size)
    try:
        got = w.reaches(want) if want else w.settled()
        time.sleep(QUIET_S)
        frames = [] if IS_MAC else [sorted(set(f), key=f.index) for f in windows(w.a.err_path)]
        # On any screen the checks run on, the room is more than the first size and far less than asked.
        ok = got == want if want else all(f < g < 5000 for f, g in zip(FIRST, got))
        check(f"kept-size.{name}", ok and (IS_MAC or frames == [[got]]) and w.told() == [],
              {"window": got, "wanted": want or "within the screen", "frames": frames, "told": w.told()})
    finally:
        w.stop()


def not_kept(folder):
    w = Kept(folder, None, "forgets", {"KEPT_FORGETS": "1"})
    try:
        w.reaches(FIRST)
        w.drag()
        left = w.settled()
        told = w.told()
        w.next_window()
        got = w.reaches(FIRST)
        check("kept-size.not-kept", left != FIRST and told == [left] and got == FIRST,
              {"left_at": left, "told": told, "next": got, "wanted": FIRST})
    finally:
        w.stop()


def full_screen(folder):
    w = Kept(folder, None, "full")
    try:
        w.reaches(FIRST)
        sway = lambda *a: subprocess.run(["swaymsg", f"[pid={w.a.p.pid}]", *a], capture_output=True, text=True, timeout=5).stdout
        sway("fullscreen", "enable")
        full = w.settled()
        sway("fullscreen", "disable")
        back = w.reaches(FIRST)
        time.sleep(QUIET_S)
        check("kept-size.full-screen", full != FIRST and back == FIRST and w.told() == [], {"full": full, "back": back, "told": w.told()})
    finally:
        w.stop()


def in_our_compositor(folder):
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("kept-size.screen", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED kept-size.screen: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return
    session = Session(folder, 1)
    try:
        if session.started():
            opens("screen", folder, None, ROOM, {**session.env, "KEPT_SIZE": "9000x9000"})
        else:
            check("kept-size.screen", False, {"compositor": open(session.log_path, errors="replace").read()[-1500:]})
    finally:
        session.stop()


def main():
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="ks-", dir=os.path.join(KIT, "build")) as work:
        with open(os.path.join(work, "package.json"), "w") as f:
            json.dump({"name": "kept-size", "private": True, "kit": KIT_SECTION}, f)
        pointer = build_pointer(work) if IS_MAC else None
        if IS_MAC and not pointer:
            return 1
        try:
            judge_drag(work, pointer)
            if not IS_MAC:
                not_kept(work)
                full_screen(work)
        finally:
            if not IS_MAC:
                subprocess.run(["swaymsg", "floating_modifier none"], capture_output=True, timeout=5)
        kept = "%dx%d" % KEPT
        opens("next-start", work, pointer, KEPT, {"KEPT_SIZE": kept})
        opens("over-content", work, pointer, KEPT, {"KEPT_SIZE": kept, "KEPT_CONTENT": "300x200"})
        opens("minimum", work, pointer, MIN, {"KEPT_SIZE": "200x150"})
        if IS_MAC:
            opens("screen", work, pointer, None, {"KEPT_SIZE": "9000x9000"})
        else:
            in_our_compositor(work)
        opens("flag", work, pointer, (640, 480), {"KEPT_SIZE": kept}, "640x480")
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
