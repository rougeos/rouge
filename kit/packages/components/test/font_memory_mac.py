#!/usr/bin/env python3
"""A font registered from its file is in an app's memory once, on macOS (T653, T1080).

The fixture (app/tableOpen.tsx) with the library's own font, and then with a large one of the
system's (`FONT`) registered beside it, `STARTS` times each in turn:

- `os.mac.font-memory`: `SETTLED_S` after its first frame, the app with the large font takes about
  that font's size more. Read into one buffer and copied into another, it takes twice its size:
  macOS 27 goes on counting the freed buffer as the app's. macOS 15 does not, so this check holds
  the reading on macOS 27 only.

macOS only, with a display (the workflow's runner with macOS 27).

    KIT_ADDON=… python3 packages/components/test/font_memory_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when it could not be judged, else 0."""
import ctypes, os, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
BUNDLE = os.path.join(HERE, "app", "dist", "tableOpen.mjs")
OWN = os.path.join(KIT, "fonts", "files", "InterVariable.ttf")
FONT = "/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
STARTS = 2
SETTLED_S = 4
# How many times its size it may take: 1.0 was measured, and 2.0 with the copy. Below the least, the
# app did not register it, or no longer reads it into memory, and this check judges nothing.
LEAST, MOST = 0.8, 1.25
libc = ctypes.CDLL(None)


def footprint(pid):
    """What the system counts as the process's own memory, in MB."""
    info = (ctypes.c_uint64 * 64)()
    # rusage_info_v4: ri_uuid takes the first two words, ri_phys_footprint is the eighth field after it.
    if libc.proc_pid_rusage(pid, 4, ctypes.byref(info)):
        raise RuntimeError("proc_pid_rusage failed")
    return info[2 + 7] / 1e6


def start(work, fonts):
    """The footprint of an app with these fonts registered."""
    err = os.path.join(work, "app.err")
    env = dict(os.environ, KIT_FONT_INTERFACE=":".join(fonts), KIT_TRACE="1")
    with open(err, "w") as log:
        app = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "460x420"], cwd=KIT, env=env,
                               stdout=subprocess.DEVNULL, stderr=log)
    try:
        end = time.time() + 30
        while '"first-frame"' not in (said := open(err, errors="replace").read()):
            if app.poll() is not None or time.time() > end:
                raise RuntimeError(f"no first frame (exit {app.poll()}): {said[-800:]}")
            time.sleep(0.05)
        time.sleep(SETTLED_S)
        return footprint(app.pid)
    finally:
        app.kill()
        app.wait()


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac.font-memory: SKIPPED, macOS only", flush=True)
        return 0
    if not os.path.exists(FONT):
        not_judged("os.mac.font-memory", "the system has no such font", {"font": FONT})
        return 2
    without, with_it = [], []
    with tempfile.TemporaryDirectory(prefix="kit-fm-") as work:
        try:
            for _ in range(STARTS):
                without.append(start(work, [OWN]))
                with_it.append(start(work, [OWN, FONT]))
        except RuntimeError as e:
            check("os.mac.font-memory", False, str(e))
            return 1
    size = os.path.getsize(FONT) / 1e6
    times = (statistics.median(with_it) - statistics.median(without)) / size
    check("os.mac.font-memory", LEAST <= times <= MOST,
          {"times its size": round(times, 2), "font MB": round(size, 1), "without MB": [round(v, 1) for v in without], "with MB": [round(v, 1) for v in with_it]})
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
