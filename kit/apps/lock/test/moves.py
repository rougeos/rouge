#!/usr/bin/env python3
"""How the program that draws the locked screen comes and goes with it, as it ships, under our compositor (T2220;
apps/lock/src/useLockMove.ts). The compositor's own check (desktop/compositor/test/steps/lock_moves.py) holds how
much of the desktop is seen; this one holds the program, by where the password field's left end is:

- as the screen opens the program's picture grows, and as it locks it comes back to its place, from the first
  picture on, which it had ready; and in the end it is the locked screen to the pixel;
- locked again while it opens, it goes back from where it is;
- where the screen locks with no move, by a sleep or another session in front, no picture of a move is seen: the
  cover is, and then the program's in its place;
- with no graphics card (our compositor's software renderer) it stays in its place.

The compositor's part of the move is held at its end, where the program's picture alone is seen. Our compositor's
binary as for the locked screen's check (lock.py). Linux:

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

BUILT = os.path.join(APP, "dist", "app.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 1200, 800
COVER = (15, 15, 18)  # desktop/compositor/src/lock.rs, COLOR
# The field's middle, and its left end in its place and grown (packages/lock-look: places.ts, SIGN_IN's `zoom`).
FIELD_Y = H - round(H * 0.1) - 212 + 156 + 14
PLACE = W / 2 - 124
GROWN = W / 2 - 124 * 1.1
# A shared runner is slow: how long something may take that is not timed here.
SOON = 20


def main():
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
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        # No system bus, so no battery in the bar: nothing changes but by the lock.
        f.write(f"command = /usr/bin/env DBUS_SYSTEM_BUS_ADDRESS=unix:path={work}/no-bus {shutil.which('node')} {CLI} start --app {APP} --bundle {BUILT}\nlock = yes\n")
    comp, log, log_path, ctl = start(1, work, renderer, "/bin/true", {"KIT_LANG": "en"}, (W, H), renderer, ("--shell-folders", folder, "--start", "locked"))

    def told(**order):
        answer = ask(ctl, order, 30)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    stage = lambda: told(cmd="lock_state")["lock"]["stage"]

    def answered():
        """It has drawn all that it was told, and that is in the frame that a picture is taken of."""
        p = told(cmd="lock_state")["program"]
        return p["runs"] and p["told"] and p["drawn"] == p["told"] and not told(cmd="frames")["due"]

    def field():
        """Where the field's left end is; None: the cover is seen. (Half way up to the field's own color: blurred, its
        end is there too.)"""
        row = png_rows(told(cmd="picture", rect=[0, FIELD_Y, W, 1])["png"])
        if near(pixel(row, 420, 0), COVER) and near(pixel(row, 486, 0), COVER):
            return None
        light = [sum(pixel(row, x, 0)) for x in range(420, 488)]
        half = (light[0] + light[-1]) / 2
        i = next((i for i in range(1, len(light)) if light[i] >= half), None)
        return 0.0 if i is None or light[-1] - light[0] < 60 else round(420.5 + i - (light[i] - half) / max(light[i] - light[i - 1], 1), 1)

    def follows(seconds=0.7, most=SOON):
        """Where the field's end is from here on, each place once, until it stays for so long."""
        seen, since, end = [field()], time.monotonic(), time.monotonic() + most
        while time.monotonic() - since < seconds and time.monotonic() < end:
            if (at := field()) != seen[-1]:
                seen.append(at)
                since = time.monotonic()
        return seen

    # What is under the time, which another minute changes.
    below = lambda: told(cmd="picture", rect=[0, H // 2, W, H // 2])["png"]
    hold = lambda at: told(cmd="test_lock_move", at=at)
    is_at = lambda place, seen: place is not None and seen is not None and abs(place - seen) <= 1.2
    end = GROWN if has_moves else PLACE
    goes_on = lambda seen, way: None not in seen and all((b - a) * way >= -0.6 for a, b in zip(seen, seen[1:]))

    def opens():
        hold(None)
        if stage() != "open":
            told(cmd="unlock")
        assert wait_for(lambda: stage() == "open" and answered(), SOON), told(cmd="lock_state")

    try:
        assert wait_for(lambda: os.path.exists(ctl), 15) and wait_for(answered, SOON), open(log_path, errors="replace").read()[-1500:]
        at_home = wait_for(lambda: is_at(field(), PLACE), 5) and follows(1)
        home = below()
        check(f"lock-moves.{renderer}.in-its-place", bool(at_home) and is_at(at_home[-1], PLACE), {"the field's end": at_home, "wanted": PLACE})

        # With the desktop's part held at its end, all that is seen is the program's.
        hold(1.0)
        told(cmd="unlock")
        out = follows()
        check(f"lock-moves.{renderer}.grows-as-it-opens", stage() == "opening" and goes_on(out, -1) and is_at(out[-1], end), {"the field's end": out, "wanted": end})
        told(cmd="lock")
        back = follows()
        check(f"lock-moves.{renderer}.and-comes-back", stage() == "locking" and goes_on(back, 1) and is_at(back[-1], PLACE) and below() == home,
              {"the field's end": back, "wanted": PLACE, "the locked screen again": below() == home})

        # Its picture at rest, while the desktop is open, is the first of the way back.
        opens()
        hold(1.0)
        told(cmd="lock")
        back = follows()
        check(f"lock-moves.{renderer}.the-first-picture-is-ready", is_at(back[0], end) and goes_on(back, 1) and is_at(back[-1], PLACE) and below() == home,
              {"the field's end": back, "wanted": [end, PLACE], "the locked screen again": below() == home})

        # Turned round on its way. (A slow machine may be at the end of it already: then again.)
        if has_moves:
            for _ in range(5):
                told(cmd="unlock")
                wait_for(lambda: (at := field()) is not None and at < PLACE - 2, 5, 0)
                told(cmd="lock")
                turned = follows()
                if min(turned) > GROWN + 2:
                    break
            far = turned.index(min(turned))
            check(f"lock-moves.{renderer}.turns-round-where-it-is", min(turned) > GROWN + 2 and goes_on(turned[:far + 1], -1) and goes_on(turned[far:], 1) and is_at(turned[-1], PLACE),
                  {"the field's end": turned, "grown": GROWN})

        # Locked with no move.
        for event in ("sleep", "away"):
            opens()
            told(cmd="test_lock", event=event)
            if event == "away":
                told(cmd="test_lock", event="front")
            seen = follows(1)
            time_in = told(cmd="picture", rect=[W // 4, H // 10, W // 2, 116])["png"] if event == "sleep" else None
            white = sum(min(pixel(rows, x, y)) > 200 for rows in [png_rows(time_in)] for y in range(0, 116, 2) for x in range(0, W // 2, 2)) if time_in else 0
            check(f"lock-moves.{renderer}.no-picture-of-a-move-after-{event}", is_at(seen[-1], PLACE) and all(at is None or is_at(at, PLACE) for at in seen) and white == 0,
                  {"the field's end": seen, "wanted": PLACE, "white where the time is": white})
    finally:
        stop(comp, log, log_path, f"lock-moves-{renderer}.log")


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
