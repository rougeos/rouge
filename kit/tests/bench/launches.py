#!/usr/bin/env python3
"""A launch of an app that runs without a window, warm against cold (T486; docs/app-structure.md,
"Launches"): the time from the launch to the app's window's first frame on screen. The app is the
behaviour suite's packages/components/test/app/launches.tsx (built by behaviour.sh, or by hand),
started as launches.py starts it. Measured, ROUNDS times each, on the CPU painter:

- cold: no process; `kit-react start` of the app, from its start to the first frame (the
  `first-frame` line's time);
- warm, by a call: the app running with no window; `Activate` on the bus (gdbus, its own start
  included), from the call to the first frame (the app's `shown` line);
- warm, by a start: the same, from a second `kit-react start`, which hands the launch over and
  ends (a Node start included), from its start to the first frame.

Between warm rounds the window is closed by the person (sway's kill). Linux, in a sway session
(tests/lib/session.sh start 1):

    python3 tests/bench/launches.py [--rounds 10]

Prints one JSON object."""
import argparse, json, os, shutil, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import summary, window_rect  # noqa: E402
from launches import KEPT, Started, gdbus, owner_pid  # noqa: E402
from lifetime import sway_close  # noqa: E402
from compositor import wait_for  # noqa: E402


def first_frame(s, timeout=20):
    """The `first-frame` line's time, from the app's stderr."""
    def seen():
        for line in open(s.err_path, errors="replace"):
            if line.startswith("{") and '"first-frame"' in line:
                return json.loads(line)["ms"]
        return None
    return wait_for(seen, timeout, 0.005)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rounds", type=int, default=10)
    rounds = ap.parse_args().rounds
    work = tempfile.mkdtemp(prefix="kit-launches-bench-", dir="/tmp")
    out = {"rounds": rounds, "cold_ms": [], "warm_call_ms": [], "warm_start_ms": []}
    try:
        for i in range(rounds):
            t = time.time() * 1000
            s = Started(work, f"cold-{i}", KEPT)
            ff = first_frame(s)
            out["cold_ms"].append(round(ff - t, 1) if ff else None)
            s.stop()
            wait_for(lambda: owner_pid() is None, 5, 0.01)
        s = Started(work, "warm", KEPT, args=["--windowless"])
        try:
            wait_for(lambda: owner_pid() == s.p.pid, 30, 0.02)
            for i in range(rounds * 2):
                time.sleep(1.1)  # past the rate's second (kit_core::launch::MAX_PER_SECOND)
                before = len(s.events("shown"))
                t = time.time() * 1000
                if i % 2 == 0:
                    gdbus("Activate", "{}")
                    key = "warm_call_ms"
                else:
                    s.again()
                    key = "warm_start_ms"
                shown = wait_for(lambda: s.events("shown")[before:], 10, 0.002)
                out[key].append(round(shown[0]["frameAt"] - t, 1) if shown else None)
                wait_for(lambda: window_rect(s.p.pid), 5, 0.01)
                time.sleep(0.3)
                sway_close(s.p.pid)
                wait_for(lambda: window_rect(s.p.pid) is None, 5, 0.01)
        finally:
            s.stop()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    for k in ("cold_ms", "warm_call_ms", "warm_start_ms"):
        out[k + "_summary"] = summary([v for v in out[k] if v is not None])
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
