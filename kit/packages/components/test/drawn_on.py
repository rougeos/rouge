#!/usr/bin/env python3
"""What draws a window (`drawn-on`; T042): the inspect's `window` request reports it as `drawnOn`
(`on`: "gpu", "gpu-software", "cpu" or "pending"; `gpu`: the GPU adapter's name once one was made;
`why`: the reason the GPU was given up, when it was), and the app's log says it in one line when it
changes ("kit: the window is drawn on: ...").

- `drawn-on.gpu`: the demo with the GPU asked for from the first frame (the shipped painter
  setting turned off: `painter="gpu"` in tests/lib/kitapp.py). The window is drawn on a GPU, a
  software one counting (lavapipe, in the workflow's container and in a VM), with the adapter
  named, and the log line says so. This is the reading the image's graphics run is held to: where
  it reads "cpu", its `why` says what failed.
- `drawn-on.cpu`: the demo on the software painter (`painter="cpu"`): the window reads "cpu", so the
  reading follows the window and is not a constant.

Linux, in the headless session (tests/lib/session.sh).
  python3 drawn_on.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402
from behaviour import check, failures  # noqa: E402


def cpu_seconds(pid):
    """User and system time of a process and its threads, in seconds (Linux)."""
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return round((int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK"), 1)


def threads(pid):
    """Each thread of the app that is not asleep in a poll: its name, state and what it waits in."""
    seen = {}
    for t in os.listdir(f"/proc/{pid}/task"):
        try:
            name = open(f"/proc/{pid}/task/{t}/comm").read().strip()
            state = open(f"/proc/{pid}/task/{t}/stat").read().rsplit(")", 1)[1].split()[0]
            wchan = open(f"/proc/{pid}/task/{t}/wchan").read().strip()
        except OSError:
            continue
        key = f"{name} {state} {wchan}"
        seen[key] = seen.get(key, 0) + 1
    return seen


def windows():
    """What the compositor shows: each window's app, pid, whether it is visible, and the focus."""
    import json, subprocess
    try:
        tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    except Exception as e:  # noqa: BLE001
        return repr(e)
    out, stack = [], [tree]
    while stack:
        n = stack.pop()
        if n.get("type") in ("con", "floating_con") and n.get("pid"):
            out.append({k: n.get(k) for k in ("app_id", "pid", "visible", "focused", "fullscreen_mode", "rect")})
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return out


def read(painter, n):
    a = App(painter=painter, n=n, size="640x480")
    try:
        # The first frame can take long on a software GPU (T042: over 20 s on the workflow's
        # runners). The time is printed with the app's processor time beside it, second by second,
        # so that a run tells work (processor time growing with the wait) from a wait (it does not).
        # This part judges what drew, not how fast: it fails only at the limit.
        start, cpus, steps = time.time(), len(os.sched_getaffinity(0)), []
        while True:
            try:
                a.wait_first_frame(1)
                break
            except RuntimeError as e:
                if "no first frame" not in str(e):
                    raise
                if time.time() - start > 90:
                    print(f"MEASURE drawn-on.{painter}.no-first-frame: {time.time() - start:.1f} s, {cpus} processors; "
                          f"[s, processor s] {steps[::5]}; threads {threads(a.p.pid)}; windows {windows()}", flush=True)
                    raise
                steps.append([round(time.time() - start), cpu_seconds(a.p.pid)])
        print(f"MEASURE drawn-on.{painter}.first-frame: {time.time() - start:.1f} s, the app's processor time "
              f"{cpu_seconds(a.p.pid)} s, {cpus} processors; [s, processor s] {steps[::5]}", flush=True)
        a.wait_sockets()
        a.inspect.idle(5)
        # The reading is taken at each build: one more build, after the window has settled.
        a.inspect.call("appearance", dark=True)
        a.inspect.idle(5)
        drawn = a.inspect.call("window").get("drawnOn") or {}
        lines = [line.strip() for line in open(a.err_path) if "kit: the window is drawn on:" in line]
        return drawn, lines
    finally:
        a.stop()


def main():
    drawn, lines = read("gpu", 60)
    check("drawn-on.gpu", drawn.get("on") in ("gpu", "gpu-software") and bool(drawn.get("gpu"))
          and any(f"drawn on: {drawn.get('on')}" in line for line in lines), {"drawnOn": drawn, "log": lines[-3:]})
    drawn, lines = read("cpu", 61)
    check("drawn-on.cpu", drawn.get("on") == "cpu" and any("drawn on: cpu" in line for line in lines),
          {"drawnOn": drawn, "log": lines[-3:]})
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
