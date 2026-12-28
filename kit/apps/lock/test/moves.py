#!/usr/bin/env python3
"""How the program that draws the locked screen comes and goes with it, as it ships, under our compositor (T2220;
apps/lock/src/useLockMove.ts). The compositor's own check (desktop/compositor/test/steps/lock_moves.py) holds how
much of the desktop is seen; this one holds the program, by where the password field's left end is:

- as the screen opens the program's picture grows and blurs, and as it locks it comes back to its place, from the
  first picture on, which it had ready; and in the end it is the locked screen to the pixel;
- locked again while it opens, it goes back from where it is;
- where the screen locks with no move, by a sleep or another session in front, no picture of a move is seen: the
  cover is, and then the program's in its place;
- with no graphics card (our compositor's software renderer) it stays in its place.

The compositor's part of the move is held at its end, where the program's picture alone is seen. It is on battery,
so its background stands still but for the moves. Our compositor's binary as for the locked screen's check (lock.py).
Linux:

    python3 apps/lock/test/moves.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
APP = os.path.join(KIT, "apps", "lock")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, start, stop, wait_for  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from upower import FAKE_POWER, UPower  # noqa: E402

BUILT = os.path.join(APP, "dist", "app.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 1200, 800
COVER = (15, 15, 18)  # desktop/compositor/src/lock.rs, COLOR
# The field's middle, and its left end in its place and grown (packages/lock-look: places.ts, SIGN_IN's `zoom`). Where
# its light is half there is up to 2 points inside, and 5 where it is blurred, as the end is round.
FIELD_Y = H - round(H * 0.1) - 212 + 156 + 14
PLACE = W / 2 - 124
GROWN = W / 2 - 124 * 1.1
# A shared runner is slow: how long something may take that is not timed here.
SOON = 20


def main():
    if FAKE_POWER is None:
        check("lock-moves.power", False, "no stand-in power service: kit/system's release build has it")
        return
    if not os.path.exists(BUILT):
        check("lock-moves.app", False, f"no bundle at {os.path.relpath(BUILT, KIT)} (behaviour.sh builds it)")
        return
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("lock-moves.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED lock-moves: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-lock-moves-", dir="/tmp")
    try:
        for renderer in ("gles", "pixman"):
            run(work, renderer)
    finally:
        saved = os.path.join(KIT, "tests", "results", "lock-moves")
        os.makedirs(saved, exist_ok=True)
        for folder, _, names in os.walk(work):
            for name in names:
                if name.endswith((".log", ".png")):
                    shutil.copy(os.path.join(folder, name), os.path.join(saved, f"{os.path.basename(folder)}-{name}"))
        shutil.rmtree(work, ignore_errors=True)


def run(work, renderer):
    has_moves = renderer == "gles"
    folder = os.path.join(work, f"{renderer}.d")
    os.mkdir(folder, 0o700)
    upower = UPower()
    upower.start()
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /usr/bin/env DBUS_SYSTEM_BUS_ADDRESS={upower.address} {shutil.which('node')} {CLI} start --app {APP} --bundle {BUILT}\nlock = yes\n")
    comp, log, log_path, ctl = start(1, work, renderer, "/bin/true", {"KIT_LANG": "en"}, (W, H), renderer, ("--shell-folders", folder, "--start", "locked"))

    def told(**order):
        answer = ask(ctl, order, 30)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    stage = lambda: told(cmd="lock_state")["lock"]["stage"]

    def is_composed():
        """What was ordered or drawn until now is in the frame that a picture is taken of."""
        return not told(cmd="frames")["due"]

    def answered():
        """It has drawn all that it was told, and that can be seen."""
        p = told(cmd="lock_state")["program"]
        return p["runs"] and p["told"] and p["drawn"] == p["told"] and is_composed()

    def field():
        """Where the field's left end is, and over how many points it goes from dark to light. None: the cover is seen."""
        row = png_rows(told(cmd="picture", rect=[0, FIELD_Y, W, 1])["png"])
        if near(pixel(row, 420, 0), COVER) and near(pixel(row, 486, 0), COVER):
            return None
        light = [sum(pixel(row, x, 0)) for x in range(420, 490)]
        low, high = light[0], light[-1]
        if high - low < 60:
            return (0.0, 0.0)  # no field there

        def where(share):
            want = low + (high - low) * share
            i = next(i for i in range(1, len(light)) if light[i] >= want)
            return 420.5 + i - (light[i] - want) / max(light[i] - light[i - 1], 1)
        return (round(where(0.5), 1), round(where(0.8) - where(0.2), 1))

    def follows(name, seconds=1.5):
        """What is seen of the field from here on, each once, with when in seconds, until it stays for so long."""
        wait_for(is_composed, 5, 0)
        began = time.monotonic()
        seen, last = [], began
        while time.monotonic() - last < seconds and time.monotonic() - began < SOON:
            at = field()
            if not seen or at != seen[-1][0]:
                if len(seen) < 2:
                    keep(f"{name}-{len(seen)}")
                last = time.monotonic()
                seen.append((at, round(last - began, 2)))
        keep(f"{name}-end")
        return seen

    def keep(name):
        with open(os.path.join(work, renderer, f"{name}.png"), "wb") as f:
            f.write(told(cmd="picture")["png"])

    # What is under the time, which another minute changes.
    below = lambda: told(cmd="picture", rect=[0, H // 2, W, H // 2])["png"]
    hold = lambda at: told(cmd="test_lock_move", at=at)
    in_place = lambda s: s[0] is not None and abs(s[0][0] - PLACE) <= 2 and s[0][1] < 4
    is_grown = lambda s: s[0] is not None and -1 <= s[0][0] - GROWN <= 5 and s[0][1] > 8
    is_gone = is_grown if has_moves else in_place
    goes_on = lambda seen, way: all(a and b and (b[0] - a[0]) * way >= -1 for (a, _), (b, _) in zip(seen, seen[1:]))

    def opens():
        hold(None)
        if stage() != "open":
            told(cmd="unlock")
        assert wait_for(lambda: stage() == "open" and answered(), SOON), told(cmd="lock_state")

    try:
        assert wait_for(lambda: os.path.exists(ctl), 15) and wait_for(answered, SOON), open(log_path, errors="replace").read()[-1500:]
        # There and back once: what a move is drawn with is made by the first one, which takes a painter in software long.
        opens()
        hold(1.0)
        told(cmd="lock")
        first = follows("first")
        home = below()
        check(f"lock-moves.{renderer}.in-its-place", in_place(first[-1]), {"the field": first, "wanted at": PLACE})

        # With the desktop's part held at its end, all that is seen is the program's.
        told(cmd="unlock")
        out = follows("opens")
        check(f"lock-moves.{renderer}.grows-as-it-opens", stage() == "opening" and goes_on(out, -1) and is_gone(out[-1]), {"the field": out, "wanted at": GROWN if has_moves else PLACE})
        told(cmd="lock")
        back = follows("back")
        check(f"lock-moves.{renderer}.and-comes-back", stage() == "locking" and goes_on(back, 1) and in_place(back[-1]) and below() == home,
              {"the field": back, "the locked screen again": below() == home})

        # Its picture at rest, while the desktop is open, is the first of the way back.
        opens()
        hold(1.0)
        told(cmd="lock")
        back = follows("locks")
        check(f"lock-moves.{renderer}.the-first-picture-is-ready", is_gone(back[0]) and goes_on(back, 1) and in_place(back[-1]) and below() == home,
              {"the field": back, "the locked screen again": below() == home})

        # Turned round on its way. (A slow machine may be at the end of it already: then again.)
        if has_moves:
            for _ in range(5):
                told(cmd="unlock")
                wait_for(lambda: (at := field()) and at[0] < PLACE - 3, 5, 0)
                told(cmd="lock")
                turned = follows("turns")
                far = min(turned, key=lambda s: s[0] or (0, 0))
                if not is_grown(far):
                    break
            i = turned.index(far)
            check(f"lock-moves.{renderer}.turns-round-where-it-is", not is_grown(far) and goes_on(turned[:i + 1], -1) and goes_on(turned[i:], 1) and in_place(turned[-1]), {"the field": turned, "the farthest": far})

        # Locked with no move.
        for event in ("sleep", "away"):
            opens()
            told(cmd="test_lock", event=event)
            if event == "away":
                told(cmd="test_lock", event="front")
            seen = follows(event)
            check(f"lock-moves.{renderer}.no-picture-of-a-move-after-{event}", in_place(seen[-1]) and all(s[0] is None or in_place(s) for s in seen), {"the field": seen})
    finally:
        stop(comp, log, log_path, f"lock-moves-{renderer}.log")
        upower.close()


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
