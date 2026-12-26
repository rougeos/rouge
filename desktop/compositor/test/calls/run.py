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


def measure(a, tag, size, switches, drawn=True, calls=False):
    """One compositor with `switches` in its environment, for the trial's seconds."""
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
            behind, probe = t.open_windows()
            try:
                t.ask(cmd="set_material", on=drawn, reblur=drawn)
                time.sleep(1.0)
                t.ask(cmd="card_times", mode="off", slow=True, calls=calls)
                time.sleep(a.seconds)
                traces = t.ask(cmd="card_times")["times"]["traces"]
                t.ask(cmd="card_times", mode="off", slow=False, calls=False)
            finally:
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
    r = {"tag": tag, "total": total, "slow": slow[1:], "traces": traces}
    r["gaps"] = [int(s["gap"]) for s in r["slow"]]
    r["gap"] = statistics.median(r["gaps"]) if r["gaps"] else None
    return r


def middle(r, name, column):
    """The middle, over the intervals, of one name's calls, objects or bytes."""
    return statistics.median(s["since"].get(name, (0, 0, 0))[column] for s in r["slow"]) if r["slow"] else 0


def a_pass(r, name, column=0):
    """One name's count a pass, over the whole run."""
    return r["total"]["by"].get(name, (0, 0, 0))[column] / int(r["total"]["passes"])


def runs_table(title, runs):
    say(f"\n== {title}: the passes with a library call over 1 ms")
    say(f"{'run':<22}{'passes':>7}{'long':>6}{'gap mid (min-max)':>20}{'calls/pass':>11}  the call (times)")
    for r in runs:
        gaps = f"{r['gap']:g} ({min(r['gaps'])}-{max(r['gaps'])})" if r["gaps"] else "-"
        names = collections.Counter(s["call"] for s in r["slow"])
        per = sum(v[0] for v in r["total"]["by"].values()) / int(r["total"]["passes"])
        say(f"{r['tag']:<22}{int(r['total']['passes']):>7}{len(r['slow']):>6}{gaps:>20}{per:>11.1f}  "
            + (", ".join(f"{n} {c}" for n, c in names.most_common(4)) or "none"))
    say(f"\n-- the compositor's own trace of the same seconds (passes of 2 ms or more; fence only: under 2 ms, 4 ms or more to the fence)")
    for r in runs:
        t = r["traces"]
        wall = [p for p in t["slow"] if sum(p["wall"]) >= 2.0 or sum(p["cpu"]) >= 2.0]
        fence = [p for p in t["slow"] if p not in wall]
        gaps = lambda v: f"{statistics.median(b['n'] - a['n'] for a, b in zip(v, v[1:])):g}" if len(v) > 2 else "-"
        cpu = t["cpu"] or {}
        say(f"{r['tag']:<22}{t['passes']:>7} passes; slow {len(wall):>4}, gap {gaps(wall):>4}; fence only {len(fence):>4}, gap {gaps(fence):>4}; "
            f"processor a pass, median {cpu.get('median', 0):.2f} ms")


def kinds_table(title, runs):
    """What was made between one long pass and the next, per run: the count that is the same in
    every run is the one that sets the interval."""
    runs = [r for r in runs if len(r["slow"]) >= 3]
    say(f"\n== {title}: in one interval (middle), by run; only runs with 3 intervals or more")
    if not runs:
        say("no run has them")
        return
    for k, r in enumerate(runs):
        say(f"  [{k}] {r['tag']} (interval {r['gap']:g} passes)")
    names = sorted({n for r in runs for s in r["slow"] for n in s["since"]})
    say(f"{'':<40}" + "".join(f"{f'[{k}]':>10}" for k in range(len(runs))) + "   largest/smallest")
    for label, column in (("calls", 0), ("objects made or let go", 1), ("bytes handed over", 2)):
        say(f"-- {label}")
        rows = [(n, [middle(r, n, column) for r in runs]) for n in names]
        rows.append(("all", [sum(middle(r, n, column) for n in names) for r in runs]))
        for name, values in rows:
            if not any(values):
                continue
            spread = max(values) / min(values) if min(values) > 0 else float("inf")
            say(f"{name:<40}" + "".join(f"{v:>10.0f}" for v in values) + f"   {spread:.2f}" + ("  SAME" if spread < 1.1 else ""))


def per_pass(title, r):
    say(f"\n== {title}: a pass of '{r['tag']}', by name: calls, objects, bytes")
    for name in sorted(r["total"]["by"], key=lambda n: -a_pass(r, n)):
        if a_pass(r, name) >= 0.05:
            say(f"{name:<40}{a_pass(r, name):>8.2f}{a_pass(r, name, 1):>8.2f}{a_pass(r, name, 2):>12.0f}")


def churn(r):
    """As many again of what a pass of `r` makes: each kind's own run."""
    made = {
        "fbo": a_pass(r, "glGenFramebuffers", 1),
        "tex": a_pass(r, "glGenTextures", 1),
        "buf": a_pass(r, "glGenBuffers", 1),
        "glsync": a_pass(r, "glFenceSync"),
        "eglsync": a_pass(r, "eglCreateSync") + a_pass(r, "eglCreateSyncKHR"),
    }
    return {k: max(1, round(v)) for k, v in made.items()}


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
    n = churn(base)
    say(f"as many again, a pass: {n}")

    double = lambda names: {"ROUGE_PROBE_DOUBLE": names}
    switches = [
        ("calls-no-blur", {}, {"drawn": False, "calls": True}),
        ("twice-draws", double("glDrawArrays,glDrawArraysInstanced"), {}),
        ("twice-uniforms", double("glUniform*"), {}),
        ("twice-binds", double("glBindFramebuffer,glBindTexture,glUseProgram,glBindBuffer,glActiveTexture"), {}),
        ("twice-state", double("glTexParameteri,glEnable,glDisable,glViewport,glScissor,glBlendFunc,glVertexAttrib*,glEnableVertexAttribArray,glDisableVertexAttribArray"), {}),
        *((f"more-{kind}", {"ROUGE_PROBE_CHURN": f"{kind}:{count}"}, {}) for kind, count in n.items()),
        ("finish-each-pass", {"ROUGE_PROBE_FINISH": "1"}, {}),
        ("kept-uniforms", {"ROUGE_PROBE_HALVE": "uniforms"}, {}),
        ("kept-framebuffers", {"ROUGE_PROBE_HALVE": "fbo"}, {}),
    ]
    runs = [base] + [measure(a, tag, small, env, **how) for tag, env, how in switches]
    wide = [measure(a, f"large-{tag}", large, env, **how) for tag, env, how in
            [("base", {}, {})] + [s for s in switches if s[0] in ("calls-no-blur", "more-fbo", "more-eglsync", "finish-each-pass", "kept-framebuffers", "kept-uniforms")]]

    skipped = [r for r in runs + wide if r is None]
    runs, wide = [r for r in runs if r], [r for r in wide if r]
    if skipped:
        say(f"NOT MEASURED: {len(skipped)} runs with fewer than 100 passes (named above)")
    for title, group in ((small, runs), (large, wide)):
        if not group:
            continue
        runs_table(title, group)
        kinds_table(title, group)
        per_pass(title, group[0])
    kinds_table("both sizes together", runs + wide)
    t = base["total"]
    say(f"\nwhat the timing costs: {t['call_ns']} ns a call, {sum(v[0] for v in t['by'].values()) / int(t['passes']):.0f} calls a pass, "
        f"{float(t['call_ns']) * sum(v[0] for v in t['by'].values()) / int(t['passes']) / 1000:.1f} us; and {t['boundary_us']} us at each pass's end")
    say(f"calls made off the drawing thread: {max(int(r['total']['elsewhere']) for r in runs + wide)}")
    say(f"THE END after {time.monotonic() - start:.0f} s")
    with open(os.path.join(OUT, "report.txt"), "w") as f:
        f.write("\n".join(REPORT) + "\n")


if __name__ == "__main__":
    main()
