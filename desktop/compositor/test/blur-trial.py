#!/usr/bin/env python3
"""What a frame with a blur costs, step by step (T1563).

A small window that draws in every refresh behind one large translucent window
(rouge_material_v1), for some seconds in each of three settings:

  kept    the desktop as it is: a blur is made again when what is behind changed
  every   the kept picture off: every blur made again in every frame drawn
  asks    as `every`, the driver asked for everything anew at each blur, as before T1563
  old     as `asks`, the blur made with the last step it had before T1563 too
  short   as `every`, the blur's picture a quarter of each side (not the approved look)
  none    the material off: the floor to subtract

and one table of what the compositor measured (`card_times`): for each step the
card's time, median/90th/99th of a hundred/largest in ms and the frames it was
read in; the drawing thread's own CPU; the start of a pass to the card's fence
(`whole`); and the pixels each step wrote and read a frame. Each setting is run
twice: once with a query round each step, and once with one query round the whole
pass (`one`), to hold the steps' sum against.

Against a running session (started with --control):

    python3 -I test/blur-trial.py --socket wayland-1 [--seconds 10]

Against a headless compositor of its own, on the machine's card when it has
one, at the screen's rate (`paced`) and as fast as it goes (`fast`, the
check's bench):

    python3 -I test/blur-trial.py --headless [--size 2560x1600@2 ...] [--hz 120] [--seconds 10]

Without --size: the connected screen's own size at 2, if it can be read, then
2560x1600 and 5120x2880 at 2.

It ends what it started, and puts back the settings it changed. It prints no
name of a card or a driver.
"""
import argparse
import glob
import importlib.util
import os
import signal
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("headless_check", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(hc)

STEPS = ("behind", "halve", "double", "last", "picture", "frame")
# Name, materials drawn, blurred in every frame, the old last step, the driver asked anew.
SETTINGS = (("kept", True, False, False, False), ("every", True, True, False, False), ("asks", True, True, False, True), ("old", True, True, True, True), ("short", True, True, False, False), ("none", False, False, False, False))


class Trial:
    def __init__(self, ctl, env, target, headless):
        self.ctl, self.env, self.target, self.headless = ctl, env, target, headless

    def ask(self, **req):
        answer = hc.ask(self.ctl, req, timeout=120)
        if not answer.get("ok"):
            sys.exit(f"the compositor refused {req['cmd']}: {answer.get('error')}")
        return answer

    def windows(self):
        return {w["id"]: w for w in self.ask(cmd="windows")["windows"]}

    def opened(self, before):
        return hc.wait_for(lambda: next((w for i, w in self.windows().items() if i not in before and w["mapped"]), None), 10)

    def open_windows(self):
        """The animated window, then the translucent one over it. What it started."""
        out = self.ask(cmd="info")["output"]
        w, h = (round(v / out["scale"]) for v in out["size"])
        before = set(self.windows())
        behind = subprocess.Popen([os.path.join(self.target, "examples", "test-client"), "96", "96", "d04020", "blur trial", "animate"],
                                  env=self.env, stdout=subprocess.DEVNULL)
        small = self.opened(before)
        before = set(self.windows())
        probe = hc.Probe(self.target, self.env)
        for line in (f"toplevel {w - 40} {h - 80} ccffffff", f"material win rects 0 0 {w - 40} {h - 80} 0", "material win commit"):
            said = probe(line)
            if said.startswith("(") or said.startswith("dead"):
                self.close(behind, probe)
                sys.exit(f"the translucent window: {said}")
        large = self.opened(before)
        if not small or not large:
            self.close(behind, probe)
            sys.exit("a window of the trial did not open")
        inside = all(large[a] <= small[a] and small[a] + small[s] <= large[a] + large[s] for a, s in (("x", "width"), ("y", "height")))
        if not inside:
            print("NOTE the animated window is not wholly behind the translucent one", flush=True)
        return behind, probe

    @staticmethod
    def close(behind, probe):
        probe.close()
        behind.terminate()
        behind.wait()

    def counts(self):
        return hc.frames(self.ctl), self.ask(cmd="material")["stats"]["blurs"]

    def measure(self, mode, seconds, fast):
        """The readings of `seconds` with `mode`, and the frames drawn and blurs made in them."""
        time.sleep(0.5)
        self.ask(cmd="card_times", mode=mode)
        f0, b0 = self.counts()
        if fast:
            end = time.monotonic() + seconds
            while time.monotonic() < end:
                self.ask(cmd="bench", frames=20)
        else:
            time.sleep(seconds)
        f1, b1 = self.counts()
        times = self.ask(cmd="card_times")["times"]
        self.ask(cmd="card_times", mode="off")
        # The bench's frames are not the screen's: counted by what was measured.
        return times, times.get("frames", 0) if fast else f1 - f0, b1 - b0

    def slow(self, seconds):
        """The slow passes, at the screen's pace: a blur each frame, and a blur's calls with next
        to no pixels and no blur, each with a query round every step, one, and none."""
        was_drawn = self.ask(cmd="material")["drawn"]
        behind, probe = self.open_windows()
        try:
            rows = []
            for load, drawn, reblur, calls in (("a blur each frame", True, True, False), ("a blur's calls, no blur", False, False, True)):
                for mode in ("steps", "one", "off"):
                    self.ask(cmd="set_material", on=drawn, reblur=reblur)
                    time.sleep(1.0)
                    self.ask(cmd="card_times", mode=mode, slow=True, calls=calls)
                    time.sleep(seconds)
                    times = self.ask(cmd="card_times")["times"]
                    self.ask(cmd="card_times", mode="off")
                    rows.append((load, mode, times))
            return rows
        finally:
            self.ask(cmd="card_times", mode="off")
            self.ask(cmd="set_material", on=was_drawn, reblur=False)
            self.close(behind, probe)

    def run(self, seconds, fast):
        was_drawn = self.ask(cmd="material")["drawn"]
        behind, probe = self.open_windows()
        try:
            rows = {}
            for name, drawn, reblur, last_step, each_time in SETTINGS:
                self.ask(cmd="set_material", on=drawn, reblur=reblur, last_step=last_step, each_time=each_time, stops_at_two=name == "short")
                time.sleep(1.0)
                steps, frames, blurs = self.measure("steps", seconds, fast)
                one = self.measure("one", seconds, fast)[0]
                rows[name] = (steps, one, frames, blurs)
            return rows
        finally:
            self.ask(cmd="card_times", mode="off")
            self.ask(cmd="set_material", on=was_drawn, reblur=False, last_step=False, each_time=False, stops_at_two=False)
            self.close(behind, probe)


def slow_table(title, rows, most):
    print(f"\n== {title}", flush=True)
    for load, mode, times in rows:
        t = times.get("traces")
        print(f"\n-- {load}; queries: {({'steps': 'round each step', 'one': 'one round the pass', 'off': 'none'})[mode]}")
        if not t or not t["passes"]:
            print("NOTHING WAS TRACED")
            continue
        gaps = sorted(p["gap"] for p in t["slow"] if p["gap"])
        print(f"{t['passes']} passes, {t['over']} slow; passes from one slow one to the next, middle: {gaps[len(gaps) // 2] if gaps else '-'}")
        print(f"a pass, ms med/p90/p99/max: wall {cell(t['wall'])}  processor {cell(t['cpu'])}")
        print("cores it ended on (core: passes): " + ", ".join(f"{k}: {v}" for k, v in sorted(t["cores"].items(), key=lambda kv: int(kv[0]))))
        print("{:<10}{:>32}{:>32}".format("part", "wall med/p90/p99/max", "processor"))
        for name, wall, cpu in zip(t["parts"], t["part_wall"], t["part_cpu"]):
            print("{:<10}{:>32}{:>32}".format(name, cell(wall), cell(cpu)))
        shown = sorted(t["slow"], key=lambda p: -sum(p["wall"]))[:most]
        if shown:
            print(f"the {len(shown)} longest, ms; wall and processor by {'/'.join(t['parts'])}; faults minor+major, switches given+taken")
        for p in sorted(shown, key=lambda p: p["n"]):
            by = lambda v: "/".join(f"{x:.2f}" for x in v)
            print(f"  pass {p['n']:>6} gap {p['gap']:>5} fence {p['whole'] if p['whole'] is not None else '-':>6}  wall {sum(p['wall']):5.2f} = {by(p['wall'])}"
                  f"  cpu {sum(p['cpu']):5.2f} = {by(p['cpu'])}  faults {p['faults'][0]}+{p['faults'][1]} switches {p['switches'][0]}+{p['switches'][1]}"
                  f"  core {p['cores'][0]}>{p['cores'][1]} textures {p['textures']}")


def cell(series):
    return "-" if not series else f"{series['median']:.2f}/{series['p90']:.2f}/{series['p99']:.2f}/{series['max']:.2f} ({series['n']})"


def table(title, rows):
    print(f"\n== {title}", flush=True)
    first = rows["kept"][0]
    if first.get("why"):
        print(f"no card times: {first['why']}")
    else:
        print("card: " + ("a software painter (its times say nothing of a card)" if first["software"] else "a graphics card"))
    line = "{:<14}" + "{:>34}" * len(SETTINGS)
    print(line.format("ms: med/p90/p99/max (n)", *(n for n, *_ in SETTINGS)))
    print(line.format("frames", *(rows[n][2] for n, *_ in SETTINGS)))
    print(line.format("blurs", *(rows[n][3] for n, *_ in SETTINGS)))
    for key, label in (("cpu", "cpu"), ("whole", "whole")):
        print(line.format(label, *(cell(rows[n][0].get(key)) for n, *_ in SETTINGS)))
    for step in STEPS:
        print(line.format(step, *(cell(rows[n][0].get("card", {}).get(step)) for n, *_ in SETTINGS)))
    print(line.format("one", *(cell(rows[n][1].get("card", {}).get("one")) for n, *_ in SETTINGS)))
    for step in STEPS:
        px = [rows[n][0].get("px", {}).get(step) for n, *_ in SETTINGS]
        if any(px):
            print(line.format(f"{step} px w/r", *("-" if not p else f"{p['written']}/{p['read'] or '-'}" for p in px)))
    for name, *_ in SETTINGS:
        steps, one = rows[name][0], rows[name][1]
        whole = (one.get("card", {}).get("one") or {}).get("median")
        parts = [s["median"] for k, s in steps.get("card", {}).items() if s and k != "one"]
        if not whole or not parts:
            continue
        total = sum(parts)
        print(f"{name}: the steps' medians add up to {total:.2f} ms, the one query's median is {whole:.2f} ms")
        if not steps["software"] and abs(total - whole) > 0.1 * whole:
            print(f"{name}: THE SPLIT BETWEEN THE STEPS IS NOT TO BE TRUSTED: they differ from the one query by more than a tenth")
        pass_ms = (steps.get("whole") or {}).get("median")
        if not steps["software"] and pass_ms and total > 1.1 * pass_ms:
            print(f"{name}: THE STEPS ARE NOT TO BE TRUSTED: they add up to more than the whole pass, {pass_ms:.2f} ms")
        for key in ("skipped", "disjoint"):
            if steps.get(key):
                print(f"{name}: {steps[key]} frames {key}")


def own_size():
    """The connected screen's first mode, as the kernel lists it."""
    for status in sorted(glob.glob("/sys/class/drm/card*-*/status")):
        with open(status) as f:
            if f.read().strip() != "connected":
                continue
        with open(os.path.join(os.path.dirname(status), "modes")) as f:
            mode = f.readline().strip()
        if mode:
            return mode + "@2"
    return None


def headless(a):
    sizes = a.size or list(dict.fromkeys(s for s in (own_size(), "2560x1600@2", "5120x2880@2") if s))
    for spec in sizes:
        size, scale = spec.split("@")
        hc.SIZE = tuple(int(v) for v in size.split("x"))
        with tempfile.TemporaryDirectory(prefix="rouge-blur-trial-") as rt:
            env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": str(a.hz)}
            comp, ctl, cenv, log = hc.start(a.renderer, a.target, rt, "blur-trial", env, ("--no-shell-folders", "--scale", scale))
            try:
                t = Trial(ctl, cenv, a.target, True)
                if a.slow:
                    slow_table(f"headless {size} at {scale}, paced at {a.hz} Hz: slow passes", t.slow(a.seconds), a.records)
                    continue
                for pace in ("paced", "fast"):
                    table(f"headless {size} at {scale}, {pace}" + (f" at {a.hz} Hz" if pace == "paced" else ""), t.run(a.seconds, pace == "fast"))
            finally:
                hc.stop(comp, log)


def session(a):
    rt = os.environ["XDG_RUNTIME_DIR"]
    ctl = os.path.join(rt, a.socket + ".control")
    if not os.path.exists(ctl):
        sys.exit("no control socket: the session's compositor runs without --control, or --socket is another")
    t = Trial(ctl, dict(os.environ, WAYLAND_DISPLAY=a.socket), a.target, False)
    out = t.ask(cmd="info")["output"]
    title = f"the session, {out['size'][0]}x{out['size'][1]} at {out['scale']}, {out['refresh_mhz'] / 1000:.0f} Hz"
    if a.slow:
        slow_table(f"{title}: slow passes", t.slow(a.seconds), a.records)
    else:
        table(title, t.run(a.seconds, False))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--headless", action="store_true", help="a compositor of the trial's own, with no screen")
    ap.add_argument("--socket", default=os.environ.get("WAYLAND_DISPLAY"), help="the running session's Wayland socket")
    ap.add_argument("--size", action="append", metavar="WxH@SCALE", help="headless: the screens to try")
    ap.add_argument("--hz", type=int, default=120, help="headless: the paced screen's rate")
    ap.add_argument("--renderer", default="auto", choices=["auto", "gles", "pixman"], help="headless")
    ap.add_argument("--seconds", type=float, default=10.0, help="each measurement's length")
    ap.add_argument("--slow", action="store_true", help="instead: the slow passes, traced by their parts, at the screen's pace")
    ap.add_argument("--records", type=int, default=30, help="with --slow: the most slow passes printed of a run")
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/checked", help="where the compositor is built")
    a = ap.parse_args()
    a.target = os.path.abspath(a.target)
    # Ended from outside, it still puts back what it changed.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    if a.headless:
        headless(a)
    elif a.socket:
        session(a)
    else:
        ap.error("--headless, or --socket (or WAYLAND_DISPLAY) of a running session")


if __name__ == "__main__":
    main()
