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


def read(painter, n):
    a = App(painter=painter, n=n, size="640x480")
    try:
        # On the GPU from the first frame, a software GPU builds its pipelines before that frame:
        # a few seconds on a large machine, more on the workflow's four-processor runners.
        start = time.time()
        a.wait_first_frame(90)
        print(f"MEASURE drawn-on.{painter}.first-frame: {time.time() - start:.1f} s waited for it", flush=True)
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
