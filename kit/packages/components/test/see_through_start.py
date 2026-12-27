#!/usr/bin/env python3
"""A see-through window starts as fast as an opaque one (`see-through-start`; T766). On our
compositor an app's window opens see-through, for the blur behind its material (T530). The
renderer used to open such a window on the GPU, so that its first frame waited for the driver, the
device and its programs, where an opaque window's is drawn at once by the CPU painter. The
components' app window (test/app/appWindow.tsx) is opened ROUNDS times each way in turn, with the
painter as shipped:

- `see-through-start.on-cpu`: in every start, what first drew the see-through window is not the GPU
  (the log's first "the window is drawn on" line: "pending" or "cpu", never "gpu" or
  "gpu-software"), and it did open see-through (the compositor's answer about its material).
- `see-through-start.no-later`: the median time from the process's start to the first frame is at
  most MARGIN_MS more than the opaque window's.

The compositor's binary as for the painter's check (painter.py); without one an UNJUDGED line.

Linux:
    python3 packages/components/test/see_through_start.py     # after building test/app/appWindow.tsx"""
import os, re, shutil, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from shape import APP_SIZE, BUNDLE, start, stop  # noqa: E402

ROUNDS = 7
# On the remote build machine the see-through window was 0 to 6 ms later than the opaque one, and
# 65 ms later while the renderer opened it on the GPU, a software one (medians, 2026-12-23).
MARGIN_MS = 30


def median(xs):
    return sorted(xs)[len(xs) // 2]


def one(n, rt, name, see_through):
    a = App(bundle=BUNDLE, size=APP_SIZE, n=n, painter="shipped", env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name},
            cwd=KIT, args=("--title-bar", "hidden" if see_through else "shown"))
    try:
        first = a.wait_first_frame(60)
        a.wait_sockets()
        a.inspect.idle(5)
        window = a.inspect.call("window")
        drawn = re.findall(r"the window is drawn on: (\S+)", open(a.err_path, errors="replace").read())
        return {"ms": first["sinceLaunchMs"], "drawn": drawn, "material": window.get("material") is not None}
    finally:
        a.stop()


def main():
    if not os.path.exists(COMPOSITOR):
        print("UNJUDGED see-through-start: no compositor binary (KIT_COMPOSITOR)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kst-")
    comp, log, log_path, rt, _ = start(1, work, "kit-see-through")
    try:
        see, opaque = [], []
        for i in range(ROUNDS + 1):
            pair = [one(70, rt, "kit-see-through", True), one(71, rt, "kit-see-through", False)]
            # The first pair reads the files into memory.
            if i:
                see.append(pair[0])
                opaque.append(pair[1])
        check("see-through-start.on-cpu", all(s["material"] and s["drawn"] and s["drawn"][0] in ("pending", "cpu") for s in see),
              [[s["drawn"], s["material"]] for s in see])
        a, b = median([s["ms"] for s in see]), median([o["ms"] for o in opaque])
        check("see-through-start.no-later", a <= b + MARGIN_MS,
              {"see_through_ms": sorted(s["ms"] for s in see), "opaque_ms": sorted(o["ms"] for o in opaque), "margin": MARGIN_MS})
    except Exception as e:  # noqa: BLE001
        check("see-through-start.ran", False, repr(e))
    finally:
        stop(comp, log, log_path, "compositor-see-through-start.log")
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
