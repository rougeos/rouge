"""T075, throwaway (branch kit/t075-ab, never merged): the accessibility A/B on a hosted runner.

    python3 tests/bench/a11y_ab.py BUNDLE OUTDIR ROUNDS   (inside a headless session, from kit/)

Three variants, interleaved, ROUNDS rounds: `on` (the session as tests/lib/session.sh makes it:
the AT-SPI bus up, IsEnabled true), `idle` (the bus up, IsEnabled false before the app starts),
`none` (the app reaches no session bus at all). For each first visit to six heavy entries of the
canvas built as a production bundle: press to frame (the app's trace), the drawing thread's CPU
time and the whole process's from the press to 1.5 s after (schedstat, ns), and the number of
nodes in the inspect tree (to see that it is whole without the accessibility adapter).
"""
import json, os, signal, statistics, subprocess, sys, time

KIT = os.getcwd()
sys.path.insert(0, os.path.join(KIT, "tests", "bench"))
import switch as sw  # noqa: E402

bundle, root, rounds = sys.argv[1], sys.argv[2], int(sys.argv[3])
ENTRIES = ["BounceLists", "BigListScreen", "BigListTemplateScreen", "BarInsets", "Bar", "Compare"]
VARIANTS = os.environ.get("AB_VARIANTS", "on,idle,none").split(",")
# A variant is ACCESSIBILITY or BUILD-ACCESSIBILITY, BUILD being prod (the bundle), dev (dev mode,
# hot reload, our source positions) or devnosrc (dev mode without them, KIT_NO_SRC).


def cpu_ns(pid, tid=None):
    """CPU time of one thread, or of every thread of the process, in ns."""
    tids = [tid] if tid else os.listdir(f"/proc/{pid}/task")
    t = 0
    for x in tids:
        try:
            t += int(open(f"/proc/{pid}/task/{x}/schedstat").read().split()[0])
        except (OSError, ValueError):
            pass
    return t


def count(n):
    return 1 + sum(count(c) for c in n.get("children", []))


def a11y(enabled):
    return subprocess.run(["gdbus", "call", "--session", "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus",
                           "--method", "org.freedesktop.DBus.Properties.Set", "org.a11y.Status", "IsEnabled",
                           "<true>" if enabled else "<false>"], capture_output=True, text=True).returncode == 0


def one(variant, out):
    os.makedirs(out, exist_ok=True)
    build, variant = variant.split("-") if "-" in variant else ("prod", variant)
    env = dict(os.environ, KIT_TRACE="1", KIT_CANVAS_DARK="0", KIT_INSPECT=os.path.join(out, "inspect.sock"),
               XDG_STATE_HOME=os.path.join(out, "state"), KIT_CANVAS_MODE="")
    if build in ("devnosrc", "devreactnosrc"):
        env["KIT_NO_SRC"] = "1"
    if build in ("devreact", "devreactnosrc"):
        env["KIT_REACT_PROD"] = "1"
    if variant == "none":
        env["DBUS_SESSION_BUS_ADDRESS"] = "unix:path=" + os.path.join(out, "no-such-bus")
        env.pop("AT_SPI_BUS_ADDRESS", None)
    else:
        a11y(variant == "on")
    log = open(os.path.join(out, "canvas.log"), "w")
    cmd = (["node", os.path.join(KIT, "packages", "react", "node", "cli.mjs"), "start", "--bundle", bundle, "--size", "1280x800"]
           if build == "prod" else ["node", os.path.join(KIT, "packages", "canvas", "node", "cli.mjs"), "dev", os.path.join(KIT, "apps", "canvas")])
    p = subprocess.Popen(cmd, cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    c = sw.Canvas(out)
    rows = []
    try:
        for _ in range(300):
            if os.path.exists(c.sock) and '"first-frame"' in open(c.log).read():
                break
            time.sleep(0.1)
        time.sleep(1)
        if round_no[0] == 0:
            print(variant if build == "prod" else build, "react build:", [l.strip()[:200] for l in open(c.log) if "react-build" in l][:1], flush=True)
        ids = c.entries(None)
        c.press(next(i for i in ids if i.endswith("#Radii")))
        time.sleep(2)
        pid = p.pid  # node itself (cli.mjs start runs the window in this process; its main thread draws)
        for name in ENTRIES:
            eid = next(i for i in ids if i.endswith("#" + name))
            c.idle()
            time.sleep(2.0)
            wall = time.time() * 1000
            m0, a0 = cpu_ns(pid, str(pid)), cpu_ns(pid)
            c.press(eid)
            time.sleep(1.5)
            m1, a1 = cpu_ns(pid, str(pid)), cpu_ns(pid)
            tr = [t for t in c.traces(0) if abs(t["at"] - wall) < 1000]
            tr = min(tr, key=lambda t: abs(t["at"] - wall)) if tr else None
            rows.append({"entry": name, "toFrame": tr["totalMs"] if tr else None, "renderMs": tr["renderMs"] if tr else None, "mainMs": (m1 - m0) / 1e6,
                         "allMs": (a1 - a0) / 1e6, "nodes": count(c.call({"op": "tree"}))})
    finally:
        subprocess.run(["swaymsg", "kill"], capture_output=True)
        try:
            p.wait(20)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
    return rows


def load():
    a = open("/proc/stat").readline().split()[1:]
    return [int(x) for x in a]


res = {v: [] for v in VARIANTS}
round_no = [0]
for r in range(rounds):
    round_no[0] = r
    for v in VARIANTS:
        s0 = load()
        rows = one(v, os.path.join(root, f"{v}-{r}"))
        s1 = load()
        d = [b - a for a, b in zip(s0, s1)]
        busy = (sum(d) - d[3] - d[4]) / max(sum(d), 1) * os.cpu_count()
        print(f"round {r} {v}: load1 {os.getloadavg()[0]:.2f}, busy cpus {busy:.2f} (the app's own included)", flush=True)
        res[v] += rows

print(f"\n{os.uname().machine}, {os.cpu_count()} cpus, {rounds} rounds; medians, ms (drawing thread and whole process: CPU from the press to 1.5 s after)")
print(f"{'entry':24}" + "".join(f"{v + ' frame':>12}{v + ' draw':>11}{v + ' proc':>11}{v + ' nodes':>11}" for v in VARIANTS))
for name in ENTRIES:
    line = f"{name:24}"
    for v in VARIANTS:
        rs = [x for x in res[v] if x["entry"] == name]
        med = lambda k: statistics.median([x[k] for x in rs if x[k] is not None] or [float("nan")])
        line += f"{med('toFrame'):12.1f}{med('mainMs'):11.1f}{med('allMs'):11.1f}{med('nodes'):11.0f}"
    print(line)
print("\nReact's render, medians, ms: " + "  ".join(VARIANTS))
for name in ENTRIES:
    print(f"{name:24}" + "".join(f"{statistics.median([x['renderMs'] for x in res[v] if x['entry'] == name and x['renderMs'] is not None] or [float('nan')]):12.1f}" for v in VARIANTS))
json.dump(res, open(os.path.join(root, "a11y-ab.json"), "w"), indent=1)
