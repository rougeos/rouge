"""The conformance groups that time the canvas's switches (run.py): switch, and assistive."""
import json, os, statistics, subprocess, sys, time

from kitapp import NODE, RESULTS, RUN, Others, loadavg  # noqa: E402
from verdicts import check, not_judged, report
from helpers import set_assistive
from speed import runner_speed
from demo_checks import t_accessibility, t_accessibility_tree


SWITCH_BUDGET_FRAMES = 6    # any one switch, press to the frame that shows the entry (100 ms at 60 Hz)
SWITCH_MEDIAN_FRAMES = 2    # the median switch
# Entries judged against a budget of their own, on both visits; every other entry keeps
# SWITCH_BUDGET_FRAMES. Panning (entries/scrolling.canvas.tsx) is a stress fixture: a two-pane grid
# of about 3,300 ops and 1,667 elements, the canvas's largest by far, whose React render alone is
# half of every switch to it. On the hosted runners (T356, run 50854506612, arm64, speed ratio
# 1.11, about 4 cores free) its first visit took 4.9 to 5.5 frames and its revisit 6.7 to 6.9,
# in the judged pass and the assistive one: over 6 with nothing wrong (on 4 held cores of the
# remote build machine, 2 to 3 frames, with no major GC in either visit). 8 frames passes those
# runs with a frame to spare and fails a regression of two frames; its size is the fixture's, so
# its budget is its own, and nobody else's limit is widened (docs/ci.md, "Unjudged by speed").
OWN_BUDGET_FRAMES = {"Panning": 8}
# Judged only when the cores everything else used while the switches were timed leave this many
# free, and the canvas's threads waited for a core no longer than this per switch (T075; the
# calibration is in switch_run's docstring). The variables are for testing that path.
SWITCH_MIN_FREE_CORES = float(os.environ.get("KIT_SWITCH_MIN_FREE_CORES", "2"))
SWITCH_MAX_WAIT_MS = float(os.environ.get("KIT_SWITCH_MAX_WAIT_MS", "15"))


def first_visits(lines):
    """Each entry's first visit, slowest first: frames, ms, and the JavaScript render beside it."""
    out = [{"entry": l["entry"].split(":", 1)[-1], "frames": l["toPresentedFrames"], "ms": l.get("toPresentedMs"),
            "renderMs": (l.get("js") or {}).get("renderMs"), "ops": l.get("ops"),
            "viewMs": (l.get("js") or {}).get("viewMs"), "built": (l.get("js") or {}).get("built")}
           for l in lines if l.get("event") == "switch" and l.get("round") == 0 and "toPresentedFrames" in l]
    return sorted(out, key=lambda v: -v["frames"])


# The heavy entries whose first visits T075 follows. A sixth, the scrolling modes' compare entry,
# went with the modes (T080); the first demo app's two 10,000-row screens, printed but never
# judged (bound by reading every row from SQLite), went with the canvas's cleanup (T145).
HEAVY = ("BounceLists", "BarInsets", "Bar")


def switch_measure(rounds=2, name="switch", health=False):
    """The canvas in dev mode on its own entries, every entry switched to `rounds` times
    (tests/bench/switch.py), with what everything else on the machine used meanwhile
    (kitapp.Others): {"lines", "summary", "firsts", "others", "code", "stderr", "health"};
    `health` (asked for) is the canvas's own answer, read before it stops."""
    import shutil, signal
    from kitapp import line_call
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, name)
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    control = os.path.join(run, "control.sock")
    env = dict(os.environ, KIT_TRACE="1", KIT_TRACE_NATIVE="1", KIT_CANVAS_DARK="0", KIT_INSPECT=os.path.join(run, "inspect.sock"),
               XDG_STATE_HOME=os.path.join(run, "state"), KIT_CANVAS_CONTROL=control)
    log = open(os.path.join(run, "canvas.log"), "w")
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", os.path.join(kit, "apps", "canvas")],
                         cwd=kit, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        for _ in range(300):
            if '"first-frame"' in open(os.path.join(run, "canvas.log")).read():
                break
            time.sleep(0.1)
        others = Others(p.pid)
        b = subprocess.run([sys.executable, os.path.join(kit, "tests", "bench", "switch.py"), run, "--rounds", str(rounds),
                            "--check", str(SWITCH_BUDGET_FRAMES),
                            *(f"--budget={k}={v}" for k, v in OWN_BUDGET_FRAMES.items())], capture_output=True, text=True, timeout=600)
        others.stop()
        lines = [json.loads(l) for l in b.stdout.splitlines() if l.startswith("{")]
        h = None
        if health:
            try:
                h = line_call(control, {"op": "health"}, 10).get("ok") or {}
            except (OSError, ValueError) as e:
                h = {"error": repr(e)[:200]}
        return {"lines": lines, "summary": next((l for l in lines if l.get("event") == "summary"), {}), "firsts": first_visits(lines),
                "others": others, "code": b.returncode, "stderr": b.stderr, "health": h}
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)


def slower_than_reference(before):
    """How many times slower than the reference machine this one is, for frames to be divided by:
    the smaller of the gauge's ratio before the switches and again now, after them, so that one
    reading that something held up excuses nothing; never under 1, a faster machine is held to the
    same figures."""
    ratios = [r for r in (before.get("ratio"), runner_speed(again=True).get("ratio")) if r]
    return max(1.0, min(ratios, default=1.0)), ratios


def within(lines, slower):
    """Whether every switch and the median are within their budgets with the frames divided by
    `slower`, and what was so judged."""
    got = [l for l in lines if l.get("event") == "switch"]
    frames = {(l["entry"], l["round"]): l["toPresentedFrames"] / slower for l in got if "toPresentedFrames" in l}
    late = [{"entry": e, "round": r, "scaled": round(f, 2)} for (e, r), f in frames.items() if f > OWN_BUDGET_FRAMES.get(e.rsplit("#", 1)[-1], SWITCH_BUDGET_FRAMES)]
    median = statistics.median(frames.values()) if frames else None
    ok = len(frames) == len(got) and not late and median is not None and median <= SWITCH_MEDIAN_FRAMES
    return ok, {"scaled_median_frames": median and round(median, 3), "scaled_worst_frames": frames and round(max(frames.values()), 2), "scaled_late": late[:8]}


def t_switch():
    switch_run()


def switch_run(suffix=""):
    """Switching entries in the canvas (apps/canvas, its own entries: the standard set), in dev
    mode as the owner uses it: every switch, first visit and repeat, from the press reaching
    JavaScript to the frame that shows the new entry, within SWITCH_BUDGET_FRAMES frames of 60 Hz
    (an entry of OWN_BUDGET_FRAMES within its own, its two visits printed as `own_budgets`), and
    the median within SWITCH_MEDIAN_FRAMES (tests/bench/switch.py).

    A result over a limit is judged again with each switch's frames divided by how many times slower
    than its reference the machine runs the speed gauge (`slower_than_reference`; T2600): a hosted
    runner is up to 2 times slower, and until then the check there was seldom judged.

    The times are wall times, so they hold only on a machine with cores to spare. What decides is
    how many cores everything else used while the switches were timed (kitapp.Others: busy CPU
    from /proc/stat over the window, less the canvas's own and this script's), not the load
    average, which in the OrbStack machines reads high while the CPUs are idle (T075). Beside it,
    how long the canvas's threads waited for a core while ready to run, per switch (schedstat):
    in the OrbStack machines the Mac takes cores from the machine without /proc/stat showing it,
    and only the wait sees that. When fewer than SWITCH_MIN_FREE_CORES are left free, or the wait
    is over SWITCH_MAX_WAIT_MS per switch, the check is reported as not judged (an UNJUDGED line,
    counted apart), never as a pass. A run that loses switches or has too few still fails,
    whatever the load. The first visits are printed, slowest first, with their render time,
    judged or not.

    Calibration (T075; tests/bench/switch_load.py: N busy loops at the app's own priority, two
    runs a level; medians). Hosted runners, 4 cores (run 50163022578), arm64 and x86_64:

        loops  others' cores  wait ms/switch  median frames  worst frames  Bar first visit ms
        0      0.01           1.6 / 2.0       0.53 / 0.72    2.3 / 2.6     23 / 25
        1      1.02           4.6 / 5.7       0.59 / 0.86    2.2 / 3.0     24 / 26
        2      2.03 / 2.01    13 / 16         0.68 / 1.07    3.3 / 4.7     25 / 38
        3      3.01 / 3.00    25 / 32         0.79 / 1.23    3.5 / 4.9     26 / 48
        4      3.92 / 3.88    44 / 66         1.12 / 1.96    4.6 / 6.3     49 / 77  (x86_64: 2 of 2 fail)
        6      3.92 / 3.89    51 / 77         1.25 / 2.13    5.6 / 7.6     54 / 59  (x86_64: 2 of 2 fail)

    The build machine, 10 cores, shared with other agents (8 runs, 0 to 10 loops): others used
    7.4 to 8.9 cores whatever the loops; the wait was 31 to 93 ms per switch; 6 of the 8 runs
    failed, one of them with free cores reading 2.6. So two free cores and 15 ms of waiting per
    switch: on the runners, judged up to one loop and not from two (where x86_64's first visits
    have grown by half); on the build machine, every one of those runs not judged.

    With `suffix` (`.assistive`), the same measurement is printed as REPORT lines named with it,
    not judged, and the canvas's `health` is read for whether it saw an assistive client.
    Either way each of the HEAVY entries' first visit is a REPORT line of its own."""
    speed = runner_speed()  # before the switches, on a machine they do not occupy
    m = switch_measure(name="switch", health=bool(suffix))
    s, firsts, o = m["summary"], m["firsts"], m["others"]
    json.dump(m["lines"], open(os.path.join(RESULTS, f"switch{suffix}.json"), "w"), indent=1)
    print(f"first visits{suffix and ' (' + suffix[1:] + ')'}, slowest first (frames of 60 Hz, ms, React's render ms, ops in the batch, "
          "our view build ms and the elements it built):", flush=True)
    for v in firsts:
        print(f"  {v['frames']:6.2f}  {v['ms'] or 0:7.1f} ms  render {v['renderMs'] if v['renderMs'] is not None else '?':>6}  ops {v['ops'] or 0:>5}"
              f"  view {v['viewMs'] if v['viewMs'] is not None else '?':>6}  built {v['built'] if v['built'] is not None else '?':>5}  {v['entry']}", flush=True)
    free = None if o.cores is None else round(o.cpus - o.cores, 2)
    wait = None if o.waited_ms is None or not s.get("switches") else round(o.waited_ms / s["switches"], 1)
    # Panning's render over its morning's, beside the gauge's ratios: every job a data point (T438).
    pan = next((v["renderMs"] for v in firsts if v["entry"].endswith("#Panning") and v["renderMs"]), None)
    pan_ref = (speed.get("reference") or {}).get("panningMs")
    seen = {"speed_ratio": speed.get("ratio"), "speed_ratios": speed.get("ratios"), "panning_ratio": round(pan / pan_ref, 2) if pan and pan_ref else None,
            "react_ms": speed.get("reactMs"), "switches": s.get("switches"), "median_frames": s.get("median_frames"), "worst_frames": s.get("worst_frames"),
            "late": s.get("late"), "own_budgets": s.get("own_budgets"), "missing": s.get("missing"), "others_cores": o.cores, "free_cores": free, "cores": o.cpus,
            "own_cores": o.own_cores, "wait_ms_per_switch": wait, "load": loadavg(),
            "slowest_first_visits": firsts[:5], "stderr": m["stderr"][-300:]}
    whole = bool(s) and s.get("switches", 0) >= 20 and not s.get("missing")
    for name in HEAVY:
        v = next((v for v in firsts if v["entry"].endswith("#" + name)), None)
        report(f"canvas.first-visit.{name}{suffix}", v and {"speed_ratio": speed.get("ratio"), **{k: v[k] for k in ("frames", "ms", "renderMs", "ops")}})
    if suffix:
        h = m["health"] or {}
        check(f"canvas.health-assistive{suffix}", h.get("assistive") is True, {"assistive": h.get("assistive"), "error": h.get("error")})
        report(f"canvas.switch{suffix}", seen)
    else:
        # Judged first: a pass is a pass, on any machine (a slow or loaded one only makes it a
        # stronger one). A result that would fail is judged again allowing for a slow machine, and
        # is left unjudged only when other work on the machine could have made it.
        ok = m["code"] == 0 and whole and (s.get("median_frames") or 99) <= SWITCH_MEDIAN_FRAMES
        if not ok and whole:
            slower, ratios = slower_than_reference(speed)
            ok, scaled = within(m["lines"], slower)
            seen = {"slower": slower, "gauge_ratios": ratios, **scaled, **seen}
        why = None
        if not ok and whole and free is not None and free < SWITCH_MIN_FREE_CORES:
            why = f"others used {o.cores} of {o.cpus} cores, leaving {free}, under {SWITCH_MIN_FREE_CORES}"
        elif not ok and whole and wait is not None and wait > SWITCH_MAX_WAIT_MS:
            why = f"the canvas waited {wait} ms a switch for a core, over {SWITCH_MAX_WAIT_MS}"
        if why:
            not_judged("canvas.switch", f"would fail, but {why}", seen)
        else:
            check("canvas.switch", ok, seen)


def t_assistive():
    """With an assistive client reading (tests/lib/session.sh assistive on), for the windows of
    this group only: the renderer's accessibility path runs in every run. The accessibility
    checks, and the tree an assistive client reads against the stored one; then the canvas's
    switches measured again, as REPORT lines named `.assistive` (not judged: what an assistive client's reading costs a first visit is followed in T075), with the
    canvas's `health` saying an assistive client reads."""
    set_assistive(True)
    try:
        t_accessibility()
        t_accessibility_tree()
        switch_run(".assistive")
    finally:
        set_assistive(False)
