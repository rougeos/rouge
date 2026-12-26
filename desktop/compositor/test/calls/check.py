#!/usr/bin/env python3
"""T1582, on a hosted runner with the software painter: that the measuring build's timing is
right. Pictures are the same to the byte as without it, a blur's calls are counted right, and a
planted slow call is named with its interval.

    python3 -I test/calls/check.py --plain DIR --probed DIR
"""
import argparse
import importlib.util
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("calls_run", os.path.join(HERE, "run.py"))
run = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(run)
hc, trial = run.hc, run.trial

FAILED = []


def check(ok, what):
    print(("ok   " if ok else "FAIL ") + what, flush=True)
    if not ok:
        FAILED.append(what)


def picture(target, env):
    """A still scene's picture, after more than 100 passes of moving ones; and the probe's file."""
    hc.SIZE = (800, 600)
    with tempfile.TemporaryDirectory(prefix="rouge-calls-") as rt:
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": "120",
               "ROUGE_PROBE_OUT": "", **env}
        if not env["ROUGE_PROBE_OUT"]:
            del env["ROUGE_PROBE_OUT"]
        comp, ctl, cenv, log = hc.start("gles", target, rt, "pictures", env, ("--no-shell-folders", "--scale", "2"))
        try:
            t = trial.Trial(ctl, cenv, target, True)
            t.ask(cmd="set_material", on=True, reblur=True)
            behind, probe = t.open_windows()
            time.sleep(4.0)
            t.close(behind, probe)
            probes = []
            for lines in (("toplevel 120 90 ffd04020",),
                          ("toplevel 340 220 80ffffff", "material win rects 0 0 340 220 0", "material win commit")):
                before = set(t.windows())
                p = hc.Probe(target, cenv)
                for line in lines:
                    said = p(line)
                    if said.startswith("(") or said.startswith("dead"):
                        sys.exit(f"the still scene: {said}")
                t.opened(before)
                probes.append(p)
            time.sleep(2.0)
            first = t.ask(cmd="picture")["png"]
            time.sleep(0.5)
            again = t.ask(cmd="picture")["png"]
            for p in probes:
                p.close()
        finally:
            hc.stop(comp, log)
    return first, again


def totals(path):
    """A blur's cost in calls: the calls a pass between the first totals and the last."""
    seen = []
    with open(path) as f:
        for line in f:
            if line.startswith("TOTAL "):
                w = dict(x.split("=", 1) for x in line.split("|")[0].split()[1:])
                seen.append((int(w["passes"]), int(w["calls"]), int(w["skipped"])))
    if len(seen) < 2:
        sys.exit(f"{path}: fewer than 200 passes")
    return (seen[-1][1] - seen[0][1]) / (seen[-1][0] - seen[0][0]), seen[-1][2]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--plain", required=True)
    ap.add_argument("--probed", required=True)
    a = ap.parse_args()
    a.plain, a.probed = os.path.abspath(a.plain), os.path.abspath(a.probed)
    os.makedirs(run.OUT, exist_ok=True)

    plain, again = picture(a.plain, {})
    check(plain == again, "the still scene's picture is the same twice")
    for tag, env in (("off", {}), ("on", {"ROUGE_PROBE_OUT": "p.probe"}),
                     ("uniforms and framebuffers kept", {"ROUGE_PROBE_OUT": "h.probe", "ROUGE_PROBE_HALVE": "uniforms,fbo"})):
        if "ROUGE_PROBE_OUT" in env:
            env["ROUGE_PROBE_OUT"] = os.path.abspath(os.path.join(run.OUT, env["ROUGE_PROBE_OUT"]))
        first, _ = picture(a.probed, env)
        check(first == plain, f"the picture, timing {tag}, is the unpatched build's to the byte ({len(first)} bytes)")
    # The comparison can see a difference: translucent windows drawn twice are another picture.
    twice, _ = picture(a.probed, {"ROUGE_PROBE_OUT": os.path.abspath(os.path.join(run.OUT, "d.probe")), "ROUGE_PROBE_DOUBLE": "glDrawArrays,glDrawArraysInstanced"})
    check(twice != plain, "and with every draw made twice it is another picture")
    with open(os.path.join(run.OUT, "p.probe")) as f:
        check(any(line.startswith("TOTAL ") for line in f), "the timing ran while the pictures were made")
    check(totals(os.path.join(run.OUT, "h.probe"))[1] > 0, "something was kept in the run that keeps")
    for what in ("invalidate", "clear", "waits"):
        first, _ = picture(a.probed, {"ROUGE_PROBE_OUT": os.path.abspath(os.path.join(run.OUT, what + ".probe")), "ROUGE_PROBE_HALVE": what})
        check(first == plain, f"the picture with '{what}' halved is the unpatched build's to the byte")

    m = argparse.Namespace(target=a.probed, seconds=15.0)
    for tag, calls in (("none", False), ("calls", True)):
        run.measure(m, tag, "800x600", {}, drawn=False, calls=calls)
    with open(os.path.join(run.OUT, "calls.probe")) as f:
        counts = sorted({int(line.split("=")[1]) for line in f if line.startswith("BLUR ")})
    blur = totals(os.path.join(run.OUT, "calls.probe"))[0] - totals(os.path.join(run.OUT, "none.probe"))[0]
    # 165 was counted before the blur's third cut, which takes one step away.
    check(len(counts) == 1 and 145 <= counts[0] <= 165, f"a blur's calls, counted inside it: {counts}; by the passes' totals {blur:.1f}")

    # The switches do what they say, by count a pass. `none` and `calls` differ by one blur.
    def count(tag, name, switches):
        run.measure(m, tag, "800x600", switches, drawn=False, calls=True)
        # Between the last two totals: nothing of the start-up, where no blur's calls are made yet.
        with open(os.path.join(run.OUT, tag + ".probe")) as f:
            seen = [(int(line.split()[1].split("=")[1]), run.by_name(line.split("|")[1].split())) for line in f if line.startswith("TOTAL ")]
        (p0, a), (p1, b) = seen[-2], seen[-1]
        return (b.get(name, (0,))[0] - a.get(name, (0,))[0]) / (p1 - p0)

    for name, switches, want in (("glInvalidateFramebuffer", {"ROUGE_PROBE_HALVE": "invalidate"}, -1.0),
                                 ("glWaitSync", {"ROUGE_PROBE_HALVE": "waits"}, -1.0),
                                 ("glClear", {"ROUGE_PROBE_HALVE": "clear"}, None),
                                 ("glInvalidateFramebuffer", {"ROUGE_PROBE_LEVELS": "1"}, 2.0),
                                 ("glInvalidateFramebuffer", {"ROUGE_PROBE_LEVELS": "-1"}, -2.0)):
        was, now = count("was", name, {}), count("now", name, switches)
        steps = count("steps", "glInvalidateFramebuffer", {})
        ok = now < 0.05 if want == -1.0 else now - was > steps - 0.5 if want is None else abs(now - was - want) < 0.2
        check(ok, f"{name} a pass with {switches}: {was:.1f} to {now:.1f}")

    r = run.measure(m, "plant", "800x600", {"ROUGE_PROBE_PLANT": "glUniform2f:50", "ROUGE_PROBE_US": "1800"}, drawn=False, calls=True)
    named = [s for s in r["slow"] if s["call"] == "glUniform2f"]
    others = [(s["call"], s["ms"]) for s in r["slow"] if s["call"] != "glUniform2f"]
    print(f"planted: {len(named)} named, gaps {sorted({s['gap'] for s in named})}; others over 1.8 ms: {others[:12]}")
    check(len(named) >= 3, "the planted call is named")
    # Between the planted passes, not `gap`: a slow draw of the software painter's starts that anew.
    apart = sorted({int(b["pass"]) - int(a["pass"]) for a, b in zip(named, named[1:])})
    check(apart == [50], f"with the interval 50: {apart} apart")
    check(len(others) <= 2 and not any("Uniform" in n for n, _ in others), "and nothing else is, but a stray draw of the painter's")

    # What the timing costs a pass, on this painter: the processor's time, probed with it on and off.
    for tag, target, env in (("unpatched", a.plain, None), ("probed", a.probed, {})):
        costs = []
        for k in range(3):
            costs.append(cpu_a_pass(target, env, f"cost-{tag}-{k}"))
        print(f"processor a pass, median, {tag}: " + ", ".join(f"{c:.3f}" for c in costs) + " ms")
    print(f"{'PASS' if not FAILED else 'FAIL'}: {len(FAILED)} failed")
    return 1 if FAILED else 0


def cpu_a_pass(target, env, tag):
    hc.SIZE = (800, 600)
    with tempfile.TemporaryDirectory(prefix="rouge-calls-") as rt:
        full = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": "120"}
        if env is not None:
            full["ROUGE_PROBE_OUT"] = os.path.abspath(os.path.join(run.OUT, tag + ".probe"))
        comp, ctl, cenv, log = hc.start("gles", target, rt, "cost", full, ("--no-shell-folders", "--scale", "2"))
        try:
            t = trial.Trial(ctl, cenv, target, True)
            behind, probe = t.open_windows()
            try:
                t.ask(cmd="set_material", on=False)
                time.sleep(1.0)
                t.ask(cmd="card_times", mode="off", slow=True, calls=True)
                time.sleep(6.0)
                cpu = t.ask(cmd="card_times")["times"]["traces"]["cpu"]["median"]
            finally:
                t.close(behind, probe)
        finally:
            hc.stop(comp, log)
    return cpu


if __name__ == "__main__":
    sys.exit(main())
