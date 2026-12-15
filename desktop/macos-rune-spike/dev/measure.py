#!/usr/bin/env python3
"""Real-GPU measurements of the Rune demo on this Mac (Apple Silicon, macOS, Rune's Metal backend).

Run through dev/measure.sh, which sets the environment (env.sh). Each run opens one window,
inactive (RUNE_OPEN_INACTIVE=1, so it never takes focus), measures, and kills it. Results are
appended as JSON lines to results/measure.jsonl.

    measure.py memory|startup|rows|anim|spring|scroll|idle|instances|fields [--size WxH] [--runs N]

Definitions:
- memory: `footprint` (phys_footprint, what Activity Monitor calls Memory) and RSS from ps, after
  the window has settled (3 s).
- startup: wall time from spawn to Rune's first encoded frame (App::on_frame_encoded), and the
  process CPU time (getrusage) at that frame.
- rows: CPU from a one-row SQLite change in the 1,000-row task list to the last frame it caused.
- anim/spring/scroll: drawn frames per second and process CPU over the window (frame log).
- idle: CPU and idle wake-ups per second from `top` after the window settles.
"""
import json, os, shutil, signal, sqlite3, statistics, subprocess, sys, time

SPIKE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUILD = os.environ["SPIKE_BUILD"]
BIN = os.path.join(os.environ["CARGO_TARGET_DIR"], "release")
RUN = os.path.join(BUILD, "run", "measure")
OUT = os.path.join(SPIKE, "results", "measure.jsonl")
sys.path.insert(0, os.path.join(SPIKE, "dev"))
import rune_inspect  # noqa: E402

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
    """A task database with `rows` tasks (the demo seeds 6), prepared once."""
    path = os.path.join(RUN, f"tasks-{rows}.db")
    if os.path.exists(path):
        return path
    seed = os.path.join(RUN, "seed.db")
    for f in (seed, seed + "-wal", seed + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    p = spawn("demo", {"DEMO_DB": seed, "DEMO_NATIVE": "0"})
    time.sleep(4)
    kill(p)
    c = sqlite3.connect(seed)
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    n0 = c.execute("SELECT count(*) FROM tasks").fetchone()[0]
    for i in range(n0, rows):
        c.execute("INSERT INTO tasks (title, position) VALUES (?, ?)", (f"Task number {i + 1}", i + 1))
    c.execute("UPDATE ui_state SET tab = 'tasks' WHERE id = 1")
    c.commit()
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.close()
    shutil.copy(seed, path)
    return path


def fresh_db(rows, tag):
    src = prep_db(rows)
    dst = os.path.join(RUN, f"run-{tag}.db")
    for f in (dst, dst + "-wal", dst + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    shutil.copy(src, dst)
    return dst


def spawn(app, env, size="1000x760", frames=None, sock=None):
    e = dict(os.environ)
    e.update({"RUNE_OPEN_INACTIVE": "1", "DEMO_SIZE": size})
    e.update(env)
    if frames:
        e["DEMO_FRAMES"] = frames
    exe = os.path.join(BIN, "rune-demo" if app == "demo" else "rune-min")
    args = [exe]
    if sock:
        args += ["--inspect-socket", sock]
    return subprocess.Popen(args, env=e, cwd=RUN, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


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


def read_frames(path):
    recs = []
    if os.path.exists(path):
        with open(path) as f:
            for line in f:
                try:
                    recs.append(json.loads(line))
                except json.JSONDecodeError:
                    pass
    return recs


def window_stats(recs, t0, t1):
    fr = [r for r in recs if "seq" in r and t0 <= r["epoch"] <= t1]
    drawn = [r for r in fr if r["outcome"] == "Drawn"]
    if len(fr) < 2:
        return {"frames": len(fr)}
    dt = fr[-1]["epoch"] - fr[0]["epoch"]
    cpu = (fr[-1]["cpu_us"] - fr[0]["cpu_us"]) / 1000
    upd = [r["update_ms"] for r in drawn if r.get("update_ms") is not None]
    enc = [r["encode_ms"] for r in drawn if r.get("encode_ms") is not None]
    hz = [r["hz"] for r in drawn if r.get("hz")]
    return {
        "seconds": round(dt, 3), "drawn": len(drawn), "fps": round(len(drawn) / dt, 1) if dt else None,
        "cpu_ms": round(cpu, 1), "cpu_pct": round(100 * cpu / 1000 / dt, 1) if dt else None,
        "cpu_ms_per_frame": round(cpu / len(drawn), 2) if drawn else None,
        "update_ms_median": round(statistics.median(upd), 2) if upd else None,
        "encode_ms_median": round(statistics.median(enc), 2) if enc else None,
        "display_hz": round(statistics.median(hz), 1) if hz else None,
    }


def m_memory(size, runs):
    for app, tag, env in [("min", "minimal", {}), ("demo", "tasks-1000", {"DEMO_TAB": "tasks", "DEMO_NATIVE": "0"}),
                          ("demo", "tasks-1000-native", {"DEMO_TAB": "tasks", "DEMO_NATIVE_TASKS": "1", "DEMO_FIELDS": "0"})]:
        vals = []
        for i in range(runs):
            if app == "demo":
                env = dict(env, DEMO_DB=fresh_db(1000, "mem"))
            p = spawn(app, env, size)
            time.sleep(3.5)
            fp, raw = footprint(p.pid)
            vals.append({"footprint_mb": round(fp, 1) if fp else None, "rss_mb": round(rss_mb(p.pid), 1), "threads": threads(p.pid)})
            if i == 0:
                with open(os.path.join(SPIKE, "results", f"footprint-{tag}-{size}.txt"), "w") as f:
                    f.write(raw)
            kill(p)
            time.sleep(0.5)
        emit({"kind": "memory", "app": tag, "size": size, "runs": vals,
              "footprint_min": min(v["footprint_mb"] for v in vals), "footprint_median": statistics.median(v["footprint_mb"] for v in vals),
              "rss_min": min(v["rss_mb"] for v in vals), "rss_median": statistics.median(v["rss_mb"] for v in vals)})


def m_instances(size, runs):
    for app, tag in [("min", "minimal"), ("demo", "tasks-1000")]:
        ps = []
        for i in range(3):
            env = {} if app == "min" else {"DEMO_TAB": "tasks", "DEMO_NATIVE": "0", "DEMO_DB": fresh_db(1000, f"inst{i}")}
            ps.append(spawn(app, env, size))
            time.sleep(3.5)
        vals = [{"footprint_mb": round(footprint(p.pid)[0], 1), "rss_mb": round(rss_mb(p.pid), 1)} for p in ps]
        for p in ps:
            kill(p)
        emit({"kind": "instances", "app": tag, "size": size, "per_instance": vals})
        time.sleep(1)


def m_startup(size, runs):
    for app, tag, env in [("min", "minimal", {}), ("demo", "tasks-1000", {"DEMO_TAB": "tasks", "DEMO_NATIVE": "0"})]:
        vals = []
        for i in range(runs):
            fl = os.path.join(RUN, f"frames-start-{i}.jsonl")
            if os.path.exists(fl):
                os.remove(fl)
            e = dict(env)
            if app == "demo":
                e["DEMO_DB"] = fresh_db(1000, "start")
            # Both apps log their frames (DEMO_FRAMES): the first Drawn frame's time and process CPU.
            t0 = time.time()
            p = spawn(app, e, size, frames=fl)
            time.sleep(2.5)
            kill(p)
            recs = [r for r in read_frames(fl) if "seq" in r]
            first = next((r for r in recs if r["outcome"] == "Drawn"), None)
            if first:
                vals.append({"wall_ms": round((first["epoch"] - t0) * 1000, 1), "cpu_ms": round(first["cpu_us"] / 1000, 1)})
            time.sleep(0.5)
        if vals:
            emit({"kind": "startup", "app": tag, "size": size, "runs": vals,
                  "wall_min": min(v["wall_ms"] for v in vals), "wall_median": statistics.median(v["wall_ms"] for v in vals),
                  "cpu_min": min(v["cpu_ms"] for v in vals), "cpu_median": statistics.median(v["cpu_ms"] for v in vals)})


def m_rows(size, runs):
    fl = os.path.join(RUN, "frames-rows.jsonl")
    if os.path.exists(fl):
        os.remove(fl)
    p = spawn("demo", {"DEMO_TAB": "tasks", "DEMO_NATIVE": "0", "DEMO_DB": fresh_db(1000, "rows"), "DEMO_AUTO": "rows", "DEMO_AUTO_PERIOD": "1.0"}, size, frames=fl)
    time.sleep(3 + runs * 1.0)
    kill(p)
    recs = read_frames(fl)
    marks = [r for r in recs if r.get("mark") == "row"]
    per = []
    for m in marks:
        after = [r for r in recs if "seq" in r and m["epoch"] <= r["epoch"] <= m["epoch"] + 0.5]
        if after:
            per.append({"cpu_ms": round((after[-1]["cpu_us"] - m["cpu_us"]) / 1000, 2), "frames": len([a for a in after if a["outcome"] == "Drawn"]),
                        "update_ms": [a.get("update_ms") for a in after if a["outcome"] == "Drawn"][:3]})
    if per:
        cpus = [x["cpu_ms"] for x in per]
        emit({"kind": "rows", "size": size, "changes": per, "cpu_min": min(cpus), "cpu_median": statistics.median(cpus)})


def m_anim(size, runs, mode):
    env = {"DEMO_TAB": "visual", "DEMO_NATIVE": "0"}
    if mode == "anim":
        env["DEMO_SPIN"] = "1"
    elif mode == "anim-noblur":
        env.update({"DEMO_SPIN": "1", "DEMO_NOBLUR": "1"})
    elif mode == "spring":
        env.update({"DEMO_AUTO": "spring", "DEMO_AUTO_PERIOD": "1.0"})
    for i in range(runs):
        fl = os.path.join(RUN, f"frames-{mode}.jsonl")
        if os.path.exists(fl):
            os.remove(fl)
        e = dict(env, DEMO_DB=fresh_db(1000, "anim"))
        p = spawn("demo", e, size, frames=fl)
        time.sleep(7)
        kill(p)
        recs = read_frames(fl)
        if mode == "spring":
            marks = [r for r in recs if r.get("mark") == "spring"]
            per = [window_stats(recs, m["epoch"], m["epoch"] + 0.6) for m in marks]
            emit({"kind": "spring", "size": size, "run": i, "per_spring": per})
        else:
            t1 = recs[-1]["epoch"] if recs else 0
            emit({"kind": mode, "size": size, "run": i, **window_stats(recs, t1 - 4.0, t1)})


def m_scroll(size, runs):
    for i in range(runs):
        fl = os.path.join(RUN, "frames-scroll.jsonl")
        sock = os.path.join(RUN, "inspect.sock")
        for f in (fl, sock):
            if os.path.exists(f):
                os.remove(f)
        p = spawn("demo", {"DEMO_TAB": "big", "DEMO_NATIVE": "0", "DEMO_DB": fresh_db(1000, "scroll")}, size, frames=fl, sock=sock)
        time.sleep(3)
        w, h = (int(x) for x in size.split("x"))
        t0 = time.time()
        try:
            r, _ = rune_inspect.call(sock, "input", {"events": [{"type": "scroll", "x": w // 2, "y": h // 2, "dx": 0, "dy": 3000, "dur": 2000}]}, timeout=30)
        except Exception as ex:  # noqa: BLE001
            r = {"error": str(ex)}
        time.sleep(2.5)
        kill(p)
        recs = read_frames(fl)
        emit({"kind": "scroll", "size": size, "run": i, "inspect": str(r)[:200], **window_stats(recs, t0, t0 + 2.0)})


def m_idle(size, runs):
    for app, tag, env in [("min", "minimal", {}), ("demo", "tasks-1000", {"DEMO_TAB": "tasks", "DEMO_NATIVE": "0"})]:
        if app == "demo":
            env = dict(env, DEMO_DB=fresh_db(1000, "idle"))
        p = spawn(app, env, size)
        time.sleep(5)
        out = subprocess.run(["top", "-l", "4", "-s", "3", "-pid", str(p.pid), "-stats", "pid,cpu,idlew,threads"], capture_output=True, text=True, timeout=60).stdout
        rows = [l.split() for l in out.splitlines() if l.strip().startswith(str(p.pid))]
        kill(p)
        # top's first sample has no interval; idlew is a count since the previous sample (3 s).
        samples = [{"cpu_pct": float(r[1]), "idle_wakeups_per_s": round(int(r[2].rstrip("+")) / 3, 1)} for r in rows[1:]]
        emit({"kind": "idle", "app": tag, "size": size, "samples": samples})


def m_fields(size, runs):
    """Per-field cost: the Many tab with 1, 20 and 200 hosted fields (and Rune-drawn)."""
    for n in (1, 20, 200):
        for native in (True, False):
            env = {"DEMO_TAB": "many", "DEMO_FIELDS": str(n), "DEMO_DB": fresh_db(1000, "fields")}
            if not native:
                env["DEMO_MANY_RUNE"] = "1"
            fl = os.path.join(RUN, "frames-fields.jsonl")
            if os.path.exists(fl):
                os.remove(fl)
            t0 = time.time()
            p = spawn("demo", env, size, frames=fl)
            time.sleep(4)
            fp, _ = footprint(p.pid)
            recs = read_frames(fl)
            first = next((r for r in recs if r.get("outcome") == "Drawn"), None)
            fl2 = recs[-1]["epoch"] if recs else 0
            kill(p)
            emit({"kind": "fields", "n": n, "native": native, "size": size, "footprint_mb": round(fp, 1) if fp else None,
                  "first_frame_wall_ms": round((first["epoch"] - t0) * 1000, 1) if first else None,
                  "first_frame_cpu_ms": round(first["cpu_us"] / 1000, 1) if first else None, "views": threads(p.pid) if False else None})
            time.sleep(0.5)


if __name__ == "__main__":
    what = sys.argv[1]
    size = "1000x760"
    runs = 5
    a = sys.argv[2:]
    if "--size" in a:
        size = a[a.index("--size") + 1]
    if "--runs" in a:
        runs = int(a[a.index("--runs") + 1])
    {"memory": m_memory, "instances": m_instances, "startup": m_startup, "rows": m_rows, "scroll": m_scroll, "idle": m_idle,
     "fields": m_fields,
     "anim": lambda s, r: m_anim(s, r, "anim"), "anim-noblur": lambda s, r: m_anim(s, r, "anim-noblur"),
     "spring": lambda s, r: m_anim(s, r, "spring")}[what](size, runs)
