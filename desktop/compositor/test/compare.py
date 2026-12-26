#!/usr/bin/env python3
"""A trial (T985): the time of a pass with one screen on a virtual card, before and after, by turns."""

import importlib.util, os, statistics, subprocess, sys, tempfile, time

spec = importlib.util.spec_from_file_location("hc", os.path.join("desktop/compositor/test", "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

card, probe = sys.argv[1], os.path.abspath(sys.argv[2])
WAYS = [("before", "/tmp/old", {}), ("after, switch off", "/tmp/new", {}), ("after, switch on", "/tmp/new", {"ROUGE_COMPOSITOR_SCREENS": "all"})]
got = {name: [] for name, _, _ in WAYS}
for turn in range(10):
    for name, binary, extra in WAYS:
        rt = tempfile.mkdtemp()
        env = dict(os.environ, XDG_RUNTIME_DIR=rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1", ROUGE_SCANOUT_CHECK_CARD_NODE="1", **extra)
        env.pop("WAYLAND_DISPLAY", None)
        log = open(rt + "/log", "w")
        comp = subprocess.Popen([binary, "--renderer", "gles", "--drm-device", card, "--socket", "wayland-s", "--control",
                                 "--start", "open", "--no-shell-folders", "--scale", "1", "--wallpaper", "none"], env=env, stdout=log, stderr=log)
        control = rt + "/wayland-s.control"
        assert hc.wait_for(lambda: os.path.exists(control), 20), open(rt + "/log").read()[-2000:]
        app = subprocess.Popen([probe, card, "1000000"], env=dict(env, WAYLAND_DISPLAY="wayland-s"), stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
        time.sleep(3)
        frames = hc.ask(control, {"cmd": "frames"})["frames"]
        took = [us for _, us in frames["recent"]]
        app.kill(); app.wait(); comp.terminate(); comp.wait(15)
        got[name].append((statistics.median(took), frames["drawn"]))
for name, rounds in got.items():
    medians = [m for m, _ in rounds]
    print(f"COMPARE {name}: median pass {statistics.median(medians):.0f} us over {len(medians)} rounds ({min(medians):.0f} to {max(medians):.0f}); frames drawn {min(d for _, d in rounds)} to {max(d for _, d in rounds)}")
