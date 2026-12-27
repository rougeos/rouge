#!/usr/bin/env python3
"""Reduce Motion (T1724; test/app/motionReduced.tsx; docs/motion.md, "Reduced motion and travel"),
under a stand-in for the desktop's Settings portal (tests/lib/fake_portal.py), so that the setting
is read, and switched while the app runs, as on a desktop. What is drawn is read from every frame
(the backend's frame recorder, KIT_WATCH_DRAWN). Run in the session of
packages/components/test/behaviour.sh, part `motion-reduced`.

- `motion-reduced.off.travels`: with the setting off, a bar that comes down is drawn on its way,
  whole. So the checks below can tell.
- `motion-reduced.told-on`, `.told-off`: the hook says what the setting is after each switch.
- `motion-reduced.on.at-its-place`: with it on, no frame draws the bar between its two places, and
  none draws it at the old one after the new.
- `motion-reduced.on.fades`: there its opacity rises from nothing to whole, over 180 ms.
- `motion-reduced.on.out`: going out of sight, it is gone from its place at once.
- `motion-reduced.on.own-opacity`: one with an opacity of 50% fades to that and no further.
- `motion-reduced.on.other-purposes`: an element on `motion-state` lands at once and stays whole.
- `motion-reduced.on.every-frame`: a place changed at every frame for half a second fades once:
  it is whole while the place goes on changing, and in the last frame.
- `motion-reduced.on.entering`: moved while it enters, it goes on entering: no second fade.
- `motion-reduced.on.drag`: what a pointer drags follows it, whole.
- `motion-reduced.lands-as-it-comes-on`: switched on while a movement is under way, the movement
  lands.
- `motion-reduced.at-start`: an app that starts with the setting on is told so.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, find, window_rect, send_input  # noqa: E402
from checks import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "motion_reduced.mjs")
PORTAL = os.path.join(KIT, "tests", "lib", "fake_portal.py")
STATE = os.path.join(RUN, "fake-portal-motion.json")
WATCHED = "bar,faded,still,far-bar,swept,late,drag"


def write_state(motion):
    tmp = STATE + ".tmp"
    with open(tmp, "w") as f:
        json.dump({"scheme": 2, "motion": motion}, f)
    os.replace(tmp, STATE)


def portal(motion):
    write_state(motion)
    p = subprocess.Popen([sys.executable, PORTAL, STATE], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    line = p.stdout.readline().strip()
    if line != "fake-portal: ready":
        p.kill()
        raise RuntimeError("fake portal did not start: %s %s" % (line, p.stdout.read()[-800:]))
    return p


def launch():
    a = App(bundle=BUNDLE, size="420x420", n=0, env={"KIT_WATCH_DRAWN": WATCHED, "KIT_APP_ID": "com.rougeos.MotionReducedTest"})
    a.wait_first_frame(60)
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def told(a):
    return (find(a.tree(), "told") or {}).get("label")


def says(a, want, timeout=3):
    end = time.time() + timeout
    while told(a) != want and time.time() < end:
        time.sleep(0.05)
    a.inspect.idle(5)
    return told(a)


def switch(a, motion):
    write_state(motion)
    want = "told: reduced" if motion else "told: full"
    seen = says(a, want)
    check("motion-reduced.told-" + ("on" if motion else "off"), seen == want, {"told": seen})


def record(a, act, span=0.8):
    """The frames drawn while `act` runs and `span` seconds more: (ms since the first, nodes)."""
    a.inspect.idle(5)
    time.sleep(0.3)
    a.inspect.call("lists", record=True)
    act()
    time.sleep(span)
    a.inspect.idle(5)
    a.inspect.present()
    frames = [(f["at"], f["nodes"]) for f in a.inspect.call("lists", record=False).get("drawn") or []]
    return [(round(t - frames[0][0], 1), n) for t, n in frames]


def of(frames, id):
    """(ms, x, y, opacity) of `id` in each frame that draws it."""
    return [(t, round(n[id]["rect"][0], 1), round(n[id]["rect"][1], 1), round(n[id]["opacity"], 3)) for t, n in frames if id in n]


def place(a, id):
    n = a.inspect.call("drawn", ids=[id])[id]
    return round(n["bounds"][0], 1), round(n["bounds"][1], 1)


def arrival(seen, old, new):
    """What the frames show of an element that was at `old` and is at `new`: the places between,
    and the opacity from the first frame at the new place."""
    between = [f for f in seen if f[1:3] not in (old, new)]
    first = next((i for i, f in enumerate(seen) if f[1:3] == new), None)
    after = seen[first:] if first is not None else []
    back = [f for f in after if f[1:3] == old]
    return between, back, [(t, o) for t, _, _, o in after]


def travel_checks(a):
    old = place(a, "bar")
    frames = record(a, lambda: a.action("move"))
    new = place(a, "bar")
    between, _, after = arrival(of(frames, "bar"), old, new)
    check("motion-reduced.off.travels", len(between) >= 3 and all(f[3] == 1 for f in of(frames, "bar")),
          {"old": old, "new": new, "between": between[:6]})
    a.action("move")
    time.sleep(1)


def reduced_checks(a):
    up = {id: place(a, id) for id in ("bar", "faded", "still")}
    frames = record(a, lambda: a.action("move"))
    down = {id: place(a, id) for id in up}
    between, back, fade = arrival(of(frames, "bar"), up["bar"], down["bar"])
    check("motion-reduced.on.at-its-place", up["bar"] != down["bar"] and not between and not back,
          {"old": up["bar"], "new": down["bar"], "between": between[:6], "back": back[:4]})
    whole = next((t for t, o in fade if o >= 0.999), None)
    part = [o for _, o in fade if 0.02 < o < 0.98]
    took = None if whole is None else round(whole - fade[0][0], 1)
    rising = all(b[1] >= a_[1] - 0.001 for a_, b in zip(fade, fade[1:]))
    check("motion-reduced.on.fades", bool(fade) and fade[0][1] <= 0.02 and rising and len(part) >= 3 and took is not None and 120 <= took <= 300 and fade[-1][1] == 1,
          {"ms_from_nothing_to_whole": took, "opacity": fade[:16]})

    opacities = [f[3] for f in of(frames, "faded")]
    check("motion-reduced.on.own-opacity", bool(opacities) and min(opacities) <= 0.02 and max(opacities) <= 0.501 and opacities[-1] == 0.5,
          {"opacity": opacities[:16], "last": opacities[-1:]})

    between, back, fade = arrival(of(frames, "still"), up["still"], down["still"])
    check("motion-reduced.on.other-purposes", up["still"] != down["still"] and not between and all(f[3] == 1 for f in of(frames, "still")),
          {"between": between[:6], "opacity": fade[:8]})

    frames = record(a, lambda: a.action("move"))
    between, back, _ = arrival(of(frames, "bar"), down["bar"], up["bar"])
    check("motion-reduced.on.out", place(a, "bar") == up["bar"] and not between and not back, {"between": between[:6], "back": back[:4]})

    frames = record(a, lambda: a.action("sweep"), span=1.4)
    seen = of(frames, "swept")
    fades = sum(1 for b, c in zip(seen, seen[1:]) if b[3] > 0.5 >= c[3])
    places = len({f[1] for f in seen})
    # The fade is over 180 ms after it starts, and the place goes on changing for 500: what is
    # drawn from 250 ms on is whole, or it is being held at nothing.
    began = next((f[0] for f in seen if f[3] <= 0.5), None)
    held = [f for f in seen if began is not None and f[0] - began >= 250 and f[3] < 0.98]
    check("motion-reduced.on.every-frame", places >= 10 and fades == 1 and not held and seen[-1][3] == 1,
          {"fades": fades, "places": places, "held": held[:4], "opacity": [f[3] for f in seen][:24], "last": seen[-1:]})

    frames = record(a, lambda: a.action("enter"))
    seen = of(frames, "late")
    drops = [(b, c) for b, c in zip(seen, seen[1:]) if c[3] < b[3] - 0.01]
    check("motion-reduced.on.entering", len({f[1] for f in seen}) == 2 and not drops and seen[-1][3] == 1,
          {"drops": drops[:4], "seen": seen[:16]})


def drag_check(a):
    b = find(a.tree(), "drag")["bounds"]
    o = window_rect(a.p.pid)
    x, y = int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2)
    start = place(a, "drag")
    send_input(f"move {x} {y}\n")
    time.sleep(0.1)
    send_input("down\n")
    time.sleep(0.1)
    seen = []
    for dx in (20, 60, 120, 180):
        send_input(f"move {x + dx} {y}\n")
        time.sleep(0.15)
        a.inspect.idle(5)
        a.inspect.present()
        seen.append((dx, round(place(a, "drag")[0] - start[0], 1), a.inspect.call("drawn", ids=["drag"])["drag"]["opacity"]))
    send_input("up\n")
    check("motion-reduced.on.drag", all(abs(dx - went) <= 1 and opacity == 1 for dx, went, opacity in seen), {"asked_went_opacity": seen})


def lands_check(a):
    old = place(a, "far-bar")

    def press_then_switch():
        a.action("far")
        time.sleep(0.08)
        write_state(1)

    frames = record(a, press_then_switch)
    new = place(a, "far-bar")
    seen = [f[1] for f in of(frames, "far-bar")]
    way = new[0] - old[0]
    under_way = sum(old[0] < x < new[0] for x in seen)
    at = next((i for i, x in enumerate(seen) if x == new[0]), None)
    # A spring that runs its course comes to its end by less than a point at a time.
    last_step = None if not at else round(new[0] - seen[at - 1], 1)
    check("motion-reduced.lands-as-it-comes-on", way > 100 and under_way >= 2 and last_step is not None and last_step > 0.05 * way,
          {"way": way, "frames_under_way": under_way, "last_step": last_step, "x": seen[:30]})


def main():
    p = portal(0)
    a = None
    try:
        a = launch()
        says(a, "told: full")
        travel_checks(a)
        switch(a, 1)
        reduced_checks(a)
        drag_check(a)
        switch(a, 0)
        lands_check(a)
        a.stop()
        write_state(1)
        a = launch()
        seen = says(a, "told: reduced")
        check("motion-reduced.at-start", seen == "told: reduced", {"told": seen})
    except Exception as e:
        check("motion-reduced", False, {"error": str(e)[:800]})
    finally:
        if a:
            a.stop()
        p.kill()
        p.wait()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
