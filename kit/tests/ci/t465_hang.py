"""Trial only (T465): many short snapshots by turns, each in a home folder of its own; one that has not
ended after 14 s is looked at with `sample` (every process of it) before it is let go.
    t465_hang.py TURNS stale.node fresh.node"""
import os, statistics, subprocess, sys, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
WORK, LOGS = os.path.join(os.environ["RUNNER_TEMP"], "t465h"), os.path.join(os.environ["KIT_CI_LOGS"], "hang")
os.makedirs(LOGS, exist_ok=True)
FOLDERS = [os.path.join(KIT, f) for f in ("apps/canvas/entries", "packages/components/src", "apps/prototypes")]
modules = [("stale", sys.argv[2]), ("fresh", sys.argv[3])]
took, bad = {"stale": [], "fresh": []}, {"stale": 0, "fresh": 0}
for turn in range(int(sys.argv[1])):
    for name, module in modules if turn % 2 == 0 else modules[::-1]:
        home = os.path.join(WORK, f"home-{name}-{turn}"); os.makedirs(home)
        err = os.path.join(LOGS, f"{name}-{turn}.log")
        at = time.time()
        p = subprocess.Popen(["node", os.path.join(KIT, "packages/canvas/node/cli.mjs"), "snapshot", *FOLDERS, "--only", "Pill ends", "--scale", "1", "--out", os.path.join(WORK, "out")],
                             cwd=KIT, stdout=subprocess.DEVNULL, stderr=open(err, "w"),
                             env=dict(os.environ, HOME=home, KIT_ADDON=module, RUNE_CPU_FIRST="off", KIT_TRACE_LAUNCH="1", XDG_STATE_HOME=os.path.join(WORK, "state"), KIT_CANVAS_RUN=os.path.join(WORK, "run")))
        try:
            p.wait(14)
        except subprocess.TimeoutExpired:
            pids = subprocess.run(["pgrep", "-f", "packages/cli/node/cli.mjs start|MTLCompilerService"], capture_output=True, text=True).stdout.split()
            for pid in pids:
                subprocess.run(["sudo", "sample", pid, "2", "-file", os.path.join(LOGS, f"{name}-{turn}-{pid}.sample")], capture_output=True)
            print(f"SLOW {name} turn {turn}: sampled {pids}", flush=True)
            p.wait(60)
        took[name].append(time.time() - at)
        if p.returncode:
            bad[name] += 1
            print(f"BAD {name} turn {turn}: exit {p.returncode} after {took[name][-1]:.1f} s\n" + open(err, errors="replace").read()[-2500:], flush=True)
        elif took[name][-1] < 14:
            os.remove(err)
for name in took:
    v = sorted(took[name])
    print(f"MEASURE hang {name}: {len(v)} snapshots, {bad[name]} failed; median {statistics.median(v):.2f} s, longest {v[-1]:.2f} s", flush=True)
