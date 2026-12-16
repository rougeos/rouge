#!/usr/bin/env python3
"""Second perf pass, for what perf.py could not compare fairly:
- WindowServer's CPU next to the app's, because Native Shell animates with Core Animation (the
  work is done in the render server, outside the app's process) and Rune draws in its own process.
- Native Shell's frame rate during a scroll, read from its monitor panel every 0.2 s while the
  flick runs (perf.py read it once, at the end, when the list had stopped).
- Rune's spring, driven by pressing the Visual tab's spring button through accessibility.
    perf2.py   -> ~/rouge-test/results/perf/perf2.jsonl
"""
import json, os, re, subprocess, sys, threading, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import perf  # noqa: E402

WS = int(subprocess.run(["pgrep", "-x", "WindowServer"], capture_output=True, text=True).stdout.split()[0])


def run(name, app, screen, seconds, extra=(), action=None, size="1000x760", sample_nsh=False):
    a = perf.start(app, screen, size, extra)
    time.sleep(1.0)
    w0, c0, f0, t0 = perf.cpu_s(WS), perf.cpu_s(a["pid"]), perf.frames(a), time.time()
    fps_samples = []
    stop = [False]

    def sampler():
        while not stop[0]:
            m = re.search(r"(\d+) FPS", perf.nsh_panel(a))
            if m:
                fps_samples.append(int(m.group(1)))
            time.sleep(0.2)
    th = threading.Thread(target=sampler) if sample_nsh else None
    if th:
        th.start()
    if action:
        action(a)
    time.sleep(max(0, seconds - (time.time() - t0)))
    stop[0] = True
    if th:
        th.join()
    w1, c1, f1, t1 = perf.cpu_s(WS), perf.cpu_s(a["pid"]), perf.frames(a), time.time()
    dt = t1 - t0
    rec = {"scenario": name, "app": app, "size": size, "seconds": round(dt, 2),
           "app_cpu_pct": round(100 * (c1 - c0) / dt, 1), "windowserver_cpu_pct": round(100 * (w1 - w0) / dt, 1)}
    if f0 is not None and f1 is not None:
        rec["frames"] = f1 - f0
    if fps_samples:
        rec["nsh_fps_samples"] = fps_samples
    rec["time"] = time.strftime("%H:%M:%S")
    with open(os.path.join(perf.OUT, "perf2.jsonl"), "a") as f:
        f.write(json.dumps(rec) + "\n")
    print(json.dumps(rec), flush=True)
    perf.stop()
    time.sleep(0.8)


for _ in range(2):
    run("anim+blur", "rune", "visual", 5, extra=["DEMO_SPIN=1"])
    run("anim+blur", "react", "motion", 5)
    run("anim+blur", "nsh", "visuals", 5)
    run("idle", "rune", "tasks", 5)
    run("idle", "nsh", "tasks", 5)
    run("scroll flick", "rune", "big", 2.5, action=lambda a: perf.gesture(a, "flick-mid"))
    run("scroll flick", "nsh", "basics", 2.5, action=lambda a: perf.gesture(a, "flick-mid"), sample_nsh=True)
    run("spring (pressed)", "rune", "visual", 4, action=lambda a: [perf.sh(perf.VMT, "act", str(a["pid"]), "toggle-spring", "AXPress"), time.sleep(1.3),
                                                                     perf.sh(perf.VMT, "act", str(a["pid"]), "toggle-spring", "AXPress")])
    run("spring (pressed)", "nsh", "motion", 4, action=lambda a: [perf.sh(perf.VMT, "act", str(a["pid"]), "m-sheet", "AXPress"), time.sleep(1.3),
                                                                    perf.sh(perf.VMT, "act", str(a["pid"]), "m-sheet", "AXPress")], sample_nsh=True)
