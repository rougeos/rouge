#!/usr/bin/env python3
"""Several screens on a card (T985; docs/proposals/several-screens.md), on a virtual card (vkms)
with two and three connectors, made by configfs.

Needs the vkms module with no card of its own (`create_default_dev=0`), a running seatd and
`sudo -n` (the workflow `desktop`'s job sets these up). Two witnesses: what the compositor says
over its control socket, and what the kernel says of its CRTCs (its debug file).

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where no virtual card can
be made. The last line says which.
"""

import argparse
import glob
import importlib.util
import os
import re
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

CONFIG = "/sys/kernel/config/vkms"

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what}", flush=True)
    return ok


def root(*command):
    return subprocess.run(["sudo", "-n", *command], check=True, capture_output=True, text=True).stdout


class Card:
    """A virtual card with `n` connectors, each with a CRTC, a primary plane and an encoder of its
    own, all connected."""

    def __init__(self, n):
        self.dir, self.n = f"{CONFIG}/screens{n}", n
        root("mkdir", self.dir)
        for i in range(n):
            parts = {k: f"{self.dir}/{k}s/{k}{i}" for k in ("crtc", "plane", "encoder", "connector")}
            root("mkdir", *parts.values())
            root("sh", "-c", f"echo 1 >{parts['plane']}/type")
            root("ln", "-s", parts["crtc"], f"{parts['plane']}/possible_crtcs/")
            root("ln", "-s", parts["crtc"], f"{parts['encoder']}/possible_crtcs/")
            root("ln", "-s", parts["encoder"], f"{parts['connector']}/possible_encoders/")
        before = set(glob.glob("/dev/dri/card*"))
        root("sh", "-c", f"echo 1 >{self.dir}/enabled")
        for _ in range(50):
            new = set(glob.glob("/dev/dri/card*")) - before
            if new:
                break
            time.sleep(0.1)
        self.path = new.pop()
        root("chmod", "a+rw", self.path)

    def lit(self):
        """How many of its CRTCs are active with a picture on them, by the kernel."""
        state = root("cat", f"/sys/kernel/debug/dri/{self.path.rsplit('card', 1)[1]}/state")
        active = {m[1] for m in re.finditer(r"crtc\[\d+\]: (\S+)\n(?:\t.*\n)*?\tactive=1", state)}
        shown = {m[1] for m in re.finditer(r"plane\[\d+\]: \S+\n\tcrtc=(\S+)\n\tfb=[1-9]", state)}
        return len(active & shown)

    def remove(self):
        root("sh", "-c", f"echo 0 >{self.dir}/enabled")
        for link in glob.glob(f"{self.dir}/*/*/possible_*/*"):
            if os.path.islink(link):
                root("rm", link)
        root("rmdir", *glob.glob(f"{self.dir}/*s/*[0-9]"), self.dir)


def run(target, renderer, connectors, switch):
    name = f"{renderer}, {connectors} connectors, switch {'on' if switch else 'off'}"
    screens = connectors if switch else 1
    card = Card(connectors)
    rt = tempfile.mkdtemp()
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("ROUGE_COMPOSITOR_SCREENS", None)
    if switch:
        env["ROUGE_COMPOSITOR_SCREENS"] = "all"
    log = open(rt + "/log", "w")
    comp = subprocess.Popen(
        [f"{target}/rouge-compositor", "--renderer", renderer, "--drm-device", card.path, "--socket", "wayland-s",
         "--control", "--start", "open", "--no-shell-folders", "--scale", "1", "--wallpaper", "none"],
        env=env, stdout=log, stderr=log)
    failed = counts["FAIL"]
    try:
        control = rt + "/wayland-s.control"
        assert hc.wait_for(lambda: os.path.exists(control), 20), "no control socket"
        time.sleep(1.5)

        def outputs():
            return hc.ask(control, {"cmd": "scale"})["outputs"]

        def flips():
            return [hc.ask(control, {"cmd": "frames", "output": o["name"]})["frames"] for o in outputs()]

        said = outputs()
        check(len(said) == screens, f"{name}: {screens} screens ({[o['name'] for o in said]})")
        places = [o["at"] for o in said]
        right = [[sum(o["logical"][0] for o in said[:i]), 0] for i in range(len(said))]
        check(places == right, f"{name}: side by side, the main one first ({places})")
        check(card.lit() == screens, f"{name}: the kernel shows a picture on {card.lit()} of {connectors} CRTCs, not on more or less than {screens}")
        first = flips()
        check(all(f["flips"] > 0 for f in first), f"{name}: each screen has shown a frame ({[f['flips'] for f in first]})")
        check(all(first[0]["first_flip_ms"] <= f["first_flip_ms"] for f in first if f["first_flip_ms"] is not None),
              f"{name}: none before the main one ({[f['first_flip_ms'] for f in first]} ms)")
        # A change on one screen is drawn there and its end heard of there.
        for i, output in enumerate(said):
            before = [f["flips"] for f in flips()]
            hc.ask(control, {"cmd": "set_scale", "scale": 2, "output": output["name"]})
            time.sleep(0.5)
            after = [f["flips"] for f in flips()]
            check(after[i] > before[i], f"{name}: a new scale on {output['name']} is shown there ({before} to {after} frames)")
        time.sleep(1.2)  # past the watchdog of a frame in flight
        text = open(rt + "/log", errors="replace").read()
        check("page flip lost" not in text and comp.poll() is None, f"{name}: no frame was lost, and it runs")
    except Exception as e:
        check(False, f"{name}: {type(e).__name__}: {e}")
    finally:
        comp.terminate()
        try:
            comp.wait(15)
        except subprocess.TimeoutExpired:
            comp.kill()
            comp.wait()
        card.remove()
        if counts["FAIL"] > failed:
            for line in open(rt + "/log", errors="replace").read().splitlines()[-20:]:
                print("   log:", re.sub(r"\x1b\[[0-9;]*m", "", line)[:300])


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    target = os.path.abspath(args.parse_args().target)
    if subprocess.run(["sudo", "-n", "test", "-d", CONFIG]).returncode != 0:
        print("UNJUDGED screens: no virtual card can be made here, nothing was checked")
        return 0
    for renderer in ("pixman", "gles"):
        for connectors, switch in ((2, False), (1, True), (2, True), (3, True)):
            run(target, renderer, connectors, switch)
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} screens: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


sys.exit(main())
