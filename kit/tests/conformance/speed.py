"""The runner's speed against a reference (T252, docs/ci.md "Unjudged by speed"): a timing check
that counts frames cannot tell slow code from a slow machine, and on 2026-12-19 the same code's
React render of one entry took 27 ms on the morning's runners and 40 to 53 ms on later ones, while
the guard on other processes' load (`others_cores`) read 0.01. So the frame-count checks also ask
how fast this machine runs a fixed workload of ours (tests/lib/speed.mjs, its React render), as a
ratio to the figure stored for this architecture's runners in speed-reference.json. Over
SLOW_RATIO a check prints UNJUDGED with the ratio and does not fail the run. Their limits are never
scaled by the ratio: a scaled limit would hide what a slow machine really did. `canvas.switch` alone
divides its frames by it (switch_checks.py, T2600): unjudged over SLOW_RATIO, it was seldom judged.

Two figures of the same render are taken (T438): the steady one, after the engine has compiled
it, and the cold one, while it still compiles. arm64 is judged by the steady ratio, which follows
the real render there; the cold one read arm64 runners in two groups for one speed. x86_64 is
judged by the larger of the two: the steady figure read a slow x86_64 runner as faster than its
first visits found it, and erring toward UNJUDGED costs nothing there, as x86_64 decides no
branch's run. Both ratios are printed in every job (`ratios`), with Panning's own beside them in
`canvas.switch`, so that each job on main is a data point.

SLOW_RATIO comes from that day's runs, replayed with the entry's own render as the gauge (docs/ci.md):
every job at 1.27 or under passed with at least 1.3 frames to spare, and from 1.41 up the same
code passed and failed (Panning at 4.9 to 6.6 frames against its limit of 6)."""
import json, os, platform, subprocess

from kitapp import NODE

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
SLOW_RATIO = float(os.environ.get("KIT_SLOW_RATIO", "1.3"))
_measured = None


def arch():
    return {"aarch64": "arm64", "arm64": "arm64", "x86_64": "x86_64", "amd64": "x86_64"}.get(platform.machine().lower(), platform.machine())


def runner_speed(again=False):
    """{"jsMs", "reactMs", "reactColdMs", "reference", "ratios", "ratio", "judged_by", "arch"},
    measured once a process, or `again`. `ratios` holds each figure's time over its reference (over 1:
    slower); `ratio` is the one that judges (the steady one on arm64, the larger on x86_64), None
    without a reference for this architecture (KIT_SPEED_REFERENCE names another file, for
    testing)."""
    global _measured
    if _measured is None or again:
        try:
            out = subprocess.run([NODE, os.path.join(KIT, "tests", "lib", "speed.mjs")], cwd=KIT, capture_output=True, text=True, timeout=120).stdout
            m = json.loads(out.strip().splitlines()[-1])
        except (OSError, ValueError, IndexError, subprocess.TimeoutExpired) as e:
            m = {"error": repr(e)[:200]}
        path = os.environ.get("KIT_SPEED_REFERENCE", os.path.join(HERE, "speed-reference.json"))
        ref = (json.load(open(path)).get(arch()) or {}) if os.path.exists(path) else {}
        ratios = {k: round(m[f] / ref[f], 2) for k, f in (("steady", "reactMs"), ("cold", "reactColdMs")) if ref.get(f) and m.get(f)}
        judged_by = "larger" if arch() == "x86_64" else "steady"
        ratio = max(ratios.values(), default=None) if judged_by == "larger" else ratios.get("steady")
        m.update(arch=arch(), reference=ref or None, ratios=ratios or None, ratio=ratio, judged_by=judged_by)
        _measured = m
    return _measured


def too_slow(speed):
    """Why a frame-count check cannot be judged on this machine, or None when it can."""
    r = speed.get("ratio")
    if r is not None and r > SLOW_RATIO:
        return f"the runner is {r} times slower than its reference at a fixed React render ({speed.get('judged_by')} of {speed.get('ratios')}), over {SLOW_RATIO}"
    return None
