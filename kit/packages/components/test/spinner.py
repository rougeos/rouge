#!/usr/bin/env python3
"""The library's spinner (T1609), in app/spinner.tsx. Linux, in the headless session.

- `spinner.wait`: a spinner just mounted draws nothing for the first 300 ms, and is drawn whole
  after. Judged by the times of the frames, from the first that draws what was mounted with it: a
  busy machine only makes the wait longer, and the check asks for no less than 250 ms.
- `spinner.name`: it is a status named "Loading", or what its caller names it, in the inspect tree
  and as assistive technology reads it over AT-SPI.

    python3 spinner.py

Exit status: the number of failures."""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from description import linux_reader, until  # noqa: E402
from verdicts import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402


def run(a):
    a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    a.action("load")
    time.sleep(1.5)
    frames = a.inspect.call("lists", record=False).get("drawn") or []
    ink = lambda f: (f["nodes"].get("spin") or {}).get("opacity", 0)
    mounted = next((f["at"] for f in frames if "mark" in f["nodes"]), None)
    shown = next((f["at"] for f in frames if ink(f) > 0.02), None)
    waited = None if mounted is None or shown is None else round(shown - mounted)
    check("spinner.wait", waited is not None and waited >= 250 and ink(frames[-1]) > 0.95,
          {"waited ms": waited, "frames": len(frames), "opacity at the end": ink(frames[-1]) if frames else None})

    tree = a.tree()
    inside = [[(find(tree, id) or {}).get(k) for k in ("role", "label")] for id in ("spin", "named")]
    names = ["Loading", "Getting files"]
    read = linux_reader(a.p.pid)
    seen = [e.name for e in until(read, lambda s: all(any(e.name == n for e in s) for n in names))]
    check("spinner.name", inside == [["status", n] for n in names] and all(n in seen for n in names),
          {"inspect": inside, "read": sorted(set(seen))[:12]})


def main():
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on"], check=True, capture_output=True, timeout=10)
    try:
        a = App(bundle=os.path.join(HERE, "app", "dist", "spinner.mjs"), size="640x480", painter="cpu",
                env={"KIT_WATCH_DRAWN": "mark,spin"})
        try:
            a.wait_first_frame()
            a.wait_sockets()
            run(a)
        finally:
            a.stop()
    finally:
        subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "off"], check=False, capture_output=True, timeout=10)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
