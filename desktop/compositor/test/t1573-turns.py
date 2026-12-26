#!/usr/bin/env python3
"""A trial of T1573: what a finished picture costs before and after, by turns, and a held one."""

import glob
import importlib.util
import os
import statistics
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

BEFORE, AFTER = sys.argv[1], sys.argv[2]
NODE = hc.vgem_node()


def on_cpu_ns(pid):
    return sum(int(open(p).read().split()[0]) for p in glob.glob(f"/proc/{pid}/task/*/schedstat"))


def run(renderer, target, late):
    """Microseconds of the compositor's processor time a frame, the median draw, frames a second."""
    rt = tempfile.mkdtemp()
    os.chmod(rt, 0o700)
    comp, ctl, env, log = hc.start(renderer, target, rt, "wayland-t", extra_env={
        "ROUGE_COMPOSITOR_TEST_DMABUF_NODE": NODE, "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1"})
    app = subprocess.Popen([f"{AFTER}/examples/fence-client", NODE, str(late)], env=env, stdout=subprocess.DEVNULL)
    try:
        time.sleep(1.0)
        a, c, t = hc.ask(ctl, {"cmd": "frames"}), on_cpu_ns(comp.pid), time.monotonic()
        time.sleep(4.0)
        b, d, u = hc.ask(ctl, {"cmd": "frames"}), on_cpu_ns(comp.pid), time.monotonic()
        n = b["frames"]["drawn"] - a["frames"]["drawn"]
        assert n > 100 and app.poll() is None, f"only {n} frames"
        draw = statistics.median(took for _, took in b["frames"]["recent"])
        held = (b["held"]["made"] - a["held"]["made"], b["held"]["woken"] - a["held"]["woken"]) if "held" in b else None
        return (d - c) / 1000 / n, draw, n / (u - t), held, n
    finally:
        app.kill()
        app.wait()
        hc.stop(comp, log)


for renderer in ("pixman", "gles"):
    got = {"before": [], "after": [], "held": [], "before-again": []}
    for round_ in range(10):
        order = [("before", BEFORE, -1), ("after", AFTER, -1), ("held", AFTER, 2), ("before-again", BEFORE, -1)]
        for name, target, late in (order if round_ % 2 == 0 else order[::-1]):
            r = run(renderer, target, late)
            got[name].append(r)
            print(f"{renderer} round {round_} {name}: {r[0]:.1f} us of processor a frame, draw p50 {r[1]:.0f} us, "
                  f"{r[2]:.1f} frames a second, held (made, woken) {r[3]} in {r[4]} frames", flush=True)
    for name, rs in got.items():
        cpu = sorted(r[0] for r in rs)
        print(f"ALL {renderer} {name}: processor a frame, median of 10: {statistics.median(cpu):.1f} us "
              f"(from {cpu[0]:.1f} to {cpu[-1]:.1f}); draw median {statistics.median(r[1] for r in rs):.0f} us")
print("turns done")
