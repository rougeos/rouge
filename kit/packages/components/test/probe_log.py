#!/usr/bin/env python3
"""The probe log at the framework's level (desktop/touchpad/docs/probe-log.md, T510).

Under our compositor, headless with its test input, the touchpad probe app
(apps/demo/src/touchpadProbe.tsx) is started with `KIT_PROBE_RECORD`, the pointer is put over its list,
and the synthetic trace `replay-check` is replayed at its recorded times by the touchpad workspace's
own replay (desktop/touchpad): a rest, a flick up and a faster one down, a one-finger move, a tap, a
click and a pinch. Then the log is read.

- `probe-log.header`: the first line names the writer and the level, and nothing else of the machine.
- `probe-log.scroll`: a finger's scroll, with its begin, changes and end, in points, both ways.
- `probe-log.glide`: after a lift, what the list's `onScroll` was told: a `begin` and changes, the
  way the finger went.
- `probe-log.move`, `.button`, `.pinch`: the one-finger move; the tap's and the click's presses and
  releases of the left button; the pinch from begin to end, its scale the fingers' own (30 to 50 mm).
- `probe-log.only`: no line holds a field or a word that is not the format's, so no name, path or
  text of anyone's.
- `probe-log.times`: each line's own time is not after the time it was read, which only goes on.
- `probe-log.off`: without the variable, no writer thread runs; with it, one does.

The binaries: our compositor as for the painter's check, and `rouge-touchpad-trace` and
`rouge-touchpad-replay` beside it (the kit workflow builds them with it). Without them an UNJUDGED
line, except where the workflow says this run must have the compositor, where it is a FAIL. The exit
status is the number of failures.

    python3 packages/components/test/probe_log.py         # after building the probe app"""
import json, os, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find, threads  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
import flick  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "touchpadProbe.mjs")
TOOLS = os.path.dirname(COMPOSITOR)
TRACE_TOOL = os.path.join(TOOLS, "rouge-touchpad-trace")
REPLAY = os.path.join(TOOLS, "rouge-touchpad-replay")
THREAD = "kit-probe-log"
# Every field a line may have, and every word one may hold.
FIELDS = {"k", "t", "arr", "v", "writer", "level", "clock", "times", "x", "y", "button", "state", "unit",
          "source", "phase", "momentum", "dx", "dy", "scale"}
WORDS = {"probe", "kit", "framework", "monotonic", "us", "move", "button", "scroll", "pinch", "press",
         "release", "pt", "line", "wheel", "begin", "change", "end", "none"}


def app_threads(pid):
    """The names of the threads of the app and of the processes it started."""
    names, todo = set(), [pid]
    while todo:
        p = todo.pop()
        try:
            names |= {name for name, _, _ in threads(p).values()}
            for tid in os.listdir(f"/proc/{p}/task"):
                todo += [int(c) for c in open(f"/proc/{p}/task/{tid}/children").read().split()]
        except OSError:
            pass
    return names


def lines(path):
    """The log's whole lines so far."""
    try:
        return [json.loads(l) for l in open(path).read().split("\n")[:-1]]
    except FileNotFoundError:
        return []


def judge(got):
    head = dict(got[0]) if got else {}
    check("probe-log.header", head == {"k": "probe", "v": 1, "writer": "kit", "level": "framework",
                                       "clock": "monotonic", "times": "us"}, head)
    body = got[1:]
    of = lambda kind: [e for e in body if e.get("k") == kind]

    scroll = of("scroll")
    finger = [e for e in scroll if e["momentum"] == "none"]
    check("probe-log.scroll",
          {"begin", "change", "end"} <= {e["phase"] for e in finger} and all(e["unit"] == "pt" for e in finger)
          and any(e.get("dy", 0) > 0 for e in finger) and any(e.get("dy", 0) < 0 for e in finger),
          {"lines": len(finger), "phases": sorted({e["phase"] for e in finger}), "first": finger[:3]})

    # Each glide's lines, with the way the finger went before it.
    glides, way = [], 0
    for e in scroll:
        if e["momentum"] == "none":
            way = e.get("dy", 0) or way
        elif e["momentum"] == "begin":
            glides.append((way, [e]))
        elif glides:
            glides[-1][1].append(e)
    # The first movement after a lift may be what was left of the finger's own.
    longest = max(glides, key=lambda g: len(g[1]), default=(0, []))
    check("probe-log.glide",
          len(longest[1]) > 3 and {e["phase"] for e in longest[1]} == {"none"}
          and all(e.get("dy", 0) * longest[0] > 0 for e in longest[1]),
          {"glides": [len(g[1]) for g in glides], "finger went": longest[0], "lines": longest[1][:4]})

    moves = of("move")
    check("probe-log.move", len(moves) > 5 and moves[-1]["x"] > moves[0]["x"], {"moves": len(moves), "first and last": moves[:1] + moves[-1:]})

    buttons = [(e["button"], e["state"]) for e in of("button")]
    check("probe-log.button", buttons == [(272, "press"), (272, "release")] * 2, buttons)

    pinch = of("pinch")
    phases = [e["phase"] for e in pinch]
    check("probe-log.pinch",
          phases[:1] == ["begin"] and phases[-1:] == ["end"] and set(phases[1:-1]) == {"change"}
          and abs(pinch[-1]["scale"] - 50 / 30) < 0.02,
          {"phases": phases, "scales": [round(e["scale"], 3) for e in pinch]})

    odd = [e for e in got if set(e) - FIELDS or any(isinstance(v, str) and v not in WORDS for v in e.values())]
    check("probe-log.only", bool(got) and not odd, odd[:3])

    arrived = [e["arr"] for e in body]
    check("probe-log.times", bool(body) and arrived == sorted(arrived) and all(e["t"] <= e["arr"] for e in body),
          {"late": [e for e in body if e["t"] > e["arr"]][:3]})


def run(work):
    comp, log, log_path, rt, ctl = flick.start(work, "probe")
    env = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "probe"}
    path = os.path.join(work, "probe.jsonl")
    a = None
    try:
        a = App(bundle=BUNDLE, size="600x500", env=dict(env, KIT_PROBE_RECORD=None))
        a.wait_first_frame(30)
        off = app_threads(a.p.pid)
        a.stop()
        a = App(bundle=BUNDLE, size="600x500", env=dict(env, KIT_PROBE_RECORD=path))
        a.wait_first_frame(30)
        a.wait_sockets()
        on = app_threads(a.p.pid)
        check("probe-log.off", THREAD in on and THREAD not in off and len(off) > 1, {"with": sorted(on), "without": sorted(off)})
        w = wait_for(lambda: flick.the_window(ctl), 10)
        pad = find(a.tree(), "probe-list")
        if not w or not pad:
            check("probe-log.ready", False, {"window": w, "list": bool(pad)})
            return
        x, y, width, height = pad["bounds"]
        ask(ctl, {"cmd": "test_motion", "x": w["x"] + x + width / 3, "y": w["y"] + y + height / 2})
        if not wait_for(lambda: any(e["k"] == "move" for e in lines(path)), 5):
            check("probe-log.ready", False, {"no move logged": lines(path)})
            return
        a.inspect.idle(8)
        # The pointer's way to its place is not the trace's.
        before = len(lines(path))
        trace = os.path.join(work, "replay-check.jsonl")
        with open(trace, "w") as f:
            subprocess.run([TRACE_TOOL, "synth", "replay-check"], stdout=f, check=True, timeout=30)
        done = subprocess.run([REPLAY, trace, "--socket", ctl], capture_output=True, text=True, timeout=60)
        answer = done.stdout.strip()
        check("probe-log.replay", done.returncode == 0 and '"ok":true' in answer, {"said": answer, "errors": done.stderr[-500:]})
        # The trace ends with the pinch.
        wait_for(lambda: any(e["k"] == "pinch" and e["phase"] == "end" for e in lines(path)), 10)
        a.inspect.idle(8)
        time.sleep(0.3)
        got = lines(path)
        judge(got[:1] + got[before:])
    finally:
        if a:
            a.stop()
        comp.send_signal(15)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "probe-log")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))
        if os.path.exists(path):
            shutil.copy(path, os.path.join(saved, "probe.jsonl"))


def main():
    missing = [p for p in (COMPOSITOR, TRACE_TOOL, REPLAY) if not os.access(p, os.X_OK)]
    if missing:
        names = ", ".join(os.path.relpath(p, KIT) for p in missing)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("probe-log.binaries", False, f"not there, and this run must have them: {names}")
            return len(failures)
        print(f"UNJUDGED probe-log: SKIPPED, not there: {names} (KIT_COMPOSITOR; the kit workflow builds them, T510)")
        return 0
    if not os.path.exists(BUNDLE):
        check("probe-log.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-probe-log-", dir="/tmp")
    try:
        run(work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
