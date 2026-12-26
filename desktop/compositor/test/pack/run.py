#!/usr/bin/env python3
"""T1729, a trial: two builds of the compositor from one tree, `old` with the library's fences and
`new` without, run by turns (old new new old) over one scene at a time. Headless compositors of its
own, drawing with this machine's card; no screen, session or setting is touched.

    python3 -I run.py [--seconds 9]

Everything goes to out/ beside the pack: report.txt (also printed), all.json and the pictures.
"""
import argparse
import importlib.util
import json
import os
import platform
import socket
import statistics
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
PACK = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
_spec = importlib.util.spec_from_file_location("headless_check", os.path.join(HERE, "..", "headless-check.py"))
hc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(hc)

OUT = os.path.join(PACK, "out")
BUILDS = os.path.join(PACK, "compositor", "target")
COLORS = ("2e5a88", "88502e", "3a7a3a", "7a3a7a", "7a7a3a", "3a7a7a")
# Windows, blurs (1: the dock has our material), the screen's pixels.
SCENES = [(w, b, (2560, 1600)) for b in (0, 1) for w in (1, 3, 6)] + [(6, 1, (5120, 2880))]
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


def layer(shell, name, w, h, color, place, material):
    said(shell(f"layer {name} top {w} {h} {color} {place} keyboard=none"), name)
    if material:
        said(shell(f"material layer:{name} rects 0 0 {w} {h} 0"), f"{name}'s material")
        said(shell(f"material layer:{name} commit"), f"{name}'s material")


def one(build, windows, blurs, size, seconds, card):
    """One compositor's run over one scene. `card`: read with the card's timer, which adds
    hand-overs of its own, so the long passes are never counted from such a run."""
    target = os.path.join(BUILDS, build)
    hc.SIZE = size
    points = (size[0] // 2, size[1] // 2)
    with tempfile.TemporaryDirectory(prefix="rouge-pack-") as rt:
        path = os.path.join(rt, "shell.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(4)
        probe = os.path.join(target, "examples", "probe-client")
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": "120",
               "ROUGE_COMPOSITOR_LOG": "warn,smithay::backend::renderer::gles=info"}
        comp, ctl, cenv, log = hc.start("gles", target, rt, "wayland-pack", env,
                                        ("--no-shell-folders", "--scale", "2", "--shell", f"{probe} --connect {path}"))
        apps = []
        try:
            shell = hc.ShellProbe(listener)
            layer(shell, "bar", points[0], 28, "cc222222", "anchor=tlr exclusive=28", False)
            layer(shell, "dock", points[0] // 2, 64, "cc333333", "anchor=b margin=8", blurs >= 1)
            w, h = points[0] * 25 // 32, points[1] * 7 // 8
            for k in range(windows):
                before = {x["id"] for x in asked(ctl, cmd="windows")["windows"]}
                app = hc.Probe(target, cenv)
                apps.append(app)
                said(app(f"toplevel {w} {h} {COLORS[k]}"), "a window")
                app("shape radius 18")
                app("shape commit")
                if not hc.wait_for(lambda: [x for x in asked(ctl, cmd="windows")["windows"] if x["id"] not in before and x["mapped"]], 10):
                    raise RuntimeError("a window did not open")
            for app in apps:
                app.p.stdin.write("damages 1 8192 32 1000000\n")
                app.p.stdin.flush()
            time.sleep(1.5)
            if card:
                asked(ctl, cmd="card_times", mode="one")
                time.sleep(seconds)
                times = asked(ctl, cmd="card_times")["times"]
                return {"card": times["card"]["one"], "whole": times["whole"], "why": times["why"]}
            # Each pass's time, from the compositor's own log of the last 64.
            passes, blurred = {}, asked(ctl, cmd="material")["stats"]["blurs"]
            last = max((t for t, _ in asked(ctl, cmd="frames")["frames"]["recent"]), default=0)
            cpu, gaps, end = cpu_s(comp.pid), 0, time.monotonic() + seconds
            while time.monotonic() < end:
                time.sleep(0.2)
                recent = asked(ctl, cmd="frames")["frames"]["recent"]
                fresh = [(t, us) for t, us in recent if t > last]
                # All 64 new: some may have gone unread between.
                gaps += len(fresh) == len(recent) == 64
                passes.update(fresh)
                last = max([last] + [t for t, _ in fresh])
            cpu = cpu_s(comp.pid) - cpu
            blurred = asked(ctl, cmd="material")["stats"]["blurs"] - blurred
            png = hc.ask(ctl, {"cmd": "picture"}, timeout=60)["png"]
            if len(passes) < 100:
                raise RuntimeError(f"only {len(passes)} passes: not measured")
            return {"ms": [passes[t] / 1000 for t in sorted(passes)], "cpu_ms": cpu * 1000 / len(passes),
                    "unread": gaps, "blurs": blurred, "png": png}
        finally:
            for app in apps:
                app.p.kill()
                app.close()
            hc.stop(comp, log)
            listener.close()
            with open(os.path.join(rt, "wayland-pack.log")) as f:
                one.renderer = next((line[line.find("GL Renderer"):].strip() for line in f if "GL Renderer" in line), "not told")


def long_passes(ms):
    """The passes several times as long as the middle one, and the passes between them."""
    middle = statistics.median(ms)
    at = [i for i, v in enumerate(ms) if v > max(3 * middle, middle + 0.5)]
    return at, [b - a for a, b in zip(at, at[1:])]


def line(build, runs):
    ms = sorted(v for r in runs for v in r["ms"])
    longs, gaps = 0, []
    for r in runs:
        at, between = long_passes(r["ms"])
        longs += len(at)
        gaps += between
    after = f"{statistics.median(gaps):g} ({min(gaps)}-{max(gaps)})" if gaps else "-"
    return (f"  {build:<4} passes {len(ms):>5}  ms middle {statistics.median(ms):6.2f}  99th {ms[len(ms) * 99 // 100]:6.2f}  longest {ms[-1]:6.2f}"
            f"  long {longs:>4}, every {after:<14} CPU ms a pass {statistics.median(r['cpu_ms'] for r in runs):5.2f}"
            f"  blurs {sum(r['blurs'] for r in runs)}" + ("  (some passes unread)" if any(r["unread"] for r in runs) else ""))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--seconds", type=float, default=9.0)
    a = ap.parse_args()
    os.makedirs(OUT, exist_ok=True)
    start = time.monotonic()
    with open(os.path.join(PACK, "commit")) as f:
        say(f"commit {f.read().strip()}, {platform.machine()}")
    everything, failed = [], 0
    for windows, blurs, size in SCENES:
        name = f"{windows}w-{blurs}blur-{size[0]}"
        try:
            runs = {"old": [], "new": []}
            for build in ("old", "new", "new", "old"):
                runs[build].append(one(build, windows, blurs, size, a.seconds, False))
            card = {build: one(build, windows, blurs, size, 5.0, True) for build in ("old", "new")}
        except (RuntimeError, KeyError, OSError, AssertionError) as e:
            say(f"\n== {name}: NOT MEASURED: {e}")
            failed += 1
            continue
        if not everything:
            say(one.renderer)
            if any(s in one.renderer for s in ("llvmpipe", "softpipe")):
                say("THIS IS NO CARD: the software painter. The times say nothing of a machine.")
        pictures = {build: [r.pop("png") for r in runs[build]] for build in runs}
        for build in pictures:
            with open(os.path.join(OUT, f"{name}-{build}.png"), "wb") as f:
                f.write(pictures[build][-1])
        same = len(set(pictures["old"] + pictures["new"])) == 1
        say(f"\n== {name}: the last pictures, {'the same to the byte' if same else 'NOT THE SAME (see out/)'}")
        for build in ("old", "new"):
            say(line(build, runs[build]))
            c = card[build]
            if c["card"]:
                say(f"       card ms a pass middle {c['card']['median']:.2f}, 99th {c['card']['p99']:.2f}; to the card's fence "
                    f"{(c['whole'] or {}).get('median', 0):.2f}")
            else:
                say(f"       card ms: not told ({c['why']})")
        everything.append({"scene": name, "runs": runs, "card": card, "same": same})
    say(f"\nTHE END after {time.monotonic() - start:.0f} s; {len(everything)} of {len(SCENES)} scenes measured, {failed} not")
    with open(os.path.join(OUT, "report.txt"), "w") as f:
        f.write("\n".join(REPORT) + "\n")
    with open(os.path.join(OUT, "all.json"), "w") as f:
        json.dump(everything, f)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
