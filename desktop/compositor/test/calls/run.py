#!/usr/bin/env python3
"""T1582: which call of the graphics library makes a few passes long, and which count of ours
sets how often. Headless compositors of its own, a blur drawn in every refresh at 120 Hz, each
with one thing changed; a measuring build only (probe.rs).

    python3 -I test/calls/run.py --target DIR [--seconds 7] [--commit HEX]

Everything goes to out/ beside the current folder: each run's slow passes with every call of
them (*.probe), the compositor's log (*.log), and report.txt, which is also printed. Under four
minutes. It ends what it started; no screen, session or setting is touched.
"""
import argparse
import collections
import importlib.util
import os
import shutil
import statistics
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


trial = module("blur_trial", os.path.join(HERE, "..", "blur-trial.py"))
hc = trial.hc

OUT = "out"
REPORT = []
# The first passes of a compositor (windows opening, programs compiled) are not counted.
FIRST = 100


def say(line=""):
    print(line, flush=True)
    REPORT.append(line)


def parse(path):
    """The slow passes of a run, and its last totals."""
    slow, total, entry = [], None, None
    with open(path) as f:
        for line in f:
            words = line.split()
            if not words:
                continue
            if words[0] == "SLOW":
                entry = dict(w.split("=", 1) for w in words[1:])
            elif words[0] == "SINCE" and entry is not None:
                entry["since"] = by_name(words[1:])
                slow.append(entry)
                entry = None
            elif words[0] == "TOTAL":
                bar = words.index("|")
                total = dict(w.split("=", 1) for w in words[1:bar])
                total["by"] = by_name(words[bar + 1:])
    return slow, total


def by_name(words):
    out = {}
    for w in words:
        name, calls, objects, size = w.rsplit(":", 3)
        out[name] = (int(calls), int(objects), int(size))
    return out


def open_kept(t, seconds):
    """The translucent window, then a small one above it that draws at every frame callback for
    `seconds`: a small change a frame, with nothing changed behind the blur. What it started,
    the small one's two halves first."""
    out = t.ask(cmd="info")["output"]
    w, h = (round(v / out["scale"]) for v in out["size"])
    started = []
    for lines in ((f"toplevel {w - 40} {h - 80} ccffffff", f"material win rects 0 0 {w - 40} {h - 80} 0", "material win commit"),
                  ("toplevel 96 96 ffd04020",)):
        before = set(t.windows())
        probe = hc.Probe(t.target, t.env)
        for line in lines:
            said = probe(line)
            if said.startswith("(") or said.startswith("dead"):
                sys.exit(f"a window of the kept scene: {said}")
        if not t.opened(before):
            sys.exit("a window of the kept scene did not open")
        started.append(probe)
    large, front = started
    pace = threading.Thread(target=front, args=(f"pace {int(seconds * 1000)} 0", seconds + 10), daemon=True)
    pace.start()
    return large, front, pace


def measure(a, tag, size, switches, drawn=True, calls=False, kept=False, mode="off"):
    """One compositor with `switches` in its environment, for the trial's seconds. `kept`: the
    blur is not made again; `mode`: the card's own timer (card_times)."""
    w, h = (int(v) for v in size.split("x"))
    hc.SIZE = (w, h)
    probe_file = os.path.join(OUT, tag + ".probe")
    with tempfile.TemporaryDirectory(prefix="rouge-calls-") as rt:
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": "120",
               "ROUGE_PROBE_OUT": os.path.abspath(probe_file),
               "ROUGE_COMPOSITOR_LOG": "warn,smithay::backend::renderer::gles=info", **switches}
        comp, ctl, cenv, log = hc.start("gles", a.target, rt, "calls", env, ("--no-shell-folders", "--scale", "2"))
        try:
            t = trial.Trial(ctl, cenv, a.target, True)
            if kept:
                large, front, pace = open_kept(t, a.seconds + 2.0)
            else:
                behind, probe = t.open_windows()
            try:
                t.ask(cmd="set_material", on=drawn, reblur=drawn and not kept)
                time.sleep(1.0)
                blurs = t.counts()[1]
                t.ask(cmd="card_times", mode=mode, slow=True, calls=calls)
                time.sleep(a.seconds)
                times = t.ask(cmd="card_times")["times"]
                blurs = t.counts()[1] - blurs
                t.ask(cmd="card_times", mode="off", slow=False, calls=False)
            finally:
                if kept:
                    pace.join()
                    front.close()
                    large.close()
                else:
                    t.close(behind, probe)
        finally:
            hc.stop(comp, log)
            shutil.copy(os.path.join(rt, "calls.log"), os.path.join(OUT, tag + ".log"))
    if not os.path.exists(probe_file):
        sys.exit(f"{tag}: the probe wrote nothing: not the measuring build")
    slow, total = parse(probe_file)
    if total is None:
        print(f"{tag}: NOT MEASURED, fewer than 100 passes", flush=True)
        return None
    slow = [s for s in slow if int(s["pass"]) > FIRST]
    r = {"tag": tag, "total": total, "slow": slow[1:], "traces": times["traces"], "times": times, "blurs": blurs}
    r["gaps"] = [int(s["gap"]) for s in r["slow"]]
    r["gap"] = statistics.median(r["gaps"]) if r["gaps"] else None
    return r


def a_pass(r, name, column=0):
    """One name's count a pass, over the whole run."""
    return r["total"]["by"].get(name, (0, 0, 0))[column] / int(r["total"]["passes"])


def hand_overs(r):
    """What a pass hands the card, as the first trial's long calls count it: fences, invalidates,
    waits, and one at the frame's end."""
    return sum(a_pass(r, n) for n in ("glFenceSync", "glInvalidateFramebuffer", "glWaitSync")) + 1


def runs_table(title, runs):
    say(f"\n== {title}: the passes with a library call over 1 ms; and a pass's own time (processor's side)")
    say(f"{'run':<24}{'passes':>7}{'long':>5}{'gap mid (min-max)':>19}{'hand-overs':>11}{'1024/that':>10}{'blurs':>6}{'pass ms med':>12}{'p99':>7}{'clears':>7}  the call (times)")
    for r in runs:
        gaps = f"{r['gap']:g} ({min(r['gaps'])}-{max(r['gaps'])})" if r["gaps"] else "-"
        names = collections.Counter(s["call"] for s in r["slow"])
        wall = r["traces"]["wall"] or {}
        say(f"{r['tag']:<24}{int(r['total']['passes']):>7}{len(r['slow']):>5}{gaps:>19}{hand_overs(r):>11.1f}{1024 / hand_overs(r):>10.0f}{r['blurs']:>6}"
            f"{wall.get('median', 0):>12.2f}{wall.get('p99', 0):>7.2f}{a_pass(r, 'glClear'):>7.1f}  "
            + (", ".join(f"{n} {c}" for n, c in names.most_common(3)) or "none"))


def card_table(title, runs):
    say(f"\n== {title}: the card's time a pass (its own timer round the whole pass) and the start to the fence")
    say(f"{'run':<24}{'card med':>9}{'p90':>7}{'p99':>7}{'fence med':>11}{'p99':>7}{'frames':>8}")
    for r in runs:
        one = (r["times"].get("card") or {}).get("one") or {}
        whole = r["times"].get("whole") or {}
        say(f"{r['tag']:<24}{one.get('median', 0):>9.3f}{one.get('p90', 0):>7.3f}{one.get('p99', 0):>7.3f}{whole.get('median', 0):>11.3f}{whole.get('p99', 0):>7.3f}{one.get('n', 0):>8}")
    if runs and runs[0]["times"].get("why"):
        say(f"no card times: {runs[0]['times']['why']}")


def per_pass(title, r):
    say(f"\n== {title}: a pass of '{r['tag']}', by name: calls, objects, bytes")
    for name in sorted(r["total"]["by"], key=lambda n: -a_pass(r, n)):
        if a_pass(r, name) >= 0.05:
            say(f"{name:<40}{a_pass(r, name):>8.2f}{a_pass(r, name, 1):>8.2f}{a_pass(r, name, 2):>12.0f}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--target", required=True, help="where rouge-compositor and examples/ are")
    ap.add_argument("--seconds", type=float, default=7.0)
    ap.add_argument("--commit", default="?")
    a = ap.parse_args()
    a.target = os.path.abspath(a.target)
    os.makedirs(OUT, exist_ok=True)
    start = time.monotonic()
    small, large = "2560x1600", "5120x2880"

    base = measure(a, "base", small, {})
    if base is None:
        sys.exit("the base run was not measured")
    with open(os.path.join(OUT, "base.log")) as f:
        renderer = next((line.strip() for line in f if "GL Renderer" in line), "GL Renderer: not in the log")
    say(f"commit {a.commit}")
    say(renderer[renderer.find("GL Renderer"):])

    halve = lambda what: {"ROUGE_PROBE_HALVE": what}
    switches = [
        ("invalidate-skipped", halve("invalidate"), {}),
        ("clear-instead", halve("clear"), {}),
        ("waits-skipped", halve("waits"), {}),
        ("two-steps-fewer", {"ROUGE_PROBE_LEVELS": "-1"}, {}),
        ("two-steps-more", {"ROUGE_PROBE_LEVELS": "1"}, {}),
        ("blur-kept", {}, {"kept": True}),
    ]
    runs = [base] + [measure(a, tag, small, env, **how) for tag, env, how in switches]
    wide = [measure(a, f"large-{tag}", large, env, **how) for tag, env, how in [("base", {}, {})] + switches]
    # The card's own time, apart: its queries are hand-overs of their own.
    card = [measure(a, f"card-{size}-{tag}", size, env, mode="one")
            for size in (small, large) for tag, env in (("base", {}), ("invalidate-skipped", halve("invalidate")), ("clear-instead", halve("clear")))]

    skipped = [r for r in runs + wide + card if r is None]
    runs, wide, card = ([r for r in group if r] for group in (runs, wide, card))
    if skipped:
        say(f"NOT MEASURED: {len(skipped)} runs with fewer than 100 passes (named above)")
    for title, group in ((small, runs), (large, wide)):
        if group:
            runs_table(title, group)
    card_table("both sizes", card)
    for title, group in ((small, runs), (large, wide)):
        if group:
            per_pass(title, group[0])
    t = base["total"]
    say(f"\nwhat the timing costs: {t['call_ns']} ns a call, {sum(v[0] for v in t['by'].values()) / int(t['passes']):.0f} calls a pass, "
        f"{float(t['call_ns']) * sum(v[0] for v in t['by'].values()) / int(t['passes']) / 1000:.1f} us; and {t['boundary_us']} us at each pass's end")
    say(f"calls made off the drawing thread: {max(int(r['total']['elsewhere']) for r in runs + wide + card)}")
    say(f"THE END after {time.monotonic() - start:.0f} s")
    with open(os.path.join(OUT, "report.txt"), "w") as f:
        f.write("\n".join(REPORT) + "\n")


if __name__ == "__main__":
    main()
