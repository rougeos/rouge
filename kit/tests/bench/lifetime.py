#!/usr/bin/env python3
"""What an app that runs without a window gains (T486; docs/app-structure.md, "An app that runs
without a window"): its window opened again against a cold start, to the same frame, and its
private memory open and kept. The app is the behaviour suite's packages/components/test/app/
lifetime.tsx (built by behaviour.sh, or by hand), a window holding a page of 40 rows, started as
lifetime.py starts it. Measured, ROUNDS times each, on the CPU painter:

- cold: from the process's start to the first frame with the content on screen (the
  `first-frame` line's time), for the app declaring kit.runsWithoutWindow (its launcher starts
  itself once again, with the allocator's two pools) and for the same app not declaring it;
- windowless, then opened: started with --windowless, asked to open as soon as it listens; from
  the process's start to that first frame (what a launch that starts the app will cost);
- reopen: closed by the person (sway's kill), then rendered again; from the command to the first
  frame with the content (remounted) on screen, as the app times it;
- memory: smaps' Private_Dirty and Pss with the window open, and kept with none.

Linux, in a sway session (tests/lib/session.sh start 1):

    python3 tests/bench/lifetime.py [--rounds 10]

Prints one JSON object."""
import argparse, json, os, sys, tempfile, shutil, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import summary, window_rect  # noqa: E402
from lifetime import KEPT, PLAIN, Started, sway_close  # noqa: E402
from compositor import wait_for  # noqa: E402


def rollup(pid):
    out = {}
    for line in open(f"/proc/{pid}/smaps_rollup"):
        k, _, v = line.partition(":")
        if k in ("Pss", "Private_Dirty"):
            out[k] = int(v.split()[0])
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rounds", type=int, default=10)
    rounds = ap.parse_args().rounds
    work = tempfile.mkdtemp(prefix="kit-lifetime-bench-", dir="/tmp")
    out = {"rounds": rounds, "cold_kept_ms": [], "cold_plain_ms": [], "windowless_opened_ms": [], "reopen_ms": []}
    try:
        n = 0
        for _ in range(rounds):
            for kit, key in ((KEPT, "cold_kept_ms"), (PLAIN, "cold_plain_ms")):
                n += 1
                s = Started(work, f"cold-{n}", kit)
                out[key].append(round(s.a.first["ms"] - s.a.spawn_ms, 1))
                s.stop()
            n += 1
            s = Started(work, f"windowless-{n}", KEPT, args=["--windowless"], wait_frame=False)
            try:
                s.cmd("open")
                ff = s.a.wait_first_frame(10)
                out["windowless_opened_ms"].append(round(ff["ms"] - s.a.spawn_ms, 1))
            finally:
                s.stop()
        s = Started(work, "kept", KEPT)
        try:
            time.sleep(1)
            out["open"] = rollup(s.pid)
            for i in range(rounds * 2):
                sway_close(s.pid)
                wait_for(lambda: window_rect(s.pid) is None, 5, 0.01)
                time.sleep(0.3)
                if i == 0:
                    time.sleep(1)
                    out["kept"] = rollup(s.pid)
                out["reopen_ms"].append(s.cmd("open")["ms"])
                wait_for(lambda: window_rect(s.pid), 5, 0.01)
                time.sleep(0.2)
        finally:
            s.stop()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    for k in ("cold_kept_ms", "cold_plain_ms", "windowless_opened_ms", "reopen_ms"):
        out[k + "_summary"] = summary(out[k])
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
