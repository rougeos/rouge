#!/usr/bin/env python3
"""Measurements of the NSH demo on this Mac, the same measures as the Rune job's dev/measure.py.

Run through dev/measure.sh, which sets the environment (env.sh). Each run opens one window as a
regular app that never activates (our inserted library, AXI_INACTIVE=1, the equivalent of Rune's
RUNE_OPEN_INACTIVE), measures and kills it. Results are appended as JSON lines to
results/measure.jsonl.

    measure.py memory|instances|startup|idle|fields|all [--size WxH] [--runs N]

Definitions (as the Rune job's):
- memory: `footprint` (phys_footprint, what Activity Monitor calls Memory) and RSS from ps, after
  the window has settled (3.5 s).
- startup: wall time from spawn to the first frame with the app's content, and the process CPU
  time (getrusage) at that point. NSH has no frame log; the inserted library's run-loop observer
  (AXI_FIRST_FRAME) notes the first main-loop pass, after Core Animation's commit, at which a
  window holds mounted NSH views. That is the commit of the first frame with content; Rune's was
  its first encoded frame.
- idle: CPU and idle wake-ups per second from `top` after the window settles.
- fields: footprint of the Fields tab with N AppKit text fields against N drawn boxes.

The inserted library (about 0.5 MB of code, no work after launch in this mode) is loaded in every
run, so it adds the same small amount to every number.
"""
import json, os, shutil, signal, sqlite3, statistics, subprocess, sys, time

SPIKE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUILD = os.environ["SPIKE_BUILD"]
RUN = os.path.join(BUILD, "run", "measure")
OUT = os.path.join(SPIKE, "results", "measure.jsonl")
APPS = {
    "demo": os.path.join(BUILD, "out", "nshdemo.app", "Contents", "MacOS", "nshdemo"),
    "min": os.path.join(BUILD, "out-minimal", "nshmin.app", "Contents", "MacOS", "nshmin"),
}
INJECT = os.path.join(BUILD, "bin", "libaxinject.dylib")
HOME = os.path.join(BUILD, "home")

os.makedirs(RUN, exist_ok=True)


def loadavg():
    return [round(x, 2) for x in os.getloadavg()]


def emit(rec):
    rec["load"] = loadavg()
    rec["time"] = time.strftime("%Y-%m-%dT%H:%M:%S")
    with open(OUT, "a") as f:
        f.write(json.dumps(rec) + "\n")
    print(json.dumps(rec))


def prep_db(rows):
    """A task database with `rows` tasks, the demo's schema, prepared once."""
    path = os.path.join(RUN, f"tasks-{rows}.db")
    if os.path.exists(path):
        return path
    c = sqlite3.connect(path)
    c.execute("CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0, position INTEGER NOT NULL DEFAULT 0)")
    c.executemany("INSERT INTO tasks (title, position) VALUES (?, ?)", [(f"Task number {i + 1}", i + 1) for i in range(rows)])
    c.commit()
    c.close()
    return path


def fresh_db(rows, tag):
    src = prep_db(rows)
    dst = os.path.join(RUN, f"run-{tag}.db")
    for f in (dst, dst + "-wal", dst + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    shutil.copy(src, dst)
    return dst


def spawn(app, env, size="1000x760", first_frame=None):
    e = dict(os.environ)
    e.update({"HOME": HOME, "DEMO_SIZE": size, "AXI_INACTIVE": "1", "DYLD_INSERT_LIBRARIES": INJECT,
              "AXI_T0": repr(time.time())})
    e.update(env)
    if first_frame:
        e["AXI_FIRST_FRAME"] = first_frame
    return subprocess.Popen([APPS[app]], env=e, cwd=RUN, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def kill(p):
    if p.poll() is None:
        p.send_signal(signal.SIGTERM)
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()


def footprint(pid):
    out = subprocess.run(["footprint", "-p", str(pid)], capture_output=True, text=True, timeout=60).stdout
    mb = None
    for line in out.splitlines():
        if "phys_footprint:" in line and mb is None:
            v = line.split("phys_footprint:")[1].strip().split()
            num, unit = float(v[0]), v[1] if len(v) > 1 else "KB"
            mb = num / 1024 if unit.upper().startswith("KB") else num if unit.upper().startswith("MB") else num * 1024
    return mb, out


def rss_mb(pid):
    out = subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    return int(out) / 1024 if out else None


def threads(pid):
    out = subprocess.run(["ps", "-M", "-p", str(pid)], capture_output=True, text=True).stdout
    return max(0, len(out.splitlines()) - 1)


def scrub(text):
    """footprint's report names the executable's path: keep only what is below the build folder."""
    return text.replace(BUILD, "<build>").replace(os.path.expanduser("~"), "<home>")


CASES = [
    ("min", "minimal", lambda tag: {}),
    ("demo", "tasks-1000", lambda tag: {"DEMO_TAB": "tasks", "APP_DB": fresh_db(1000, tag)}),
    ("demo", "tasks-1000-nofield", lambda tag: {"DEMO_TAB": "tasks", "DEMO_TASK_FIELD": "0", "APP_DB": fresh_db(1000, tag)}),
]


def m_memory(size, runs):
    for app, tag, envf in CASES:
        vals = []
        for i in range(runs):
            p = spawn(app, envf("mem"), size)
            time.sleep(3.5)
            fp, raw = footprint(p.pid)
            vals.append({"footprint_mb": round(fp, 1) if fp else None, "rss_mb": round(rss_mb(p.pid), 1), "threads": threads(p.pid)})
            if i == 0:
                with open(os.path.join(SPIKE, "results", f"footprint-{tag}-{size}.txt"), "w") as f:
                    f.write(scrub(raw))
            kill(p)
            time.sleep(0.5)
        emit({"kind": "memory", "app": tag, "size": size, "runs": vals,
              "footprint_min": min(v["footprint_mb"] for v in vals), "footprint_median": statistics.median(v["footprint_mb"] for v in vals),
              "rss_min": min(v["rss_mb"] for v in vals), "rss_median": statistics.median(v["rss_mb"] for v in vals)})


def m_instances(size, runs):
    for app, tag, envf in CASES[:2]:
        ps = []
        for i in range(3):
            ps.append(spawn(app, envf(f"inst{i}"), size))
            time.sleep(3.5)
        vals = [{"footprint_mb": round(footprint(p.pid)[0], 1), "rss_mb": round(rss_mb(p.pid), 1)} for p in ps]
        for p in ps:
            kill(p)
        emit({"kind": "instances", "app": tag, "size": size, "per_instance": vals})
        time.sleep(1)


def m_startup(size, runs):
    for app, tag, envf in CASES[:2]:
        vals = []
        for i in range(runs):
            fl = os.path.join(RUN, f"first-frame-{i}.jsonl")
            if os.path.exists(fl):
                os.remove(fl)
            p = spawn(app, envf("start"), size, first_frame=fl)
            time.sleep(2.5)
            kill(p)
            if os.path.exists(fl):
                with open(fl) as f:
                    rec = json.loads(f.readline())
                vals.append(rec)
            time.sleep(0.5)
        if vals:
            emit({"kind": "startup", "app": tag, "size": size, "runs": vals,
                  "wall_min": min(v["wall_ms"] for v in vals), "wall_median": statistics.median(v["wall_ms"] for v in vals),
                  "cpu_min": min(v["cpu_ms"] for v in vals), "cpu_median": statistics.median(v["cpu_ms"] for v in vals)})


def m_idle(size, runs):
    for app, tag, envf in CASES[:2]:
        p = spawn(app, envf("idle"), size)
        time.sleep(5)
        out = subprocess.run(["top", "-l", "4", "-s", "3", "-pid", str(p.pid), "-stats", "pid,cpu,idlew,threads"], capture_output=True, text=True, timeout=60).stdout
        rows = [l.split() for l in out.splitlines() if l.strip().startswith(str(p.pid))]
        kill(p)
        # top's first sample has no interval; idlew is a count since the previous sample (3 s).
        samples = [{"cpu_pct": float(r[1]), "idle_wakeups_per_s": round(int(r[2].rstrip("+")) / 3, 1)} for r in rows[1:]]
        emit({"kind": "idle", "app": tag, "size": size, "samples": samples})


def m_fields(size, runs):
    """Per-field cost: the Fields tab with 0 (drawn boxes) and N AppKit text fields."""
    for n in (20, 200):
        for native in (True, False):
            vals = []
            for i in range(runs):
                env = {"DEMO_TAB": "fields", "DEMO_FIELDS": str(n) if native else "0", "DEMO_FIELDS_BOXES": str(n), "APP_DB": fresh_db(1000, "fields")}
                p = spawn("demo", env, size)
                time.sleep(4)
                fp, _ = footprint(p.pid)
                vals.append(round(fp, 1) if fp else None)
                kill(p)
                time.sleep(0.5)
            emit({"kind": "fields", "n": n, "native": native, "size": size, "footprint_runs": vals,
                  "footprint_min": min(vals), "footprint_median": statistics.median(vals)})


if __name__ == "__main__":
    what = sys.argv[1]
    size = "1000x760"
    runs = 5
    a = sys.argv[2:]
    if "--size" in a:
        size = a[a.index("--size") + 1]
    if "--runs" in a:
        runs = int(a[a.index("--runs") + 1])
    table = {"memory": m_memory, "instances": m_instances, "startup": m_startup, "idle": m_idle, "fields": m_fields}
    for name in (table if what == "all" else [what]):
        table[name](size, runs)
