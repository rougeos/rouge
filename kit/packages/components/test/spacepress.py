"""Space held on a focused switch, checkbox or radio shows the press as a pointer held on it does
(T040): the switch's thumb, the checkbox's box and the radio's circle draw their pressed colour
on every frame from the key going down to its coming up, the same colour a pointer press of the
same state draws, and their rest colour after. Read from the frames the window draws (the frame
recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`). Space still activates on
key down, as before; the pointer on release. Used by behaviour.py."""
import subprocess
import time

from kitapp import centre
import interrupted

HOLD_MS = 500
# Frames this close to the key's going down or coming up may still show the other state: the
# key reaches the window a little after the tool starts, and the release a little before it ends.
EDGE_MS = 120


def _frames(a, act):
    """The frames drawn while `act` runs and half a second after, with act's start and end (ms,
    on the recorder's clock: both are the wall clock of this machine)."""
    a.inspect.idle(5)
    time.sleep(0.4)
    a.inspect.call("lists", record=True)
    time.sleep(0.1)
    t0 = time.time() * 1000
    act()
    t1 = time.time() * 1000
    time.sleep(0.5)
    return a.inspect.call("lists", record=False).get("drawn") or [], t0, t1


def _shown(f, node):
    n = f["nodes"].get(node)
    return interrupted.drawn(n.get("shown") or n["fill"]) if n and (n.get("shown") or n.get("fill")) else None


def held(a, node, act):
    """What the window shows of `node` while the press is held: the colour of every frame drawn
    from the press (allowing EDGE_MS for it to arrive) to the release, with the colour on screen
    at that start (the last frame drawn before it: a window draws only on a change, so a press
    held still draws no frame); and the colour on screen after the release."""
    fr, t0, t1 = _frames(a, act)
    start, end = t0 + EDGE_MS, t1 - EDGE_MS
    before = [c for f in fr if f["at"] <= start and (c := _shown(f, node)) is not None]
    during = ([before[-1]] if before else []) + [c for f in fr if start < f["at"] <= end and (c := _shown(f, node)) is not None]
    after = [c for f in fr if (c := _shown(f, node)) is not None]
    return during, (after[-1] if after else None)


def hold_space():
    subprocess.run(["wtype", "-P", "space", "-s", str(HOLD_MS), "-p", "space"], check=True, timeout=10)


def hold_pointer(x, y):
    interrupted.send(f"move {int(x)} {int(y)}")
    time.sleep(0.2)

    def act():
        interrupted.send("down")
        time.sleep(HOLD_MS / 1000)
        interrupted.send("up")
    return act


def space_checks(a, check):
    """The switch, the checkbox and a radio, each held by Space (which turns it on), then held by
    the pointer in that same state (the pointer turns it on release): the two presses draw the
    same colour, held for the whole press, and the rest colour after."""
    rnd = lambda c: c and [round(v) for v in c]
    for target, node in (("switch", "switch-thumb"), ("checkbox", "checkbox-box"), ("radios-b", "radios-b-circle")):
        x, y = centre(a, target)
        a.action(target, "focus")
        time.sleep(0.2)
        key_during, key_after = held(a, node, hold_space)
        ptr_during, ptr_after = held(a, node, hold_pointer(x, y))
        kp = key_during[-1] if key_during else None
        pp = ptr_during[-1] if ptr_during else None
        # Held, the switch's thumb shows the press on every frame, while it travels too. The box
        # and the circle may fade to their new state: their last colour held is compared.
        steady = bool(key_during) and (target != "switch" or all(interrupted.dist(c, kp) <= 3 for c in key_during))
        ok = (kp is not None and pp is not None and steady and interrupted.dist(kp, pp) <= 3
              and key_after is not None and interrupted.dist(kp, key_after) > 6)
        if target == "switch":
            ok = ok and interrupted.dist(kp, interrupted.KNOB_PRESSED) <= 3 and interrupted.dist(key_after, interrupted.KNOB) <= 3
        check(f"{target}.space-held-shows-press", ok,
              {"key_pressed": rnd(kp), "pointer_pressed": rnd(pp), "key_after": rnd(key_after), "pointer_after": rnd(ptr_after),
               "frames_held": len(key_during)})
