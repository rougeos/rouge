#!/usr/bin/env python3
"""The calibration of canvas.switch's UNJUDGED rule (T075): the canvas's switches timed as the
conformance check times them (tests/conformance/run.py, switch_measure), with N busy loops
running at the app's own priority, for each N given, interleaved over a number of repetitions.
Each run prints one line: the busy loops, the cores everything else used (kitapp.Others), the
cores left free, the median and worst switch in frames, the heavy entries' first visits in ms,
and what the check would say on those times. Then a table by level, medians.

    python3 tests/bench/switch_load.py [--levels 0,1,2,3,4,6] [--reps 2] [--rounds 2]
    (inside a headless session, from kit/: tests/bench/switch_load.sh does both)
"""
import argparse, json, os, statistics, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "conformance"))
import run as conf  # noqa: E402

HEAVY = ("BounceLists", "BarInsets", "Bar", "Compare", "BigListScreen", "BigListTemplateScreen")


def one(level, rounds):
    loops = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(level)]
    try:
        m = conf.switch_measure(rounds=rounds, name="switch-load")
    finally:
        for b in loops:
            b.kill()
            b.wait()
    s, o = m["summary"], m["others"]
    first = {name: next((v["ms"] for v in m["firsts"] if v["entry"].endswith("#" + name)), None) for name in HEAVY}
    whole = bool(s) and s.get("switches", 0) >= 20 and not s.get("missing")
    ok = m["code"] == 0 and whole and (s.get("median_frames") or 99) <= conf.SWITCH_MEDIAN_FRAMES
    wait = round(o.waited_ms / s["switches"], 1) if o.waited_ms is not None and s.get("switches") else None
    judged = (o.cores is not None and o.cpus - o.cores >= conf.SWITCH_MIN_FREE_CORES
              and (wait is None or wait <= conf.SWITCH_MAX_WAIT_MS))
    return {"loops": level, "cpus": o.cpus, "others": o.cores, "free": None if o.cores is None else round(o.cpus - o.cores, 2),
            "own": o.own_cores, "waited_ms": o.waited_ms, "wait_ms_per_switch": wait, "judged": judged, "median_frames": s.get("median_frames"), "worst_frames": s.get("worst_frames"),
            "late": len(s.get("late") or []), "would_pass": ok, "first_ms": first}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--levels", default="0,1,2,3,4,6")
    ap.add_argument("--reps", type=int, default=2)
    ap.add_argument("--rounds", type=int, default=2)
    a = ap.parse_args()
    levels = [int(x) for x in a.levels.split(",")]
    rows = []
    for rep in range(a.reps):
        for level in levels:
            r = one(level, a.rounds)
            r["rep"] = rep
            rows.append(r)
            print(json.dumps(r), flush=True)
    med = lambda xs: round(statistics.median(xs), 2) if xs else None
    print(f"\n{os.uname().machine}, {os.cpu_count()} cpus, {a.reps} repetitions; medians by level")
    print(f"{'loops':>5} {'others':>7} {'free':>6} {'own':>5} {'waited':>7} {'median fr':>9} {'worst fr':>8} {'late':>4} {'pass':>5}  " + " ".join(f"{h[:10]:>10}" for h in HEAVY))
    for level in levels:
        rs = [r for r in rows if r["loops"] == level]
        g = lambda k: med([r[k] for r in rs if r[k] is not None])
        print(f"{level:>5} {g('others'):>7} {g('free'):>6} {g('own'):>5} {g('waited_ms'):>7} {g('median_frames'):>9} {g('worst_frames'):>8} {g('late'):>4} "
              f"{sum(r['would_pass'] for r in rs):>2}/{len(rs):<2}  "
              + " ".join(f"{med([r['first_ms'][h] for r in rs if r['first_ms'][h] is not None]) or 0:>10}" for h in HEAVY))


if __name__ == "__main__":
    main()
