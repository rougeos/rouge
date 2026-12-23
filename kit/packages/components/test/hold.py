#!/usr/bin/env python3
"""Two fingers resting on the touchpad stop a glide at once (T449).

On a touchpad, a person stops a list that glides after a flick by putting two fingers down on
the pad without moving them. Our compositor forwards the input library's hold gesture (fingers
down and still) to the surface under the pointer as the pointer-gestures protocol's hold, with
its finger count; the renderer's Wayland seat takes a two-finger hold as the start of a touchpad
scroll that has not moved yet (what macOS's may-begin phase is to our scrolling), so it catches
the glide where it is, and the hold's end lets go (kit/docs/scrolling.md, "Fingers that rest").

Under our compositor, headless with its test input, at scale 2, on the flick check's long list
(test/app/flick.tsx), with the control socket's `test_scroll` and `test_hold`:

- `hold.edge.*`: the list pulled past its top by a finger stroke, then two fingers put down while
  it springs back: the stretch is held while they rest, and the list goes home after they lift;
- `hold.two.*`: a flick, then two fingers down while it glides: the list stops, its travel after
  the hold is sent at most what the glide went in FRAMES frames at the speed it had just before,
  and it stays still while the fingers rest and after they lift;
- `hold.one.*`: the same flick, then one finger down: the glide goes on as far as without one.

sway's headless backend has no input device and no way to make a hold, so this runs under our
compositor only. The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR,
or target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the
workflow, where a missing one is a FAIL. Each check prints PASS or FAIL with what it saw; the
exit status is the number of failures.

    python3 packages/components/test/hold.py              # after building test/app/flick.tsx"""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402
import flick  # noqa: E402

FLICK = dict((n, (m, lift)) for n, m, lift in flick.STROKES)["flick"]
# A pull past the top: the fingers move the content down (negative amounts) from the list's top.
PULL = ([(8 * i, -12) for i in range(10)], 80)
FRAME_S = 1 / 60
FRAMES = 2  # the hold reaches the app, then the frame that stops the list
STILL = 0.5  # points: a list that moved less is still


def now_us():
    return int(time.monotonic() * 1e6)


def hold(ctl, **h):
    r = ask(ctl, dict({"cmd": "test_hold", "time_us": now_us()}, **h))
    if not r.get("ok"):
        raise RuntimeError(f"test_hold: {r}")


def read(a):
    """The content's top now, glide or not, with the moments the read was asked and answered."""
    t0 = time.monotonic()
    n = find(a.tree(), flick.CONTENT)
    t1 = time.monotonic()
    return (n["bounds"][1] if n and n.get("bounds") else None), t0, t1


def home_again(a, home):
    """The content's top once the list is back at `home` and the app is idle; where it rests if it
    never gets there. The wait is for the list's arrival: right after the lift is sent the app may
    not have taken it in yet, and a stretch that fingers hold is still, so the app says idle
    (T649: the list was read 1.1 points into its way home)."""
    def there():
        y, _, _ = read(a)
        return y is not None and abs(y - home) < STILL

    wait_for(there, timeout=8, step=0.01)
    return flick.top(a)


def stop(comp, log, log_path):
    comp.send_signal(15)
    try:
        comp.wait(10)
    except Exception:
        comp.kill()
    log.close()
    saved = os.path.join(KIT, "tests", "results", "hold")
    os.makedirs(saved, exist_ok=True)
    shutil.copy(log_path, os.path.join(saved, "compositor.log"))


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("hold.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED hold: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    if not os.path.exists(flick.BUNDLE):
        check("hold.app", False, f"no bundle at {os.path.relpath(flick.BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-hold-", dir="/tmp")
    comp, log, log_path, rt, ctl = flick.start(work, "hold")
    a = None
    try:
        a = App(bundle=flick.BUNDLE, size=flick.APP_SIZE, n=0, painter="cpu", env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "hold"}, cwd=KIT)
        a.wait_first_frame(30)
        a.wait_sockets()
        w = flick.wait_for(lambda: flick.the_window(ctl), 10)
        lst = find(a.tree(), flick.LIST)
        if not w or not lst:
            check("hold.ready", False, {"window": w, "list": bool(lst)})
            return len(failures)
        ask(ctl, {"cmd": "set_scrolling", "gain": "default"})
        x, y, lw, lh = lst["bounds"]
        cx, cy = w["x"] + x + lw / 2, w["y"] + y + lh / 2

        def hover():
            ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy + 1})
            ask(ctl, {"cmd": "test_motion", "x": cx, "y": cy})
            time.sleep(0.2)

        hover()
        home = flick.top(a)

        # A pull past the top, then two fingers down while it springs back.
        flick.replay(ctl, *PULL, "paced")
        time.sleep(0.03)
        hold(ctl, phase="begin", fingers=2)
        time.sleep(0.1)
        held, _, _ = read(a)
        time.sleep(0.4)
        later, _, _ = read(a)
        check("hold.edge.held", held is not None and later is not None and held - home > 2 and abs(later - held) < STILL,
              {"home": home, "after the hold": held, "0.4 s later": later})
        hold(ctl, phase="end", cancelled=False)
        back = home_again(a, home)
        check("hold.edge.home", back is not None and abs(back - home) < STILL, {"home": home, "after the lift": back})

        # A flick, then two fingers down while it glides.
        hover()
        before = flick.top(a)
        flick.replay(ctl, *FLICK, "paced")
        time.sleep(0.08)
        p0, _, p0_end = read(a)
        time.sleep(0.05)  # a few frames: the tree changes once a frame
        p1, p1_start, _ = read(a)
        sent = time.monotonic()
        hold(ctl, phase="begin", fingers=2)
        time.sleep(0.1)
        stopped, _, _ = read(a)
        time.sleep(0.4)
        resting, _, _ = read(a)
        hold(ctl, phase="end", cancelled=False)
        time.sleep(0.3)
        lifted = flick.top(a)
        ok = None not in (p0, p1, stopped, resting, lifted)
        speed = ok and (p0 - p1) / max(p1_start - p0_end, 1e-3)  # points a second, an upper bound
        after = ok and p1 - stopped
        bound = ok and speed * (sent - p1_start + FRAMES * FRAME_S) + STILL
        check("hold.two.was-gliding", ok and speed > 200, {"speed": ok and round(speed), "travel so far": ok and round(before - p1, 1)})
        check("hold.two.stops-at-once", ok and after <= bound,
              {"travel after the hold was sent": ok and round(after, 1), "at most": ok and round(bound, 1), "frames": FRAMES})
        check("hold.two.stays", ok and abs(resting - stopped) < STILL and abs(lifted - stopped) < STILL,
              {"stopped": stopped, "resting": resting, "after the lift": lifted,
               "travel": ok and round(before - lifted, 1), "without a hold": flick.EXPECTED["flick"]})

        # The same flick, then one finger down: the glide goes on.
        hover()
        before = flick.top(a)
        flick.replay(ctl, *FLICK, "paced")
        time.sleep(0.08)
        hold(ctl, phase="begin", fingers=1)
        time.sleep(0.4)
        hold(ctl, phase="end", cancelled=False)
        after = flick.top(a)
        travel = None if before is None or after is None else before - after
        check("hold.one.glides-on", travel is not None and abs(travel / flick.EXPECTED["flick"] - 1) <= flick.EXPECTED_WITHIN,
              {"travel": travel and round(travel, 1), "without a hold": flick.EXPECTED["flick"], "within": flick.EXPECTED_WITHIN})
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path)
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
