#!/usr/bin/env python3
"""The speed trial of the desktop's drawing on a real machine (README.md). Headless compositors of
its own, drawing with this machine's card; no screen, session or setting is touched.

    python3 -I run.py [--seconds 8] [--windows card|shm] [--only TEXT]
    python3 -I run.py --sharing        the blurs' shared steps against each blur on its own
    python3 -I run.py --ours           at 5120x2880, windows as our apps make them against plain ones

Everything goes to out/ beside the pack: report.txt (also printed), all.json and the pictures.
"""
import argparse
import bisect
import contextlib
import ctypes
import glob
import importlib.util
import json
import os
import platform
import signal
import socket
import statistics
import struct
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
# The third trial's: only the front window draws, then all of them.
THIRD = [(f"every-{n}w-{size[0]}", 1, n - 1, 1, size) for size in (SMALL, LARGE) for n in (3, 6)]
THIRD += [(f"cut-{n}w-{size[0]}", n, 0, 1, size) for size in (SMALL, LARGE) for n in (3, 6)]
STILL = ("still-window-2560", 1, 1, 1, SMALL)
REST = ("at-rest-2560", 0, 3, 1, SMALL)
FENCES = ("6w-1blur-2560", 6, 0, 1, SMALL)
# `--sharing`: one window that draws every picture, and this many translucent blurred strips over
# it, side by side.
SHARING = [(f"sharing-{n}blur-{size[0]}", 1, 0, 0, size, n) for size in (SMALL, LARGE) for n in (1, 3, 8)]
# `--ours`: the trial's windows and windows as our apps make them, by turns. Ours say that their
# content is opaque and have a see-through strip at the left, a sidebar's usual width, with our
# material.
OURS = [(f"ours-{n}w-{b}blur-{size[0]}", n, 0, b, size) for n, b, size in
        [(n, b, LARGE) for b in (0, 1) for n in (1, 3, 6)] + [(3, 1, SMALL)]]
SIDEBAR = 220
# `--fourth`: scene, then its turns as (how long in --seconds, stamps, a load on the card).
FOURTH = [
    (("every-6w-2560", 1, 5, 1, SMALL), [(2.5, True, False)]),
    (("every-6w-5120", 1, 5, 1, LARGE), [(2, False, False), (2.5, True, False), (2.5, True, True), (2, False, False)]),
    (("cut-3w-5120", 3, 0, 1, LARGE), [(2.5, True, False)]),
    (("cut-6w-5120", 6, 0, 1, LARGE), [(2.5, True, False)]),
    (("none-1w-5120", 1, 0, 0, LARGE), [(5, True, False)]),
]
# `--cores`: the everyday scene and three windows all drawing, each pass with its core's clock.
CORES = [(s, [(5, True, False)]) for s, _ in FOURTH[:3]]
# `--spare-flush`: without, a flush after each pass, a fence and a flush, without.
SPARE = [(s, [(2.5, True, False, how) for how in (None, "flush", "handover", None)])
         for s in (FOURTH[1][0], FOURTH[3][0])]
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


def core_of(path):
    return int(path.split("/cpu/cpu")[1].split("/")[0])


def told(path):
    try:
        with open(path) as f:
            return f.read().strip()
    except OSError:
        return None


def asked_speed(pid):
    """The least speed asked for the thread, of 1024, as the kernel gives it back; None where it
    cannot be read."""
    nr = {"x86_64": 315, "aarch64": 275}.get(platform.machine())
    buf = ctypes.create_string_buffer(56)
    if nr is None or ctypes.CDLL(None).syscall(nr, pid, buf, 56, 0) != 0:
        return None
    return struct.unpack_from("I", buf, 48)[0]


def speed_read_back(pid, samples):
    """Whether the whole speed for the thread that draws (T1591) was had, from `samples` of what
    was asked and from what the kernel says is in effect."""
    asked_of = [s["asked"] for _, s in samples if s.get("asked") is not None]
    whole = sum(v == 1024 for v in asked_of)
    in_effect = None
    for line in (told(f"/proc/{pid}/task/{pid}/sched") or "").splitlines():
        if line.startswith("effective uclamp.min"):
            in_effect = int(line.split(":")[1])
    governors = sorted({told(p) or "?" for p in glob.glob("/sys/devices/system/cpu/cpu[0-9]*/cpufreq/scaling_governor")})
    group = (told(f"/proc/{pid}/cgroup") or "").split("::")[-1]
    of_group = told(f"/sys/fs/cgroup{group}/cpu.uclamp.min") if group else None
    if not asked_of:
        word = "NOT TOLD"
    elif not whole:
        word = "NOT ASKED OR REFUSED"
    elif in_effect is None:
        word = "asked and taken; what is in effect is NOT TOLD"
    else:
        word = "granted" if in_effect >= 1024 else "NOT GRANTED"
    return (f"THE WHOLE SPEED (T1591): {word}; 1024 asked in {whole} of {len(asked_of)} readings, in effect {in_effect}, "
            f"the group's cpu.uclamp.min {of_group or 'not told'}, governor {', '.join(governors) or 'not told'}")


def by_core(rows, clocks):
    """Each pass's core: its own clock at the pass's start, and the time since the pass before."""
    times = [t for t, _ in clocks.samples]
    top = {core_of(p): int(told(p)) / 1000 for p in glob.glob("/sys/devices/system/cpu/cpu[0-9]*/cpufreq/cpuinfo_max_freq")}
    for i, r in enumerate(rows):
        k = bisect.bisect_right(times, r["start_ms"]) - 1
        r["core_mhz"] = clocks.samples[k][1].get("cores", {}).get(int(r["core_begin"])) if k >= 0 else None
        r["core_top_mhz"] = top.get(int(r["core_begin"]))
        r["since_ms"] = r["start_ms"] - rows[i - 1]["start_ms"] if i else None
    for word, got in (("long  ", [r for r in rows if r["long"]]), ("others", [r for r in rows if not r["long"]])):
        kinds = {}
        for r in got:
            kinds.setdefault(r["core_top_mhz"], []).append(r)
        say(f"    {word} by the core they began on (its fastest MHz: passes, its clock then, middle): "
            + (", ".join(f"{k or 0:.0f}: {len(v)} at {middle([r['core_mhz'] for r in v if r['core_mhz']]):.0f}"
                         for k, v in sorted(kinds.items(), key=lambda x: x[0] or 0)) or "none")
            + f"; since the pass before, middle {middle([r['since_ms'] for r in got if r['since_ms'] is not None]):.1f} ms")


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
        # The compositor whose thread's asked speed is read with each sample.
        self.pid = None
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
            cores = {}
            for path, k in self.files.get("cpu", []):
                try:
                    with open(path) as f:
                        cores[core_of(path)] = float(f.read()) * k
                except (OSError, ValueError):
                    pass
            now["cores"] = cores
            pid = self.pid
            if pid:
                now["asked"] = asked_speed(pid)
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

    def __init__(self, scene, kind, fences=True, glass=0, alpha=False, scale=2, colors=COLORS, stamps=False, spare=None):
        _, self.drawing, still, blur, size = scene[:5]
        self.kind, self.scale = kind, scale
        self.window = (size[0] // 2 * 25 // 32, size[1] // 2 * 7 // 8)
        hc.SIZE = size
        points = (size[0] // scale, size[1] // scale)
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
        if stamps:
            env["ROUGE_STAMPS"] = "1"
        if spare:
            env["ROUGE_SPARE"] = spare
        self.apps, self.logs, self.told = [], [], ""
        self.comp, self.ctl, cenv, self.log = hc.start("gles", TARGET, rt, "wayland-pack", env,
                                                       ("--no-shell-folders", "--scale", str(scale), "--shell", f"{probe} --connect {path}"))
        try:
            shell = self.shell = hc.ShellProbe(self.listener)
            layer(shell, "bar", points[0], 28, "cc222222", "anchor=tlr exclusive=28", False)
            layer(shell, "dock", points[0] // 2, 64, "cc333333", "anchor=b margin=8", blur)
            w, h = points[0] * 25 // 32, points[1] * 7 // 8
            for k in range(still + self.drawing):
                before = {x["id"] for x in asked(self.ctl, cmd="windows")["windows"]}
                app = hc.Probe(TARGET, cenv)
                self.apps.append(app)
                self.logs.append(os.path.join(rt, f"app{k}.log"))
                # `alpha`: buffers with an alpha channel, as the card's are, so that nothing is taken
                # as covering unless the window says it is opaque.
                said(app(f"toplevel {w} {h} {'ff' if alpha else ''}{colors[k]}"), "a window")
                app("shape radius 18")
                app("shape commit")
                if glass:
                    said(app(f"material win rects 0 0 {glass} {h} 0"), "the glass strip")
                    said(app("material win commit"), "the glass strip")
                    said(app(f"opaque {glass} 0 {w - glass} {h}"), "what is opaque")
                if not hc.wait_for(lambda: [x for x in asked(self.ctl, cmd="windows")["windows"] if x["id"] not in before and x["mapped"]], 10):
                    raise RuntimeError("a window did not open")
                if kind == "card":
                    answer = app("card")
                    if not answer.startswith("ok"):
                        raise RuntimeError(f"THE CARD'S WAY COULD NOT BE HAD: {answer}")
                    self.told = answer[3:]
                    if k < still:
                        answer = app(f"draws 1 {self.logs[k]} {glass}")
                        said(answer, "THE CARD'S WAY COULD NOT BE HAD")
                        self.told += f"; window buffers {answer.split()[1]} at {' '.join(answer.split()[2:4])}"
            for k in range(still, still + self.drawing):
                self.apps[k].p.stdin.write(f"draws 1000000 {self.logs[k]} {glass}\n" if kind == "card" else "damages 1 8192 32 1000000\n")
                self.apps[k].p.stdin.flush()
            time.sleep(1.5)
            for k in range(still, still + self.drawing):
                if self.apps[k].p.poll() is not None or (kind == "card" and not os.path.exists(self.logs[k])):
                    raise RuntimeError("THE CARD'S WAY COULD NOT BE HAD: a window drew nothing (see the errors above)")
        except BaseException:
            self.close()
            raise

    def blurred(self, count):
        """`count` translucent blurred strips over the first window, four to a row. None reads
        another: a blur reads 180 pixels past its strip, out to a grid of 64, and they are 260
        apart."""
        window = asked(self.ctl, cmd="windows")["windows"][0]
        points = (hc.SIZE[0] // self.scale, hc.SIZE[1] // self.scale)
        width, height = points[0] * 25 // 32, points[1] * 7 // 8
        w, h, gap = (width - 400) // 4, (height - 140) // 2, 130
        for i in range(count):
            left, top = window["x"] + i % 4 * (w + gap), window["y"] + i // 4 * (h + gap)
            # The margin is counted from under the bar (28 points).
            layer(self.shell, f"blurred{i}", w, h, "10ffffff", f"anchor=tl margin={top - 28},0,0,{left}", True)

    def left_out(self):
        """Of each window, front to back, the million pixels that the last pass did not draw
        because something in front says it is opaque there (the compositor's own count)."""
        asked(self.ctl, cmd="frame_cost", mode="pixels")
        deadline = time.monotonic() + 5
        while True:
            time.sleep(0.6)
            passes = asked(self.ctl, cmd="frame_cost")["cost"]["passes"]
            # A slow machine may have made no pass yet.
            if passes.get("output", {}).get("last") or time.monotonic() > deadline:
                break
        asked(self.ctl, cmd="frame_cost", mode="off")
        got = []
        for e in passes.get("output", {}).get("last", []):
            x, y, w, h = e["rect"]
            if (w, h) == (self.window[0] * 2, self.window[1] * 2) and e["kind"] != "material":
                there = max(0, min(x + w, hc.SIZE[0]) - max(x, 0)) * max(0, min(y + h, hc.SIZE[1]) - max(y, 0))
                got.append((there - e["written"]) / 1e6)
        return got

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


def watch(d, seconds):
    """Every pass of `seconds`: from the compositor's own log of the last 64, and what it says of
    when the card was done."""
    first = asked(d.ctl, cmd="frames")
    offset = time.monotonic() * 1000 - first["uptime_ms"]
    f = first["frames"]
    last = max((t for t, _ in f["recent"]), default=0)
    last_whole = max((t for t, _ in f["whole"]), default=0)
    passes, whole, unread = {}, {}, 0
    cpu, end = cpu_s(d.comp.pid), time.monotonic() + seconds
    while time.monotonic() < end:
        time.sleep(0.2)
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


def ours(scene, kind, seconds, clocks):
    """Windows as ours against the trial's plain ones, by turns: plain, ours, ours, plain."""
    count, blur = scene[1], scene[3]
    say(f"\n== {scene[0]}: {count} windows{', a blur on top (the dock)' if blur else ''}; ms, the 50th, 95th, 99th of 100 and the longest")
    runs = []
    for n, is_ours in enumerate((False, True, True, False), 1):
        name = "as ours" if is_ours else "plain  "
        d = Desktop(scene, kind, glass=SIDEBAR if is_ours else 0, alpha=True)
        try:
            run = watch(d, seconds)
            run["commits"] = d.commits(run["offset"])
            run["told"] = f"{d.told}; {d.layouts()}"
            run["left_out"] = d.left_out()
            times = None
            # Each step of the card's work, in one turn of each kind.
            if blur and n <= 2:
                asked(d.ctl, cmd="card_times", mode="steps")
                time.sleep(3)
                times = asked(d.ctl, cmd="card_times")["times"]
        finally:
            d.close()
        left = run["left_out"]
        say(f"  run {n}, {name}: left out as covered, million pixels a window, front to back: "
            + (" ".join(f"{v:.2f}" for v in left) or "not told"))
        # One window has none in front of it. Else one of ours behind is mostly covered, or the
        # turns say nothing: the dock and the glass strip cover a part by themselves.
        half = d.window[0] * d.window[1] * 4 / 2 / 1e6
        if not left or (is_ours and count > 1 and not any(v > half for v in left)):
            say(f"  THE WINDOWS ARE NOT AS MEANT in run {n} of {scene[0]}")
        passes = run["passes"]
        if len(passes) < 20:
            raise RuntimeError(f"only {len(passes)} passes: not measured")
        say(f"    the pass, the compositor's own  {four(p['ms'] for p in passes)}   CPU ms a pass {run['cpu_ms'] / len(passes):.2f}")
        say(f"    to the card's fence             {four(p['whole'] for p in passes)}")
        say(f"    an app's picture on the card    {four(c for _, c in run['commits'])}")
        if times:
            run["steps"] = times["card"]
            steps = sorted(((v["median"], v["p99"], k) for k, v in times["card"].items() if v), reverse=True)
            say("    the card's steps, ms at the middle and the 99th: "
                + (", ".join(f"{k} {m:.2f}/{p:.2f}" for m, p, k in steps) or f"not told ({times['why']})"))
        run["ours"] = is_ours
        runs.append(run)
    return {"scene": scene[0], "runs": runs}


def shared_steps(scene, kind, seconds, clocks):
    """Why sharing saves less on one screen than another: the sharing scene's card time step by
    step, each blur on its own and shared, with the pixels the shared picture has and those of the
    blurs' parts in it."""
    count = scene[5]
    say(f"\n== steps-{scene[0]}: the card's steps, ms at the middle and the 99th")
    runs = []
    for alone in (True, False):
        d = Desktop(scene, kind)
        try:
            d.blurred(count)
            asked(d.ctl, cmd="set_material", on=True, alone=alone)
            time.sleep(1)
            asked(d.ctl, cmd="card_times", mode="steps")
            time.sleep(seconds)
            times = asked(d.ctl, cmd="card_times")["times"]
            stats = asked(d.ctl, cmd="material")["stats"]
        finally:
            d.close()
        shared, parts, picture = stats["shared"]
        say(f"  {'each on its own' if alone else 'steps shared   '}: {shared} blurs in shared steps, their parts {parts / 1e6:.2f} "
            f"million pixels in a shared picture of {picture / 1e6:.2f}; each blur reads "
            + ", ".join(sorted({f"{w}x{h}" for w, h in stats["regions"]})))
        steps = sorted(((v["median"], v["p99"], k) for k, v in times["card"].items() if v), reverse=True)
        say("    " + (", ".join(f"{k} {m:.2f}/{p:.2f}" for m, p, k in steps) or f"not told ({times['why']})"))
        say("    pixels written and read a frame, millions: "
            + ", ".join(f"{k} {v['written'] / 1e6:.2f}/{v['read'] / 1e6:.2f}" for k, v in times["px"].items()))
        runs.append({"alone": alone, "stats": stats, "times": times, "told": d.told})
    return {"scene": f"steps-{scene[0]}", "runs": runs}


def card_one(d, seconds):
    """The desktop's work on the card a picture, ms at the middle: one timer round the whole pass."""
    asked(d.ctl, cmd="card_times", mode="one")
    time.sleep(seconds)
    got = asked(d.ctl, cmd="card_times")["times"]["card"].get("one")
    return got and got["median"]


def card_steps(d, seconds):
    """Each step's time, ms at the middle and the 99th, and what was not told."""
    asked(d.ctl, cmd="card_times", mode="steps")
    time.sleep(seconds)
    times = asked(d.ctl, cmd="card_times")["times"]
    return {k: (v["median"], v["p99"]) for k, v in times["card"].items() if v}, times.get("why")


def steps_line(steps, why):
    return ", ".join(f"{k} {m:.2f}/{p:.2f}" for k, (m, p) in sorted(steps.items(), key=lambda s: -s[1][0])) or f"not told ({why})"


def third(scene, kind, seconds, clocks):
    """The third trial (T1803). Windows as ours with the dock: with only the front one drawing
    (`every-`), or with all of them (`cut-`), then by turns without and with cut 1 (what is behind
    a blur drawn at half size at once)."""
    is_cut = scene[0].startswith("cut-")
    say(f"\n== {scene[0]}: {scene[1] + scene[2]} windows as ours and the dock, "
        + ("all drawing" if is_cut else "only the front one drawing") + "; ms, the 50th, 95th, 99th of 100 and the longest")
    runs = []
    for n, half in enumerate((False, True, True, False) if is_cut else (False, False), 1):
        d = Desktop(scene, kind, glass=SIDEBAR, alpha=True)
        try:
            asked(d.ctl, cmd="set_material", on=True, half=half)
            time.sleep(1)
            a = asked(d.ctl, cmd="material")["stats"]
            run = watch(d, seconds)
            b = asked(d.ctl, cmd="material")["stats"]
            run["commits"] = d.commits(run["offset"])
            run["told"] = f"{d.told}; {d.layouts()}"
            run["one"] = card_one(d, 2)
            steps = card_steps(d, 3) if is_cut and n <= 2 else None
        finally:
            d.close()
        passes = run["passes"]
        got = {k: b[k] - a[k] for k in ("blurs", "halved", "prepass_us", "find_us", "behind_us", "elements_us", "filter_us")}
        name = ("cut 1 on " if half else "cut 1 off") if is_cut else "as built "
        say(f"  run {n}, {name}: {len(passes)} passes, {got['blurs'] / max(len(passes), 1):.2f} blurs a pass")
        if (got["halved"] > 0) != half:
            say(f"  THE SWITCH IS NOT AS MEANT in run {n} of {scene[0]}: {got['halved']} blurs drawn at half size")
        if len(passes) < 20:
            raise RuntimeError(f"only {len(passes)} passes: not measured")
        say(f"    the pass, the compositor's own  {four(p['ms'] for p in passes)}   CPU ms a pass {run['cpu_ms'] / len(passes):.2f}")
        say(f"    to the card's fence             {four(p['whole'] for p in passes)}")
        say(f"    an app's picture on the card    {four(c for _, c in run['commits'])}")
        say(f"    the desktop's work on the card, ms at the middle: " + (f"{run['one']:.2f}" if run["one"] is not None else "not told"))
        # Over the passes watched, and one or two made while the counts were asked for.
        us = {k: got[k] / max(len(passes), 1) for k in got}
        say(f"    our processor, us a pass: all of the blurs' preparation {us['prepass_us']:.0f}, of it finding what changed {us['find_us']:.0f}, "
            f"drawing what is behind {us['behind_us']:.0f} (the elements {us['elements_us']:.0f}, the frame round them "
            f"{us['behind_us'] - us['elements_us']:.0f}), the filter's calls {us['filter_us']:.0f}")
        if steps:
            say("    the card's steps, ms at the middle and the 99th: " + steps_line(*steps))
        run.update(half=half, split=got, steps=steps)
        runs.append(run)
    return {"scene": scene[0], "runs": runs}


def one_timer(scene, kind, seconds, clocks):
    """Whether the step timers can be believed where blurs share their steps: the steps' sum
    against one timer round the whole pass."""
    say(f"\n== timers-{scene[0]}: the eight blurred strips, steps shared")
    d = Desktop(scene, kind)
    try:
        d.blurred(scene[5])
        time.sleep(1)
        one = card_one(d, seconds)
        steps, why = card_steps(d, seconds)
    finally:
        d.close()
    total = sum(m for m, _ in steps.values())
    say(f"    one timer {f'{one:.2f}' if one else 'not told'}, the steps together {f'{total:.2f}' if steps else 'not told'}")
    if not one or not steps or total > 1.25 * one:
        say("    THE STEP TABLE IS LEFT OUT: its sum does not come near the one timer's")
    else:
        say("    the card's steps, ms at the middle and the 99th: " + steps_line(steps, why))
    return {"scene": f"timers-{scene[0]}", "runs": [], "one": one, "steps": steps}


def middle(values):
    return statistics.median(values) if values else 0.0


def mean(values):
    return statistics.fmean(values) if values else 0.0


def reading(rows, run, clocks):
    """The passes' stamps: the long ones (over 1.2 ms past the middle one) against the others,
    how far apart the long ones are, and what that many passes hold of each count."""
    walls = [r["wall_us"] for r in rows]
    for r in rows:
        r["long"] = r["wall_us"] > middle(walls) + 1200
        a, b = r["start_ms"], r["start_ms"] + r["wall_us"] / 1000
        for what in ("card", "cpu"):
            got = [s[what] for t, s in clocks.samples if a - 10 <= t <= b + 10 and what in s]
            r[f"{what}_mhz"] = max(got, default=None)
    long, others = [r for r in rows if r["long"]], [r for r in rows if not r["long"]]
    at = [i for i, r in enumerate(rows) if r["long"]]
    gaps = [b - a for a, b in zip(at, at[1:])]
    say(f"    the pass by its stamps, ms: {four(w / 1000 for w in walls)}; this thread's processor "
        f"{four(r['cpu_us'] / 1000 for r in rows)}")
    say(f"    long passes {len(long)} of {len(rows)}; apart, passes: middle {middle(gaps):.1f}, "
        + (f"{min(gaps)}-{max(gaps)}" if gaps else "not told"))
    say("    the mean of a pass, long / others (what is nought in both is left out):")
    by_core(rows, clocks)
    skip = ("start_ms", "long", "core_begin", "core_end", "card_mhz", "cpu_mhz", "core_mhz", "core_top_mhz", "since_ms")
    cells = []
    for name in (n for n in rows[0] if n not in skip):
        a, b = mean([r[name] for r in long]), mean([r[name] for r in others])
        if a >= 0.005 or b >= 0.005:
            cells.append(f"{name} {a:.1f}/{b:.1f}")
    for i in range(0, len(cells), 6):
        say("      " + ", ".join(cells[i:i + 6]))
    say(f"    moved to another core in a pass: long {sum(r['core_begin'] != r['core_end'] for r in long)}, "
        f"others {sum(r['core_begin'] != r['core_end'] for r in others)}; MHz (middle) long / others: card "
        + " / ".join(f"{middle([r['card_mhz'] for r in s if r['card_mhz']]):.0f}" for s in (long, others))
        + ", CPU " + " / ".join(f"{middle([r['cpu_mhz'] for r in s if r['cpu_mhz']]):.0f}" for s in (long, others)))
    per = {"render passes": ("passes", "between_passes"), "flushes": ("flush_n", "between_flush_n"),
           "finishes": ("finish_n", "between_finish_n"), "syncs made": ("sync_make_n", "between_sync_make_n")}
    total = {k: mean([r[a] + r[b] for r in rows]) for k, (a, b) in per.items()}
    total["blurs"] = mean([r["blurs"] for r in rows])
    say("    a pass with what came before it: " + ", ".join(f"{k} {v:.2f}" for k, v in total.items()))
    if gaps:
        say("    in the middle gap: " + ", ".join(f"{k} {v * middle(gaps):.0f}" for k, v in total.items()))


def stamped(scene, seconds, kind, clocks, stamps, load=False, spare=None):
    busy = Desktop(("load", 1, 0, 0, SMALL), kind) if load else None
    try:
        d = Desktop(scene, kind, glass=SIDEBAR, alpha=True, stamps=stamps, spare=spare)
        try:
            asked(d.ctl, cmd="stamps")
            clocks.pid, since = d.comp.pid, len(clocks.samples)
            run = watch(d, seconds)
            run["speed"] = speed_read_back(d.comp.pid, clocks.samples[since:])
            clocks.pid = None
            got = asked(d.ctl, cmd="stamps")
            run["commits"] = d.commits(run["offset"])
            run["told"] = f"{d.told}; {d.layouts()}"
        finally:
            d.close()
    finally:
        if busy:
            busy.close()
    passes = run["passes"]
    say(f"\n  stamps {'on' if stamps else 'off'}{', with a second compositor loading the card' if load else ''}"
        + (f", a spare {spare} after each pass" if spare else "") + f": {len(passes)} passes")
    say(f"    {run['speed']}")
    if bool(got["rows"]) != stamps:
        say(f"  THE STAMPS ARE NOT AS MEANT in {scene[0]}: {len(got['rows'])} rows")
    if len(passes) < 20:
        raise RuntimeError(f"only {len(passes)} passes: not measured")
    say(f"    the pass, the compositor's own  {four(p['ms'] for p in passes)}   CPU ms a pass {run['cpu_ms'] / len(passes):.2f}")
    say(f"    to the card's fence             {four(p['whole'] for p in passes)}")
    rows = [dict(zip(got["names"], row)) for row in got["rows"]]
    if rows:
        reading(rows, run, clocks)
    if spare and rows:
        took = [r["spare_us"] for r in rows]
        say(f"    the spare call, us: {four(took)}; over 1 ms {sum(v > 1000 for v in took)} times")
        if not any(took):
            say(f"  THE SPARE CALL IS NOT AS MEANT in {scene[0]}: never made")
    run.update(stamps=stamps, load=load, spare=spare, rows=rows)
    return run


def fourth(plan, kind, seconds, clocks):
    """The fourth trial (T1803): one scene, its runs in turn."""
    scene, turns = plan
    say(f"\n== {scene[0]}: {scene[1] + scene[2]} windows as ours and the dock{'' if scene[3] else ' with no blur'}, "
        f"{scene[1]} drawing; ms, the 50th, 95th, 99th of 100 and the longest")
    runs = [stamped(scene, seconds * turn[0], kind, clocks, *turn[1:]) for turn in turns]
    return {"scene": scene[0], "runs": runs}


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
    ap.add_argument("--ours", action="store_true", help="windows as our apps make them against plain ones")
    ap.add_argument("--third", action="store_true", help="the everyday scene, cut 1 by turns, and the timers")
    ap.add_argument("--fourth", action="store_true", help="each pass's stamps: processor time, calls, render passes")
    ap.add_argument("--cores", action="store_true", help="each pass's core and its clock")
    ap.add_argument("--spare-flush", action="store_true", help="a call to the card after each pass, by turns with none")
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
    elif a.ours:
        say(f"'as ours': each window says that its content is opaque and has a {SIDEBAR}-point glass strip with our material; 'plain' is the last trial's")
        wanted = [(ours, s) for s in OURS] + [(shared_steps, s) for s in SHARING if s[5] == 8]
        a.seconds = min(a.seconds, 4.0)
    elif a.third:
        wanted = [(third, s) for s in THIRD] + [(one_timer, s) for s in SHARING if s[5] == 8]
        a.seconds = min(a.seconds, 6.0)
    elif a.fourth or a.cores or a.spare_flush:
        a.seconds = min(a.seconds, 6.0)
        wanted = [(fourth, s) for s in (CORES if a.cores else SPARE if a.spare_flush else FOURTH)]
    else:
        wanted = [(scene_run, s) for s in SCENES] + [(scene_run, STILL), (rest, REST), (fences, FENCES)]
    wanted = [(f, s) for f, s in wanted if a.only in (s[0][0] if f is fourth else s[0] if f is not fences else "fences")]
    if a.cores or a.spare_flush:
        # First of all: a trial without the whole speed is seen at once.
        d = Desktop(FOURTH[0][0], a.windows, glass=SIDEBAR, alpha=True)
        try:
            clocks.pid = d.comp.pid
            time.sleep(1)
            say(speed_read_back(d.comp.pid, clocks.samples[-50:]))
            clocks.pid = None
        finally:
            d.close()
    everything, failed = [], 0
    for how, scene in wanted:
        try:
            everything.append(how(scene, a.windows, a.seconds, clocks))
        except (RuntimeError, KeyError, OSError, AssertionError) as e:
            say(f"\n== {scene[0][0] if how is fourth else scene[0]}: NOT MEASURED: {e}")
            where = traceback.extract_tb(e.__traceback__)[-1]
            say(f"    at {os.path.basename(where.filename)}:{where.lineno}; the compositor's last lines:")
            for line in getattr(Desktop, "last_said", []):
                say(f"      {line}")
            failed += 1
            continue
        if len(everything) == 1:
            say(f"    the compositor's {Desktop.renderer}")
            told = (everything[0]["runs"] or [{}])[0].get("told")
            if told:
                say(f"    the windows': {told}")
            if any(s in Desktop.renderer for s in ("llvmpipe", "softpipe")):
                say("THIS IS NO CARD: the software painter. The times say nothing of a machine.")
    clocks.stop.set()
    say(f"\nTHE END after {time.monotonic() - start:.0f} s; {len(everything)} of {len(wanted)} scenes measured, {failed} not")
    name = "sharing" if a.sharing else "ours" if a.ours else "third" if a.third else "fourth" if a.fourth else "cores" if a.cores else "flush" if a.spare_flush else "report"
    with open(os.path.join(OUT, f"{name}.txt"), "w") as f:
        f.write("\n".join(REPORT) + "\n")
    with open(os.path.join(OUT, f"{'all' if name == 'report' else name}.json"), "w") as f:
        json.dump(everything, f)
    return 1 if failed or not wanted else 0


if __name__ == "__main__":
    sys.exit(main())
