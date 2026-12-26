#!/usr/bin/env python3
"""The app in front asks for a fast core, and an app behind does not (T1586; docs/threads.md), by the
kernel's own values for every thread of two apps of test/app/severalWindows.tsx, under our compositor.
"Asks" is a least speed of 1024 (sched_getattr's util_min); an app that does not has 0, none of its own.
Its two threads that make a frame, the drawing one and the JavaScript one, are those with a time slice of
0.5 ms (T1578).

- `.front`: the app whose window is in front has it on those two threads and no other; `.behind`: one
  that opened behind has it on none.
- `.switch`: brought forward one after the other, ten times: each time it goes with the front, and comes
  back with it. `.kept`: after those ten changes both apps have their slice and their nice value still.
- `.program`: a program and a thread that the app's thread starts then have neither the least speed nor
  the slice.
- `.menu`: a menu of the app, which takes the keyboard, is opened and closed: not given back and asked
  again, no call made.
- `.own-windows`: the front goes between two windows of one app: no call made. `.own-window-closes`: the
  one in front closes and the app's other one is in front: no call made.
- `.no-window`: an app that closes its last window and stays has it on none.
- `.refused`: under a kernel that refuses the call (a filter that answers sched_setattr with EPERM) the
  app in front was about to ask, has no thread with it, and answers a press.

Under our compositor only: without its binary the check is UNJUDGED, except where the run must have one
(painter.py). UNJUDGED too where the kernel has no least speed to set. Linux, after behaviour.sh has built
the app:

    python3 packages/components/test/fast_core.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import ctypes, errno, os, re, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import find  # noqa: E402
from painter import COMPOSITOR, wait_for  # noqa: E402
from several_windows import KEPT, Ours, Several  # noqa: E402

SPEED, SLICE_NS = 1024, 500_000
SETATTR, GETATTR = {"x86_64": (314, 315), "aarch64": (274, 275)}[os.uname().machine]
# How long something that must not happen is waited for.
QUIET_S = 0.4


class SchedAttr(ctypes.Structure):
    _fields_ = [("size", ctypes.c_uint32), ("policy", ctypes.c_uint32), ("flags", ctypes.c_uint64), ("nice", ctypes.c_int32),
                ("priority", ctypes.c_uint32), ("runtime", ctypes.c_uint64), ("deadline", ctypes.c_uint64), ("period", ctypes.c_uint64),
                ("util_min", ctypes.c_uint32), ("util_max", ctypes.c_uint32)]


LIBC = ctypes.CDLL(None, use_errno=True)


def scheduled(tid):
    """(least speed, slice, nice) of a thread, as the kernel has them."""
    a = SchedAttr()
    if LIBC.syscall(GETATTR, tid, ctypes.byref(a), ctypes.sizeof(a), 0) != 0:
        raise OSError(ctypes.get_errno(), "sched_getattr")
    return a.util_min, a.runtime, a.nice


def has_speed_min():
    """Whether this kernel has a least speed to set: asked for this thread, read back, and given up."""
    a = SchedAttr(size=ctypes.sizeof(SchedAttr), flags=0x20 | 0x10 | 0x08, util_min=SPEED)  # CLAMP_MIN, KEEP_PARAMS, KEEP_POLICY
    took = LIBC.syscall(SETATTR, 0, ctypes.byref(a), 0) == 0 and scheduled(0)[0] == SPEED
    a.util_min = 0xFFFFFFFF
    LIBC.syscall(SETATTR, 0, ctypes.byref(a), 0)
    return took


def threads(s):
    """Every thread of the app."""
    out = {}
    for tid in map(int, os.listdir(f"/proc/{s.a.p.pid}/task")):
        try:
            out[tid] = scheduled(tid)
        except OSError as e:
            if e.errno != errno.ESRCH:
                raise
    return out


def making(s):
    """The threads with the short slice: the two that make a frame."""
    return {tid for tid, (_, slice_ns, _) in threads(s).items() if slice_ns == SLICE_NS}


def asking(s):
    return {tid for tid, (speed, _, _) in threads(s).items() if speed == SPEED}


def has_it(s):
    two = making(s)
    return len(two) == 2 and s.a.p.pid in two and asking(s) == two


def has_none(s):
    return not asking(s)


def settles(*want):
    """Each app of (app, has it) comes to that, and stays so."""
    now = lambda: all((has_it if it else has_none)(s) for s, it in want)
    if not wait_for(now, 3, 0.02):
        return False
    time.sleep(QUIET_S)
    return now()


def seen(*apps):
    return {f"app {i}": {"two": sorted(making(s)), "asking": sorted(asking(s)), "calls": calls(s), "all": threads(s)} for i, s in enumerate(apps)}


def judge(name, ok, detail):
    check(f"fast-core.{name}", bool(ok), detail)


def calls(s):
    """What the app has asked and given back, in order (KIT_TRACE_WINDOW)."""
    return [m == "true" for m in re.findall(r'"what":"fast-core","at":[\d.]+,"asked":(true|false)', open(s.a.err_path, errors="replace").read())]


def menu_of(s):
    is_open = lambda: find(s.tree("a"), "menu-menu") is not None
    s.click("a", "menu")
    opened = wait_for(is_open, 3, 0.05)
    time.sleep(QUIET_S)
    held = has_it(s)
    s.side.key("Escape")
    closed = wait_for(lambda: not is_open(), 3, 0.05)
    return bool(opened), held, bool(closed)


def run(work, side):
    a = Several(work, side, "front", ids="a")
    b = None
    try:
        judge("front", settles((a, True)), seen(a))
        b = Several(work, side, "behind", kit={**KEPT, "id": "com.rougeos.test.SeveralBehind"}, ids="b", n=1)
        wait_for(lambda: b.window("b"), 5, 0.02)
        nice = {s: {n for _, _, n in threads(s).values()} for s in (a, b)}
        was_behind = not b.window("b")["focused"]
        judge("behind", was_behind and settles((a, True), (b, False)), {"opened behind": was_behind, **seen(a, b)})

        wrong = []
        for i in range(10):
            front, behind, id = (b, a, "b") if i % 2 == 0 else (a, b, "a")
            front.focus(id)
            if not settles((front, True), (behind, False)):
                wrong.append({"change": i, **seen(a, b)})
                break
        judge("switch", not wrong, wrong or {"calls": [calls(a), calls(b)]})
        kept = {i: [threads(s)[t][1:] for t in making(s)] for i, s in enumerate((a, b))}
        judge("kept", all(len(kept[i]) == 2 and {n for _, n in kept[i]} <= nice[s] for i, s in enumerate((a, b))), {"slice and nice of the two": kept, "nice at the start": [sorted(v) for v in nice.values()]})

        a.focus("a")
        settles((a, True))
        before = set(threads(a))
        program = a.cmd("spawn")["pid"]
        try:
            new = {tid: v for tid, v in threads(a).items() if tid not in before}
            of_program = scheduled(program)
            judge("program", new and has_it(a) and of_program[0] != SPEED and of_program[1] != SLICE_NS
                  and all(speed != SPEED and slice_ns != SLICE_NS for speed, slice_ns, _ in new.values()),
                  {"program": of_program, "new threads": new, **seen(a)})
        finally:
            os.kill(program, 9)

        made = len(calls(a))
        opened, held, closed = menu_of(a)
        time.sleep(QUIET_S)
        judge("menu", opened and held and closed and has_it(a) and calls(a)[made:] == [], {"opened": opened, "held": held, "closed": closed, "calls": calls(a)[made:]})

        a.cmd("set", ids=["a", "c"])
        wait_for(lambda: a.window("c"), 5, 0.02)
        a.focus("a")
        settles((a, True))
        made = len(calls(a))
        for id in "cacaca":
            a.focus(id)
        judge("own-windows", settles((a, True), (b, False)) and calls(a)[made:] == [], {"calls": calls(a)[made:], **seen(a, b)})
        a.focus("c")
        settles((a, True))
        made = len(calls(a))
        a.cmd("set", ids=["a"])
        wait_for(lambda: not a.window("c"), 5, 0.02)
        focused = wait_for(lambda: (a.window("a") or {}).get("focused"), 3, 0.02)
        judge("own-window-closes", focused and settles((a, True), (b, False)) and calls(a)[made:] == [], {"the other one in front": bool(focused), "calls": calls(a)[made:], **seen(a)})

        a.cmd("set", ids=[])
        wait_for(lambda: not a.window("a"), 5, 0.02)
        judge("no-window", settles((a, False)) and a.alive(), {"alive": a.alive(), **seen(a)})
    finally:
        for s in (a, b):
            if s:
                s.stop()


class Filter(ctypes.Structure):
    _fields_ = [("code", ctypes.c_uint16), ("jt", ctypes.c_uint8), ("jf", ctypes.c_uint8), ("k", ctypes.c_uint32)]


class Program(ctypes.Structure):
    _fields_ = [("len", ctypes.c_uint16), ("filter", ctypes.POINTER(Filter))]


def refused(work, side):
    """Last: the filter is on this process from here on, and every program it starts has it."""
    # Classic BPF: load the call's number; if it is sched_setattr's, answer EPERM, else allow.
    filters = (Filter * 4)((0x20, 0, 0, 0), (0x15, 0, 1, SETATTR), (0x06, 0, 0, 0x00050000 | errno.EPERM), (0x06, 0, 0, 0x7FFF0000))
    # no_new_privs first, without which only root may set a filter.
    if LIBC.prctl(38, 1, 0, 0, 0) != 0 or LIBC.prctl(22, 2, ctypes.byref(Program(4, filters)), 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "the filter was not set")
    s = Several(work, side, "refused", ids="a", n=2)
    try:
        asked = wait_for(lambda: calls(s)[-1:] == [True], 3, 0.02)
        opened, _, closed = menu_of(s)
        judge("refused", asked and opened and closed and has_none(s) and s.alive(), {"was about to ask": bool(asked), "menu": [opened, closed], **seen(s)})
    finally:
        s.stop()


def main():
    os.chdir(KIT)
    if not has_speed_min():
        print(f"UNJUDGED fast-core: this kernel has no least speed to set ({os.uname().release})", flush=True)
        return 0
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("fast-core.compositor", False, "no compositor, and this run must have one")
        else:
            print("UNJUDGED fast-core: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="fc-", dir=os.path.join(KIT, "build")) as work:
        side = Ours(work)
        try:
            run(work, side)
            refused(work, side)
        except Exception as e:
            check("fast-core.run", False, repr(e)[:900])
        finally:
            side.end()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
