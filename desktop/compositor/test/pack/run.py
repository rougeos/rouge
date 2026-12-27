#!/usr/bin/env python3
"""The speed trial of the desktop's drawing on a real machine (README.md). Headless compositors of
its own, drawing with this machine's card; no screen, session or setting is touched.

    python3 -I run.py [--seconds 8] [--windows card|shm] [--only TEXT]
    python3 -I run.py --sharing        the blurs' shared steps against each blur on its own
    python3 -I run.py --row            a row of desktops at rest, half way and moving, against one desktop

Everything goes to out/ beside the pack: report.txt (also printed), all.json and the pictures.
"""
import argparse
import contextlib
import glob
import importlib.util
import json
import os
import platform
import signal
import socket
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
PACK = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
_spec = importlib.util.spec_from_file_location("headless_check", os.path.join(HERE, "..", "headless-check.py"))
hc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(hc)

OUT = os.path.join(PACK, "out")
TARGET = os.path.join(PACK, "compositor", "target")
COLORS = ("2e5a88", "88502e", "3a7a3a", "7a3a7a", "7a7a3a", "3a7a7a")
SMALL, LARGE = (2560, 1600), (5120, 2880)
# Name: windows that draw every picture, windows that never change, blur (the dock has our
# material), the screen's pixels.
SCENES = [(f"{n}w-{b}blur-{size[0]}", n, 0, b, size) for size in (SMALL, LARGE) for b in (0, 1) for n in (1, 3, 6)]
STILL = ("still-window-2560", 1, 1, 1, SMALL)
REST = ("at-rest-2560", 0, 3, 1, SMALL)
FENCES = ("6w-1blur-2560", 6, 0, 1, SMALL)
# `--sharing`: one window that draws every picture, and this many translucent blurred strips over
# it, side by side.
SHARING = [(f"sharing-{n}blur-{size[0]}", 1, 0, 0, size, n) for size in (SMALL, LARGE) for n in (1, 3, 8)]
# `--row`: windows on each of two desktops that draw every picture, and that never change; the row
# rests, is held half way, and goes from one to the other by the keys.
ROW = [(f"row-{n}w-{still}still-{size[0]}", n, still, 1, size) for size in (SMALL, LARGE) for n, still in ((1, 2), (3, 0))]
# In seconds: how often the row is sent on, how long it moves at most (compositor/src/row.rs), and how
# long the card's timer runs for each turn.
ROW_EVERY, ROW_TAKES, ROW_TIMED = 0.8, 0.45, 3
TICKS = os.sysconf("SC_CLK_TCK")
REPORT = []


def say(line=""):
    print(line, flush=True)
    REPORT.append(line)


def said(answer, what):
    if not answer.startswith(("ok", "configured")):
        raise RuntimeError(f"{what}: {answer!r}")


def asked(ctl, **req):
    r = hc.ask(ctl, req, timeout=30)
    if not r.get("ok"):
        raise RuntimeError(f"{req['cmd']}: {r.get('error')}")
    return r


def cpu_s(pid):
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / TICKS


class Clocks:
    """The card's and the processors' speeds, where they are read without root: a sample every
    10 ms, in MHz."""

    FILES = {
        "card": (("/sys/class/drm/card*/gt_act_freq_mhz", 1), ("/sys/class/drm/card*/device/tile*/gt*/freq0/act_freq", 1),
                 ("/sys/class/drm/card*/device/hwmon/hwmon*/freq1_input", 1e-6), ("/sys/class/devfreq/*/cur_freq", 1e-6)),
        "cpu": (("/sys/devices/system/cpu/cpu[0-9]*/cpufreq/scaling_cur_freq", 1e-3),),
    }

    def __init__(self):
        self.files = {what: [(p, k) for pattern, k in patterns for p in sorted(glob.glob(pattern))] for what, patterns in self.FILES.items()}
        self.samples, self.stop = [], threading.Event()
        self.thread = threading.Thread(target=self.read, daemon=True)

    def read(self):
        while not self.stop.wait(0.01):
            now = {}
            for what, files in self.files.items():
                values = []
                for path, k in files:
                    try:
                        with open(path) as f:
                            values.append(float(f.read()) * k)
                    except (OSError, ValueError):
                        pass
                if values:
                    now[what] = max(values)
            self.samples.append((time.monotonic() * 1000, now))

    def between(self, what, a, b):
        got = [s[what] for t, s in self.samples if a <= t <= b and what in s]
        return f"{min(got):.0f}-{max(got):.0f} MHz" if got else "not told"


def layer(shell, name, w, h, color, place, material):
    said(shell(f"layer {name} top {w} {h} {color} {place} keyboard=none"), name)
    if material:
        said(shell(f"material layer:{name} rects 0 0 {w} {h} 0"), f"{name}'s material")
        said(shell(f"material layer:{name} commit"), f"{name}'s material")


class Desktop:
    """One compositor with a scene's bar, dock and windows. The first `still` windows drew once."""

    def __init__(self, scene, kind, fences=True):
        _, self.drawing, still, blur, size = scene[:5]
        self.kind = kind
        hc.SIZE = size
        points = (size[0] // 2, size[1] // 2)
        self.tmp = tempfile.TemporaryDirectory(prefix="rouge-pack-")
        rt = self.rt = self.tmp.name
        path = os.path.join(rt, "shell.sock")
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(4)
        probe = os.path.join(TARGET, "examples", "probe-client")
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": "120",
               "ROUGE_COMPOSITOR_LOG": "warn,smithay::backend::renderer::gles=info"}
        if fences:
            env["ROUGE_COMPOSITOR_TEST_FENCES"] = "1"
        env["ROUGE_STAMPS"] = "1"
        self.apps, self.logs, self.told = [], [], ""
        self.comp, self.ctl, cenv, self.log = hc.start("gles", TARGET, rt, "wayland-pack", env,
                                                       ("--no-shell-folders", "--scale", "2", "--shell", f"{probe} --connect {path}"))
        try:
            shell = self.shell = hc.ShellProbe(self.listener)
            layer(shell, "bar", points[0], 28, "cc222222", "anchor=tlr exclusive=28", False)
            layer(shell, "dock", points[0] // 2, 64, "cc333333", "anchor=b margin=8", blur)
            self.open(TARGET, cenv, still)
        except BaseException:
            self.close()
            raise

    def open(self, target, cenv, still):
        """The scene's windows, on the desktop in sight: `still` that draw once, then those that go on."""
        self.cenv, first = cenv, len(self.apps)
        points = (hc.SIZE[0] // 2, hc.SIZE[1] // 2)
        w, h = points[0] * 25 // 32, points[1] * 7 // 8
        for k in range(first, first + still + self.drawing):
            before = {x["id"] for x in asked(self.ctl, cmd="windows")["windows"]}
            app = hc.Probe(target, cenv)
            self.apps.append(app)
            self.logs.append(os.path.join(self.rt, f"app{k}.log"))
            said(app(f"toplevel {w} {h} {COLORS[k % len(COLORS)]}"), "a window")
            app("shape radius 18")
            app("shape commit")
            if not hc.wait_for(lambda: [x for x in asked(self.ctl, cmd="windows")["windows"] if x["id"] not in before and x["mapped"]], 10):
                raise RuntimeError("a window did not open")
            if self.kind == "card":
                answer = app("card")
                if not answer.startswith("ok"):
                    raise RuntimeError(f"THE CARD'S WAY COULD NOT BE HAD: {answer}")
                self.told = answer[3:]
                if k < first + still:
                    answer = app(f"draws 1 {self.logs[k]}")
                    said(answer, "THE CARD'S WAY COULD NOT BE HAD")
                    self.told += f"; window buffers {answer.split()[1]} at {' '.join(answer.split()[2:4])}"
        for k in range(first + still, first + still + self.drawing):
            self.apps[k].p.stdin.write(f"draws 1000000 {self.logs[k]}\n" if self.kind == "card" else "damages 1 8192 32 1000000\n")
            self.apps[k].p.stdin.flush()
        time.sleep(1.5)
        for k in range(first + still, first + still + self.drawing):
            if self.apps[k].p.poll() is not None or (self.kind == "card" and not os.path.exists(self.logs[k])):
                raise RuntimeError("THE CARD'S WAY COULD NOT BE HAD: a window drew nothing (see the errors above)")

    def key(self, code):
        """With Super and Control."""
        for k, state in ((29, "press"), (125, "press"), (code, None), (125, "release"), (29, "release")):
            asked(self.ctl, cmd="test_key", code=k, **({"state": state} if state else {}))

    def blurred(self, count):
        """`count` translucent blurred strips over the first window, four to a row. None reads
        another: a blur reads 180 pixels past its strip, out to a grid of 64, and they are 260
        apart."""
        window = asked(self.ctl, cmd="windows")["windows"][0]
        points = (hc.SIZE[0] // 2, hc.SIZE[1] // 2)
        width, height = points[0] * 25 // 32, points[1] * 7 // 8
        w, h, gap = (width - 400) // 4, (height - 140) // 2, 130
        for i in range(count):
            left, top = window["x"] + i % 4 * (w + gap), window["y"] + i // 4 * (h + gap)
            # The margin is counted from under the bar (28 points).
            layer(self.shell, f"blurred{i}", w, h, "10ffffff", f"anchor=tl margin={top - 28},0,0,{left}", True)

    def once(self, k):
        """Window `k` draws one picture more."""
        said(self.apps[k](f"draws 1 {self.logs[k]}" if self.kind == "card" else "damages 1 8192 32 1"), "a wake")

    def commits(self, offset):
        """(ms on the compositor's clock, card ms or None) of every app's picture on the card."""
        got = []
        for path in self.logs:
            if os.path.exists(path):
                with open(path) as f:
                    for line in f:
                        parts = line.split()
                        if len(parts) == 2:
                            got.append((int(parts[0]) / 1e6 - offset, None if parts[1] == "-1" else int(parts[1]) / 1e6))
        return sorted(got)

    def layouts(self):
        """What the windows' buffers are, as each client said it."""
        got = set()
        for path in self.logs:
            if os.path.exists(path):
                with open(path) as f:
                    got.update(line.strip() for line in f if line.startswith("buffers "))
        return "; ".join(sorted(got)) or ("shared memory" if self.kind == "shm" else "none made")

    def close(self):
        # One that is on its way out is waited for, so that how it ended is told: it takes its
        # control socket away first, and its memory may then be a while in being written out.
        try:
            self.comp.wait(0.2)
        except subprocess.TimeoutExpired:
            if not os.path.exists(self.ctl):
                with contextlib.suppress(subprocess.TimeoutExpired):
                    self.comp.wait(30)
        ended = self.comp.poll()
        had = f"{len(self.logs)} windows, {self.layouts()}"
        for app in self.apps:
            app.p.kill()
            app.close()
        hc.stop(self.comp, self.log)
        self.listener.close()
        with open(os.path.join(self.rt, "wayland-pack.log")) as f:
            log = f.read().splitlines()
        Desktop.renderer = next((line[line.find("GL Renderer"):].strip() for line in log if "GL Renderer" in line), "not told")
        Desktop.last_said = log[-12:]
        if ended is not None:
            how = signal.Signals(-ended).name if ended < 0 else f"status {ended}"
            Desktop.last_said.append(f"THE COMPOSITOR HAD ENDED BY ITSELF, with {how}; it had {had}")
        self.tmp.cleanup()


def watch(d, seconds, each=None):
    """Every pass of `seconds`: from the compositor's own log of the last 64, and what it says of
    when the card was done. `each`: done at every look at it, five times a second."""
    first = asked(d.ctl, cmd="frames")
    offset = time.monotonic() * 1000 - first["uptime_ms"]
    f = first["frames"]
    last = max((t for t, _ in f["recent"]), default=0)
    last_whole = max((t for t, _ in f["whole"]), default=0)
    passes, whole, unread = {}, {}, 0
    cpu, end = cpu_s(d.comp.pid), time.monotonic() + seconds
    while time.monotonic() < end:
        time.sleep(0.2)
        if each:
            each()
        f = asked(d.ctl, cmd="frames")["frames"]
        fresh = [(t, us) for t, us in f["recent"] if t > last]
        # All 64 new: some may have gone unread between.
        unread += len(fresh) == 64
        passes.update(fresh)
        last = max([last] + [t for t, _ in fresh])
        whole.update((t, us) for t, us in f["whole"] if t > last_whole)
        last_whole = max([last_whole] + list(whole))
    cpu = cpu_s(d.comp.pid) - cpu
    # Each pass by its start; the card's "done" is told with the same start, a little later.
    by_start = {t - us / 1000: us / 1000 for t, us in passes.items()}
    done = sorted((t - us / 1000, us / 1000) for t, us in whole.items())
    out = []
    for start, ms in sorted(by_start.items()):
        near = min(done, key=lambda x: abs(x[0] - start), default=None)
        out.append({"start": start, "ms": ms, "whole": near[1] if near and abs(near[0] - start) < 1.0 else None})
    return {"passes": out, "cpu_ms": cpu * 1000, "unread": unread, "offset": offset, "seconds": seconds}


def timed(scene, kind, seconds, clocks, fences=True, picture=None):
    d = Desktop(scene, kind, fences)
    try:
        run = watch(d, seconds)
        if picture:
            with open(picture, "wb") as f:
                f.write(hc.ask(d.ctl, {"cmd": "picture"}, timeout=60)["png"])
        run["commits"] = d.commits(run["offset"])
        run["told"] = f"{d.told}; {d.layouts()}"
    finally:
        d.close()
    if len(run["passes"]) < 20:
        raise RuntimeError(f"only {len(run['passes'])} passes: not measured")
    run["long"] = long_pictures(run, clocks)
    return run


def long_pictures(run, clocks):
    """Each picture over twice the middle one, in the pass or to the card's fence, and what it was
    doing."""
    passes = run["passes"]
    middle = {k: statistics.median([p[k] for p in passes if p[k] is not None] or [0]) for k in ("ms", "whole")}
    found = []
    for i, p in enumerate(passes[1:], 1):
        if not any(p[k] is not None and middle[k] and p[k] > 2 * middle[k] for k in middle):
            continue
        before = passes[i - 1]
        took = [c for t, c in run["commits"] if before["start"] < t <= p["start"]]
        cards = [c for c in took if c is not None]
        a, b = before["start"] + run["offset"], p["start"] + run["offset"] + max(p["ms"], p["whole"] or 0)
        found.append({
            "at_s": (p["start"] - passes[0]["start"]) / 1000, "ms": p["ms"], "whole": p["whole"],
            "since_ms": p["start"] - before["start"], "commits": len(took), "app_card_ms": max(cards, default=None),
            "card_mhz": clocks.between("card", a, b), "cpu_mhz": clocks.between("cpu", a, b),
        })
    return found


def four(values):
    """The 50th, 95th and 99th of 100 and the longest."""
    v = sorted(x for x in values if x is not None)
    if not v:
        return "not told"
    return "  ".join(f"{v[min(len(v) - 1, len(v) * p // 100)]:6.2f}" for p in (50, 95, 99)) + f"  {v[-1]:6.2f}"


def report(runs, card):
    passes = [p for r in runs for p in r["passes"]]
    seconds = sum(r["seconds"] for r in runs)
    say(f"  ms, the 50th, 95th, 99th of 100 and the longest; {len(passes)} passes, {len(passes) / seconds:.0f} a second"
        + ("  (some passes unread)" if any(r["unread"] for r in runs) else ""))
    say(f"    the pass, the compositor's own  {four(p['ms'] for p in passes)}")
    say(f"    to the card's fence             {four(p['whole'] for p in passes)}")
    if card["card"]:
        c = card["card"]
        say(f"    the desktop's work on the card  {c['median']:6.2f}  {c['p95']:6.2f}  {c['p99']:6.2f}  {c['max']:6.2f}")
    else:
        say(f"    the desktop's work on the card  not told ({card['why']})")
    apps = [c for r in runs for _, c in r["commits"] if c is not None]
    say(f"    an app's picture on the card    {four(apps)}")
    say(f"    CPU ms a pass {sum(r['cpu_ms'] for r in runs) / len(passes):.2f}")
    found = [x for r in runs for x in r["long"]]
    say(f"    pictures over twice the middle one: {len(found)}")
    for run, x in [(n, x) for n, r in enumerate(runs, 1) for x in r["long"][:4]]:
        whole = "-" if x["whole"] is None else f"{x['whole']:.2f}"
        app = "-" if x["app_card_ms"] is None else f"{x['app_card_ms']:.2f}"
        say(f"      run {run}, at {x['at_s']:5.2f} s: pass {x['ms']:.2f}, to the fence {whole}, {x['since_ms']:.1f} after the pass before, "
            f"{x['commits']} app pictures (slowest on the card {app}), card {x['card_mhz']}, CPU {x['cpu_mhz']}")


def scene_run(scene, kind, seconds, clocks):
    name = scene[0]
    runs = [timed(scene, kind, seconds, clocks, picture=os.path.join(OUT, f"{name}.png") if i else None) for i in range(2)]
    d = Desktop(scene, kind)
    try:
        # A run of its own: the card's timer adds hand-overs, so no pass of it is counted above.
        asked(d.ctl, cmd="card_times", mode="one")
        time.sleep(4)
        times = asked(d.ctl, cmd="card_times")["times"]
    finally:
        d.close()
    card = {"card": times["card"]["one"], "why": times["why"]}
    say(f"\n== {name}")
    report(runs, card)
    return {"scene": name, "runs": runs, "card": card}


def sharing(scene, kind, seconds, clocks):
    """The blurs' steps shared, as the desktop does it, against each blur on its own (the control
    socket's set_material alone): by turns, alone, shared, shared, alone."""
    count = scene[5]
    say(f"\n== {scene[0]}: {count} blurred strips; ms, the 50th, 95th, 99th of 100 and the longest")
    runs = []
    for n, alone in enumerate((True, False, False, True), 1):
        d = Desktop(scene, kind)
        try:
            d.blurred(count)
            asked(d.ctl, cmd="set_material", on=True, alone=alone)
            time.sleep(1)
            run = watch(d, seconds)
            run["commits"] = d.commits(run["offset"])
            run["told"] = f"{d.told}; {d.layouts()}"
            run["shared"] = asked(d.ctl, cmd="material")["stats"]["shared"][0]
            asked(d.ctl, cmd="card_times", mode="one")
            time.sleep(3)
            times = asked(d.ctl, cmd="card_times")["times"]
        finally:
            d.close()
        if len(run["passes"]) < 20:
            raise RuntimeError(f"only {len(run['passes'])} passes: not measured")
        run["alone"], run["card"] = alone, times["card"]["one"]
        runs.append(run)
        card = run["card"]
        card = "  ".join(f"{card[k]:6.2f}" for k in ("median", "p95", "p99", "max")) if card else f"not told ({times['why']})"
        passes = run["passes"]
        # Else the turns do not compare what they say they do. (One blur has no one to share with.)
        if run["shared"] != (0 if alone or count == 1 else count):
            say(f"  THE BLURS ARE NOT AS MEANT IN THE RUN BELOW: {run['shared']} in shared steps of {count}")
        say(f"  run {n}, {'each on its own' if alone else 'steps shared   '} (blurs in shared steps: {run['shared']}), {len(passes)} passes")
        say(f"    the pass, the compositor's own  {four(p['ms'] for p in passes)}   CPU ms a pass {run['cpu_ms'] / len(passes):.2f}")
        say(f"    to the card's fence             {four(p['whole'] for p in passes)}")
        say(f"    the desktop's work on the card  {card}")
        say(f"    an app's picture on the card    {four(c for _, c in run['commits'])}")
    return {"scene": scene[0], "runs": runs}


def row(scene, kind, seconds, clocks):
    """The scene's windows on one desktop with no other; then the same on a second one too: at rest,
    with the row held half way, and with the row going from one to the other and back."""
    d = Desktop(scene, kind)
    turns = {}

    def turn(name, seconds, each=lambda: None):
        run = watch(d, seconds, each)
        run["commits"] = d.commits(run["offset"])
        # Apart from it: the card's timer adds hand-overs.
        asked(d.ctl, cmd="card_times", mode="one")
        end = time.monotonic() + ROW_TIMED
        while time.monotonic() < end:
            each()
            time.sleep(0.2)
        times = asked(d.ctl, cmd="card_times")["times"]
        asked(d.ctl, cmd="card_times", mode="off")
        run["card"], run["why"] = times["card"]["one"], times["why"]
        if len(run["passes"]) < 20:
            raise RuntimeError(f"{name}: only {len(run['passes'])} passes: not measured")
        turns[name] = run
        return run

    sent, way = [], [105, 106]

    def on():
        if not sent or time.monotonic() * 1000 - sent[-1] >= ROW_EVERY * 1000:
            way.reverse()
            sent.append(time.monotonic() * 1000)
            d.key(way[1])

    try:
        turn("one desktop", seconds)
        d.key(106)
        time.sleep(1)
        d.open(TARGET, d.cenv, scene[2])
        turn("two, at rest", seconds)
        output = asked(d.ctl, cmd="desktops")["rows"][0]["output"]
        asked(d.ctl, cmd="test_row", output=output, at=0.5)
        time.sleep(0.3)
        turn("half way", seconds)
        with open(os.path.join(OUT, f"{scene[0]}.png"), "wb") as f:
            f.write(hc.ask(d.ctl, {"cmd": "picture"}, timeout=60)["png"])
        asked(d.ctl, cmd="test_row", output=output, at=None)
        time.sleep(0.5)
        asked(d.ctl, cmd="stamps")
        made = lambda: asked(d.ctl, cmd="frames", output=output)["frames"]["shadows_made"]
        before = made()
        run = turn("moving", 2 * seconds, on)
        run["shadows_made"] = f"{made() - before} while it moved, {before} before"
        stamps = asked(d.ctl, cmd="stamps")
        rows = asked(d.ctl, cmd="desktops")["rows"]
        run["told"] = f"{d.told}; {d.layouts()}"
    finally:
        d.close()
    if [len(r["desktops"]) for r in rows] != [2]:
        raise RuntimeError(f"the row is not as meant: {rows}")
    first, then = [], []
    for t in (t - run["offset"] for t in sent):
        its = [p for p in run["passes"] if t <= p["start"] < t + ROW_TAKES * 1000]
        first += its[:1]
        then += its[1:]
    if len(first) < 5 or len(then) < 20:
        raise RuntimeError(f"only {len(first)} movements and {len(then)} passes in them: not measured")
    run["first"], run["then"] = first, then
    if not stamps["rows"]:
        raise RuntimeError("no stamps: not measured")
    run["stamps"] = stamps
    by_part(stamps, sent)
    say(f"  shadows made: {run['shadows_made']}")
    say(f"\n== {scene[0]}: {scene[1]} window(s) that draw and {scene[2]} still, on each desktop; ms, the 50th, 95th, 99th of 100 and the longest")
    for name in ("one desktop", "two, at rest", "half way"):
        r = turns[name]
        spread(name, r["passes"], r["seconds"])
        on_card(r)
    spread("as the row begins to move", first)
    spread("while it moves", then, len(first) * ROW_TAKES)
    on_card(run, " (rests between the movements counted too)")
    return {"scene": scene[0], "runs": [turns[n] for n in turns], "turns": list(turns)}


def by_part(stamps, sent):
    """Each part of the passes, the first of each movement (the first whose row is drawn, after a key)
    against those after it: the middle of each, in us or a count."""
    names, rows = stamps["names"], stamps["rows"]
    at = {n: i for i, n in enumerate(names)}
    first, then, last = [], [], False
    for r in rows:
        moves = r[at["row_whole"]] > 0
        (then if last else first).append(r) if moves else None
        last = moves
    say(f"  by part, the middle one: {len(first)} first passes of a movement, {len(then)} after them")
    mid = lambda rs, i: statistics.median(r[i] for r in rs) if rs else 0
    for i, n in enumerate(names):
        a, b = mid(first, i), mid(then, i)
        if n != "start_ms" and abs(a - b) > (15 if n.endswith("_us") or n.startswith("row_") or n == "callbacks" else 0.9):
            say(f"    {n:20} {a:9.1f}  {b:9.1f}   {a - b:+9.1f}")


def spread(name, passes, seconds=None):
    say(f"  {name}: {len(passes)} passes" + (f", {len(passes) / seconds:.0f} a second" if seconds else ""))
    say(f"    the pass, the compositor's own  {four(p['ms'] for p in passes)}")
    say(f"    to the card's fence             {four(p['whole'] for p in passes)}")


def on_card(run, more=""):
    c = run["card"]
    say("    the desktop's work on the card  " + ("  ".join(f"{c[k]:6.2f}" for k in ("median", "p95", "p99", "max")) + more if c else f"not told ({run['why']})"))


def rest(scene, kind, seconds, clocks):
    """Windows that drew once: what is done while nothing changes, and the first pictures after."""
    d = Desktop(scene, kind)
    try:
        apps = [cpu_s(a.p.pid) for a in d.apps]
        run = watch(d, seconds)
        apps = sum(cpu_s(a.p.pid) - was for a, was in zip(d.apps, apps))
        wakes = []
        for _ in range(12):
            time.sleep(0.5)
            was = {t for t, _ in asked(d.ctl, cmd="frames")["frames"]["recent"]}
            d.once(0)
            time.sleep(0.1)
            new = [(t, us / 1000) for t, us in asked(d.ctl, cmd="frames")["frames"]["recent"] if t not in was]
            if new:
                wakes.append(min(new)[1])
    finally:
        d.close()
    say(f"\n== {scene[0]}: nothing changes for {seconds:g} s")
    say(f"    passes {len(run['passes'])}, the compositor's CPU {run['cpu_ms']:.0f} ms, the three apps' {apps * 1000:.0f} ms")
    say(f"    the first pass after half a second of nothing ({len(wakes)} times), 50th, 95th, 99th and longest: {four(wakes)}")
    return {"scene": scene[0], "runs": [run], "wakes": wakes}


def fences(scene, kind, seconds, clocks):
    """What telling the fence costs the pass (ROUGE_COMPOSITOR_TEST_FENCES): without, with, with,
    without."""
    runs = {False: [], True: []}
    for told in (False, True, True, False):
        runs[told].append(timed(scene, kind, seconds, clocks, fences=told))
    say(f"\n== what the trial's own fence costs, {scene[0]}: ms of the pass, 50th, 95th, 99th and longest")
    for told in (False, True):
        ms = [p["ms"] for r in runs[told] for p in r["passes"]]
        say(f"    fence {'told    ' if told else 'not told'}  {four(ms)}  CPU ms a pass {sum(r['cpu_ms'] for r in runs[told]) / len(ms):.2f}")
    return {"scene": "fences", "runs": runs[False] + runs[True]}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--seconds", type=float, default=8.0)
    ap.add_argument("--windows", choices=("card", "shm"), default="card", help="how the windows' pictures are made")
    ap.add_argument("--only", default="", help="only the scenes whose name holds this")
    ap.add_argument("--sharing", action="store_true", help="the blurs' shared steps against each on its own")
    ap.add_argument("--row", action="store_true", help="a row of desktops at rest, half way and moving, against one desktop")
    a = ap.parse_args()
    os.makedirs(OUT, exist_ok=True)
    start = time.monotonic()
    with open(os.path.join(PACK, "commit")) as f:
        say(f"commit {f.read().strip()}, {platform.machine()}")
    say("windows draw " + ("ON THE CARD, into buffers made there (dmabuf)" if a.windows == "card"
                           else "IN SHARED MEMORY, which the compositor copies (asked for with --windows shm)"))
    if a.windows == "card":
        say("the card's way is new: a scene not measured may be the trial's own fault")
    clocks = Clocks()
    say("speeds read: " + (", ".join(f"{what} from {len(files)} file(s)" for what, files in clocks.files.items() if files) or "none"))
    clocks.thread.start()
    if a.sharing:
        say("each blur on its own is today's compositor with the sharing off, not the build from before it")
        wanted = [(sharing, s) for s in SHARING]
        a.seconds = min(a.seconds, 4.0)
    elif a.row:
        wanted = [(row, s) for s in ROW]
        a.seconds = min(a.seconds, 6.0)
    else:
        wanted = [(scene_run, s) for s in SCENES] + [(scene_run, STILL), (rest, REST), (fences, FENCES)]
    wanted = [(f, s) for f, s in wanted if a.only in (s[0] if f is not fences else "fences")]
    everything, failed = [], 0
    for how, scene in wanted:
        try:
            everything.append(how(scene, a.windows, a.seconds, clocks))
        except (RuntimeError, KeyError, OSError, AssertionError) as e:
            say(f"\n== {scene[0]}: NOT MEASURED: {e}")
            where = traceback.extract_tb(e.__traceback__)[-1]
            say(f"    at {os.path.basename(where.filename)}:{where.lineno}; the compositor's last lines:")
            for line in getattr(Desktop, "last_said", []):
                say(f"      {line}")
            failed += 1
            continue
        if len(everything) == 1:
            say(f"    the compositor's {Desktop.renderer}")
            told = everything[0]["runs"][-1].get("told")
            if told:
                say(f"    the windows': {told}")
            if any(s in Desktop.renderer for s in ("llvmpipe", "softpipe")):
                say("THIS IS NO CARD: the software painter. The times say nothing of a machine.")
    clocks.stop.set()
    say(f"\nTHE END after {time.monotonic() - start:.0f} s; {len(everything)} of {len(wanted)} scenes measured, {failed} not")
    name = "sharing" if a.sharing else "row" if a.row else "report"
    with open(os.path.join(OUT, f"{name}.txt"), "w") as f:
        f.write("\n".join(REPORT) + "\n")
    with open(os.path.join(OUT, f"{name if a.sharing or a.row else 'all'}.json"), "w") as f:
        json.dump(everything, f)
    return 1 if failed or not wanted else 0


if __name__ == "__main__":
    sys.exit(main())
