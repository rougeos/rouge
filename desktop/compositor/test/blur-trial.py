#!/usr/bin/env python3
"""What a frame with a blur costs, step by step (T1563).

A small window that draws in every refresh behind one large translucent window
(rouge_material_v1), for some seconds in each of three settings:

  kept    the desktop as it is: a blur is made again when what is behind changed
  every   the kept picture off: every blur made again in every frame drawn
  half    as `every`, the blur's picture half of each side, not a quarter
  old     as `every`, the blur made with the last step it had before T1563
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

Two and three blurred windows side by side (T1587), by the sizes of what each
blur reads, every blur made in every frame, the wallpaper on, each set of
windows forwards then backwards:

    python3 -I test/blur-trial.py --sizes [--size 2560x1600@2 ...] [--seconds 10]

Besides the steps it prints the pictures made anew a frame: those the passes
work in, and those a blur's result is written into.

And a trial (T1590) of several blurs sharing their steps, against each with its
own, and against one blur of the same area; one, two, three and five windows,
of one size and of unlike sizes, and the pictures compared:

    python3 -I test/blur-trial.py --share [--size 2560x1600@2 ...] [--seconds 3]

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
# Name, materials drawn, blurred in every frame, the old last step, the picture at the second level.
SETTINGS = (("kept", True, False, False, True), ("every", True, True, False, True), ("half", True, True, False, False), ("old", True, True, True, True), ("none", False, False, False, True))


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
            for name, drawn, reblur, last_step, stops_at_two in SETTINGS:
                self.ask(cmd="set_material", on=drawn, reblur=reblur, last_step=last_step, stops_at_two=stops_at_two)
                time.sleep(1.0)
                steps, frames, blurs = self.measure("steps", seconds, fast)
                one = self.measure("one", seconds, fast)[0]
                rows[name] = (steps, one, frames, blurs)
            return rows
        finally:
            self.ask(cmd="card_times", mode="off")
            self.ask(cmd="set_material", on=was_drawn, reblur=False, last_step=False, stops_at_two=True)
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


# The windows of `--sizes`, by the sizes of what their blurs read: (name, widths). A width is in
# units of 64 pixels of what a blur reads; `one` has half the pixels of each other scene.
SCENES = (("one", (20,)), ("two same", (20, 20)), ("two different", (16, 24)), ("three different", (10, 13, 17)))
# The windows of `--share`: the unlike ones have the area of the equal ones of their count.
# A scene's heights, where they are not all the same, are what leaves the shared picture partly empty.
SHARED_SCENES = (("one", (14,), None), ("two equal", (14, 14), None), ("two unlike", (10, 18), None), ("three equal", (12, 12, 12), None),
                 ("three unlike", (8, 12, 16), None), ("three of unlike heights", (12, 12, 12), (14, 10, 12)),
                 ("five equal", (8, 8, 8, 8, 8), None), ("five unlike", (7, 7, 8, 9, 9), None))
# A unit of height, the same in every scene.
HEIGHT_UNITS = 14


class Sizes(Trial):
    def move(self, w, x, y):
        """`w` dragged by its middle to (x, y), with Super and Ctrl, from anywhere in it."""
        at = (w["x"] + w["width"] // 2, w["y"] + w["height"] // 2)
        for code in (125, 29):
            self.ask(cmd="test_key", code=code, state="press")
        self.ask(cmd="test_drag", x=at[0], y=at[1], to_x=at[0] + x - w["x"], to_y=at[1] + y - w["y"])
        for code in (29, 125):
            self.ask(cmd="test_key", code=code, state="release")

    def scene(self, widths, animate=True, at=None, heights=None):
        """A moving window behind each of the windows with a material, which lie side by side
        at scale 2, each as wide as `widths` says. What to close, and what the compositor should
        then say each blur reads."""
        out = self.ask(cmd="info")["output"]
        if out["scale"] != 2:
            sys.exit("--sizes: the screen's scale has to be 2")
        # A screen as wide as 5120 takes windows of twice the units.
        times = 2 if out["size"][0] >= 5120 else 1
        # What a blur reads is its window and 180 pixels (the blur's reach at 2) on every side,
        # out to a grid of 64: with these places and sizes it is exactly the units times 64.
        side = lambda units: 32 * units * times - 180
        heights = heights or [HEIGHT_UNITS] * len(widths)
        y, x, places = 90, 90, []
        for units, high in zip(widths, heights):
            places.append((x, y, side(units), side(high)))
            x = 90 + -(-(x + side(units) + 90 - 90) // 32) * 32
        if at:
            places = [(x, y, w, h) for (x, y), (_, _, w, h) in zip(at, places)]
        elif places[-1][0] + places[-1][2] > out["size"][0] // 2 - 90:
            sys.exit(f"--sizes: the screen is too small for the windows: {places}")
        self.ask(cmd="set_alignment", hold=0)
        behind, probes, moving, shown = [], [], [], []
        close = lambda: self.close_all(behind, probes)
        try:
            for i, (x, y, w, h) in enumerate(places):
                before = set(self.windows())
                # Still ones are each of a color of their own, to show a neighbor's pixels.
                color = "d04020" if animate else ("d04020", "20c040", "2040d0", "e0d020", "20d0d0")[i % 5]
                behind.append(subprocess.Popen([os.path.join(self.target, "examples", "test-client"), "96", "96", color, "blur trial", *(["animate"] if animate else [])],
                                               env=self.env, stdout=subprocess.DEVNULL))
                small = self.opened(before) or sys.exit("a moving window did not open")
                spot = (max(x + (w - 96) // 2, 0), y + (h - 96) // 2)
                self.move(small, *spot)
                moving.append((small["id"], spot))
            for x, y, w, h in places:
                before = set(self.windows())
                probes.append(hc.Probe(self.target, self.env))
                for line in (f"toplevel {w} {h} ccffffff", f"material win rects 0 0 {w} {h} 0", "material win commit"):
                    said = probes[-1](line)
                    if said.startswith("(") or said.startswith("dead"):
                        sys.exit(f"a translucent window: {said}")
                large = self.opened(before) or sys.exit("a translucent window did not open")
                self.move(large, x, y)
                shown.append((large["id"], (x, y)))
            # As asked, and in the order meant: every one, after the last was moved.
            now = self.windows()
            order = list(now)
            wrong = [(i, at, (now[i]["x"], now[i]["y"])) for i, at in moving + shown if (now[i]["x"], now[i]["y"]) != at]
            wrong += [(i, "under its window") for (i, _), (j, _) in zip(moving, shown) if order.index(i) > order.index(j)]
            wrong += [(i, "size") for (i, _), (_, _, w, h) in zip(shown, places) if (now[i]["width"], now[i]["height"]) != (w, h)]
            if wrong:
                sys.exit(f"--sizes: the windows are not as meant: {wrong}")
        except BaseException:
            close()
            raise
        # At the screen's edges a blur reads less, and what it reads is not asserted.
        return close, None if at else sorted([64 * units * times, 64 * high * times] for units, high in zip(widths, heights))

    def close_all(self, behind, probes):
        for probe in probes:
            probe.close()
        for one in behind:
            one.terminate()
            one.wait()
        hc.wait_for(lambda: not self.windows(), 10) or sys.exit("a window of the trial stayed")

    def read(self, widths, seconds, share="off", with_one=True, heights=None):
        """The steps' readings of one scene, one query round the pass, and the frames, blurs and
        pictures made while the steps were read."""
        close, want = self.scene(widths, heights=heights)
        try:
            self.ask(cmd="set_material", on=True, reblur=True, **({} if share == "off" else {"share": share}))
            time.sleep(1.0)
            stats = self.ask(cmd="material")["stats"]
            if sorted(stats["regions"]) != want or stats["admitted"] != len(widths):
                sys.exit(f"--sizes: the blurs read {stats['regions']}, meant {want} ({stats['admitted']} admitted)")
            if share != "off" and stats["shared"][0] != len(widths):
                sys.exit(f"--share: {stats['shared'][0]} blurs shared their steps, meant {len(widths)}")
            self.ask(cmd="card_times", mode="steps")
            f0, s0 = hc.frames(self.ctl), self.ask(cmd="material")["stats"]
            time.sleep(seconds)
            f1, s1 = hc.frames(self.ctl), self.ask(cmd="material")["stats"]
            times = self.ask(cmd="card_times")["times"]
            one = self.measure("one", seconds, False)[0] if with_one else {}
            counts = {k: s1[k] - s0[k] for k in ("blurs", "working_made", "out_made")}
            filled = s1.get("shared", [0, 0, 0])
            return {"times": times, "one": one, "frames": f1 - f0, "regions": want, "filled": filled, **counts}
        finally:
            self.ask(cmd="card_times", mode="off")
            self.ask(cmd="set_material", on=True, reblur=False, **({} if share == "off" else {"share": "off"}))
            close()

    def pictures(self, widths, at=None, heights=None):
        """The screen with still windows, drawn each way, against each blur with its own steps:
        for each way the pixels that differ and the largest difference of a channel."""
        close = self.scene(widths, False, at, heights)[0]
        try:
            shots = {}
            for way in ("off", "clamp", "borders"):
                self.ask(cmd="set_material", on=True, reblur=True, share=way)
                self.ask(cmd="bench", frames=3)
                time.sleep(0.3)
                if way != "off" and self.ask(cmd="material")["stats"]["shared"][0] != len(widths):
                    sys.exit(f"--share: the blurs did not share their steps: {self.ask(cmd='material')['stats']}")
                shots[way] = hc.png_rgba(self.ask(cmd="picture")["png"])[2]
            said = []
            for way in ("clamp", "borders"):
                differ, most = 0, 0
                for a, b in zip(shots["off"], shots[way]):
                    if a != b:
                        for i in range(0, len(a), 4):
                            d = max(abs(a[i + c] - b[i + c]) for c in range(3))
                            differ += d > 0
                            most = max(most, d)
                said.append(f"{way}: {differ} pixels differ, by at most {most}")
            return "; ".join(said)
        finally:
            self.ask(cmd="set_material", on=True, reblur=False, share="off")
            close()

    def share(self, seconds):
        print("-- the pictures, shared against each its own", flush=True)
        for name, widths, heights in SHARED_SCENES:
            print(f"{name}: {self.pictures(widths, heights=heights)}", flush=True)
        out = self.ask(cmd="info")["output"]
        w, h = (v // 2 for v in out["size"])
        side = 32 * (2 if out["size"][0] >= 5120 else 1) * 14 - 180
        corners = [(0, 90), (w - side, h - side)]
        print(f"two at the screen's edges: {self.pictures((14, 14), corners)}", flush=True)
        for way, order in (("forwards", 1), ("backwards", -1)):
            for name, widths, heights in SHARED_SCENES[::order]:
                runs = [("each its own", widths, heights, "off"), ("shared, held", widths, heights, "clamp"), ("shared, borders", widths, heights, "borders")]
                if len(widths) > 1:
                    # One window of the area of them all, as high as the middle one of them.
                    high = sorted(heights)[len(heights) // 2] if heights else HEIGHT_UNITS
                    wide = sum(w * h for w, h in zip(widths, heights or [HEIGHT_UNITS] * len(widths))) // high
                    runs.append(("one of the area", (wide,), (high,), "off"))
                rows = [(label, self.read(what, seconds, share, False, tall)) for label, what, tall, share in runs[::order]]
                sizes_table(f"{way}: {name}", rows)

    def sizes(self, seconds):
        for way, scenes in (("forwards", SCENES), ("backwards", SCENES[::-1])):
            rows = [(name, self.read(widths, seconds)) for name, widths in scenes]
            sizes_table(way, rows)


def sizes_table(title, rows):
    line = "{:<16}" + "{:>32}" * len(rows)
    print(f"-- {title}; ms: med/p90/p99/max (n), no p99 under 300 frames", flush=True)
    first = rows[0][1]["times"]
    if not first.get("why"):
        print("card: " + ("a software painter (its times say nothing of a card)" if first["software"] else "a graphics card"))
    print(line.format("", *(name for name, _ in rows)))
    print(line.format("reads, px", *(" ".join(f"{w}x{h}" for w, h in r["regions"]) for _, r in rows)))
    print(line.format("reads, Mpx sum", *(f"{sum(w * h for w, h in r['regions']) / 1e6:.3f}" for _, r in rows)))
    for label, key in (("frames", "frames"), ("blurs", "blurs")):
        print(line.format(label, *(r[key] for _, r in rows)))
    for label, key in (("work made/frame", "working_made"), ("out made/frame", "out_made")):
        print(line.format(label, *(f"{r[key] / max(r['frames'], 1):.2f}" for _, r in rows)))
    if any(r.get("filled", [0])[0] for _, r in rows):
        print(line.format("shared pictures", *("-" if not r["filled"][2] else f"{r['filled'][2] / 1e6:.3f} Mpx, {100 * r['filled'][1] / r['filled'][2]:.0f}% filled" for _, r in rows)))

    def ms(series):
        said = cell(series)
        if series and series["n"] < 300:
            said = f"{series['median']:.2f}/{series['p90']:.2f}/-/{series['max']:.2f} ({series['n']})"
        return said

    for key in ("cpu", "whole"):
        print(line.format(key, *(ms(r["times"].get(key)) for _, r in rows)))
    for step in STEPS:
        print(line.format(step, *(ms(r["times"].get("card", {}).get(step)) for _, r in rows)))
    print(line.format("one", *(ms(r["one"].get("card", {}).get("one")) for _, r in rows)))
    for step in STEPS:
        px = [r["times"].get("px", {}).get(step) for _, r in rows]
        if any(px):
            print(line.format(f"{step} px w/r", *("-" if not p else f"{p['written']}/{p['read'] or '-'}" for p in px)))
    for name, r in rows:
        for key in ("why", "skipped", "disjoint"):
            if r["times"].get(key):
                print(f"{name}: {key} {r['times'][key]}")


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
    own = () if a.sizes or a.share else (own_size(),)
    sizes = a.size or list(dict.fromkeys(s for s in (*own, "2560x1600@2", "5120x2880@2") if s))
    for spec in sizes:
        size, scale = spec.split("@")
        hc.SIZE = tuple(int(v) for v in size.split("x"))
        with tempfile.TemporaryDirectory(prefix="rouge-blur-trial-") as rt:
            env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": str(a.hz)}
            comp, ctl, cenv, log = hc.start(a.renderer, a.target, rt, "blur-trial", env, ("--no-shell-folders", "--scale", scale), plain=not (a.sizes or a.share))
            try:
                if a.share:
                    print(f"\n== headless {size} at {scale}, paced at {a.hz} Hz, wallpaper on: shared steps", flush=True)
                    Sizes(ctl, cenv, a.target, True).share(a.seconds)
                    continue
                if a.sizes:
                    print(f"\n== headless {size} at {scale}, paced at {a.hz} Hz, wallpaper on: by size", flush=True)
                    Sizes(ctl, cenv, a.target, True).sizes(a.seconds)
                    continue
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
    ap.add_argument("--sizes", action="store_true", help="headless, instead: several blurred windows by the sizes of what they read")
    ap.add_argument("--share", action="store_true", help="headless, instead: several blurs sharing their steps (T1590)")
    ap.add_argument("--slow", action="store_true", help="instead: the slow passes, traced by their parts, at the screen's pace")
    ap.add_argument("--records", type=int, default=30, help="with --slow: the most slow passes printed of a run")
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/checked", help="where the compositor is built")
    a = ap.parse_args()
    a.target = os.path.abspath(a.target)
    # Ended from outside, it still puts back what it changed.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    if (a.sizes or a.share) and not a.headless:
        ap.error("--sizes and --share move windows: --headless")
    if a.headless:
        headless(a)
    elif a.socket:
        session(a)
    else:
        ap.error("--headless, or --socket (or WAYLAND_DISPLAY) of a running session")


if __name__ == "__main__":
    main()
