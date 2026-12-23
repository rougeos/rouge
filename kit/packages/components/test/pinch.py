#!/usr/bin/env python3
"""Two fingers that spread or close on the touchpad zoom an app (T1025).

Our compositor sends the input library's pinch of two fingers to the surface under the pointer, as
the pointer-gestures protocol's; the renderer's Wayland seat gives it to the element under the
pointer, and the app gets it as `onZoom`, as it does on macOS: a begin, a change for each step whose
`scale` multiplies the zoom so far, and an end.

Under our compositor, headless with its test input, once with each of its renderers
(`pinch.pixman.…`, `pinch.gles.…`), on the two pads of test/app/pinch.tsx, with the control socket's
`test_pinch`:

- `spread`, `close`: the pad under the pointer gets a begin, the changes, whose scales multiply to
  the pinch's, and one end, at the pointer's place in the pad's own points, none from a wheel; the
  other pad gets nothing;
- `after-hold`: the same when the fingers rested first, as the input library reports it;
- `leaves`: the pointer leaves the window in mid-pinch: one end then, and nothing after it, also
  once the pointer is back;
- `three`: three fingers give the app nothing.

sway's headless backend has no way to make a pinch, so this runs under our compositor only: its
binary as for the painter's check (painter.py); without one an UNJUDGED line, except on arm64 in the
workflow, where a missing one is a FAIL. The exit status is the number of failures.

    python3 packages/components/test/pinch.py              # after building test/app/pinch.tsx"""
import json, math, os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402
import flick  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "pinch.mjs")
# How long the app is watched for an event that must not come.
STAYS_S = 0.4


def zooms(a):
    """The zoom events the app wrote, in order."""
    lines = open(a.err_path, errors="replace").read().split("\n")[:-1]
    return [json.loads(l) for l in lines if l.startswith('{"event":"zoom"')]


def judge(renderer, work):
    name = f"pinch-{renderer}"
    comp, log, log_path, rt, ctl = flick.start(work, name, renderer)
    a = None
    try:
        a = App(bundle=BUNDLE, size="600x400", n=0, painter="cpu", env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name}, cwd=KIT)
        a.wait_first_frame(30)
        a.wait_sockets()
        w = wait_for(lambda: flick.the_window(ctl), 10)
        pad = find(a.tree(), "left")
        if not w or not pad:
            check(f"pinch.{renderer}.ready", False, {"window": w, "pad": bool(pad)})
            return
        x, y, _, _ = pad["bounds"]
        place = (40, 60)  # in the pad's own points

        def point(dx=0, dy=0):
            ask(ctl, {"cmd": "test_motion", "x": w["x"] + x + place[0] + dx, "y": w["y"] + y + place[1] + dy})

        def send(cmd, phase, **h):
            r = ask(ctl, dict({"cmd": cmd, "phase": phase, "time_us": int(time.monotonic() * 1e6)}, **h))
            if not r.get("ok"):
                raise RuntimeError(f"{cmd}: {r}")

        def pinch(scales, fingers=2, end=True):
            send("test_pinch", "begin", fingers=fingers)
            for s in scales:
                time.sleep(0.016)
                send("test_pinch", "change", scale=s)
            if end:
                time.sleep(0.016)
                send("test_pinch", "end")

        def heard(n, ends):
            """The events after the first `n`, once `ends` of them are ends and nothing more comes."""
            wait_for(lambda: sum(e["phase"] == "end" for e in zooms(a)[n:]) >= ends, 5)
            time.sleep(STAYS_S)
            return zooms(a)[n:]

        def whole(case, got, scale):
            phases = [e["phase"] for e in got]
            product = math.prod(e["scale"] for e in got)
            there = all(e["pad"] == "left" and not e["wheel"] and abs(e["x"] - place[0]) < 1 and abs(e["y"] - place[1]) < 1 for e in got)
            check(f"pinch.{renderer}.{case}",
                  phases[:1] == ["begin"] and phases[-1:] == ["end"] and len(phases) > 2 and set(phases[1:-1]) == {"change"}
                  and abs(product - scale) < 0.01 and there, {"phases": phases, "scales multiply to": round(product, 3), "want": scale, "events": got[:3]})

        point(dy=1)
        point()
        time.sleep(0.2)
        for case, scales in (("spread", (1.1, 1.25, 1.5, 1.8, 2.0)), ("close", (0.9, 0.7, 0.5))):
            n = len(zooms(a))
            pinch(scales)
            whole(case, heard(n, 1), scales[-1])

        n = len(zooms(a))
        send("test_hold", "begin", fingers=2)
        time.sleep(0.1)
        send("test_hold", "end", cancelled=True)
        pinch((1.2, 1.5))
        whole("after-hold", heard(n, 1), 1.5)

        n = len(zooms(a))
        pinch((1.2,), end=False)
        wait_for(lambda: len(zooms(a)) >= n + 2, 5)
        ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
        left = heard(n, 1)
        point()
        send("test_pinch", "change", scale=2.0)
        send("test_pinch", "end")
        time.sleep(STAYS_S)
        after = zooms(a)[n:]
        check(f"pinch.{renderer}.leaves", w["x"] > 1 and [e["phase"] for e in left] == ["begin", "change", "end"] and after == left,
              {"as it left": [e["phase"] for e in left], "with it back": [e["phase"] for e in after], "window": (w["x"], w["y"])})

        n = len(zooms(a))
        pinch((1.2, 1.5), fingers=3)
        got = heard(n, 0)
        check(f"pinch.{renderer}.three", got == [], got)
    finally:
        if a:
            a.stop()
        comp.send_signal(15)
        try:
            comp.wait(10)
        except Exception:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "pinch")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, f"compositor-{renderer}.log"))


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("pinch.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED pinch: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    if not os.path.exists(BUNDLE):
        check("pinch.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-pinch-", dir="/tmp")
    try:
        for renderer in ("pixman", "gles"):
            judge(renderer, work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
