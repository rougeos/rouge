#!/usr/bin/env python3
"""Uniform benchmark of the UI framework candidates (Q67). Runs inside one Linux machine, in one
headless sway session (desktop/bench/session.sh), and writes one JSON line per sample.

    desktop/bench/bench.py startup|memory|rows|anim [--apps a,b] [--configs default,single]
                           [--size 800x600] [--runs 15] [--out FILE]

Definitions (see README.md):
- first frame: sway's IPC "window new" event for the launched process, which sway sends when the
  toplevel maps, i.e. on the first wl_surface commit with a buffer attached;
- start time: wall time from just before fork/exec to receiving that event;
- CPU at first frame: utime+stime of the whole process from /proc/<pid>/stat (clock ticks,
  includes exited threads) and the sum of /proc/<pid>/task/*/schedstat run time (ns, live
  threads), read on receipt of the event;
- memory: /proc/<pid>/smaps_rollup (RSS, PSS, USS = Private_Clean + Private_Dirty) and VmHWM,
  3 s after the first frame;
- idle: CPU time and context switches (voluntary + involuntary, summed over threads) over 10 s.
"""
import argparse, json, os, signal, socket, sqlite3, shutil, struct, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
BB = os.environ.get("BENCH_BUILD", os.path.join(REPO, "build", "bench"))
BIN = os.path.join(BB, "bin", "stripped")
REACT = os.path.join(BB, "react")
SCRATCH = os.environ.get("BENCH_SCRATCH", "/tmp/bench-scratch")
NODE = os.environ.get("BENCH_NODE", "/opt/node-v26.15.0/bin/node")
BUN = os.environ.get("BENCH_BUN", "/opt/bun-v1.4.5/bun")
HZ = os.sysconf("SC_CLK_TCK")
PIN_CPU = os.environ.get("BENCH_PIN_CPU", "3")

# ----------------------------------------------------------------------------------------------
# Candidates. "db" names the template database (prepared by `prep`), "tab" how the task screen is
# selected. Each entry: (argv, env).


def apps(db=None, tab="tasks"):
    d = db or ""
    return {
        "gtk-min": ([f"{BIN}/gtk-min"], {"GSK_RENDERER": "cairo"}),
        "calculator": (["dbus-run-session", "--", "gnome-calculator"], {"GSK_RENDERER": "cairo"}),
        "xilem-min": ([f"{BIN}/xilem-min"], {"KIT_RENDERER": "cpu"}),
        "xilem-tasks": ([f"{BIN}/xilem-demo"], {"KIT_RENDERER": "cpu", "KIT_DB": d}),
        "gpui-min": ([f"{BIN}/gpui-min"], {}),
        "gpui-tasks": ([f"{BIN}/gpui-demo"], {"SPIKE_TAB": "tasks", "SPIKE_DB": d}),
        "dioxus-min": ([f"{BIN}/dioxus-min"], {"ROUGE_RENDERER": "cpu"}),
        "dioxus-tasks": ([f"{BIN}/dioxus-demo", "--tab", tab, "--db", d], {"ROUGE_RENDERER": "cpu"}),
        "react-node-min": ([NODE, f"{REACT}/dist/hello.mjs"], {"NODE_ENV": "production"}),
        "react-node-tasks": ([NODE, f"{REACT}/dist/rows.mjs"], {"NODE_ENV": "production", "APP_DB": d}),
        "react-bun-min": ([BUN, f"{REACT}/dist/hello.mjs"], {"NODE_ENV": "production"}),
        "react-bun-tasks": ([BUN, f"{REACT}/dist/rows.mjs"], {"NODE_ENV": "production", "APP_DB": d}),
        "react-qjs-min": ([f"{BIN}/qjs-host", f"{REACT}/dist-qjs/hello.mjs"], {}),
        "react-qjs-tasks": ([f"{BIN}/qjs-host", f"{REACT}/dist-qjs/rows.mjs"], {"APP_DB": d}),
    }


ALL = list(apps().keys())
TASK_APPS = [a for a in ALL if a.endswith("-tasks")]
# The family whose task template database a task app uses (all React hosts share one schema,
# but node:sqlite, bun:sqlite and rusqlite each open it the same way).
DB_FAMILY = {"xilem-tasks": "xilem", "gpui-tasks": "gpui", "dioxus-tasks": "dioxus",
             "react-node-tasks": "react", "react-bun-tasks": "react", "react-qjs-tasks": "react"}

CONFIGS = {
    # As shipped, with the CPU renderer selected where there is a choice.
    "default": ([], {}),
    # Whole process pinned to one CPU: vello_cpu then sizes its pool from
    # available_parallelism() = 1 and uses its single-threaded dispatcher; lavapipe is told to
    # render on the calling thread; glibc keeps one malloc arena.
    "single": (["taskset", "-c", PIN_CPU], {"MALLOC_ARENA_MAX": "1", "LP_NUM_THREADS": "0"}),
}

# ----------------------------------------------------------------------------------------------
# sway IPC


class Sway:
    def __init__(self):
        self.path = os.environ["SWAYSOCK"]
        self.cmd = self._connect()
        self.ev = self._connect()
        self._send(self.ev, 2, json.dumps(["window"]))
        assert json.loads(self._recv(self.ev)[1])["success"]
        self.ev.setblocking(False)
        self.buf = b""

    def _connect(self):
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.connect(self.path)
        return s

    @staticmethod
    def _send(s, t, payload=""):
        p = payload.encode()
        s.sendall(b"i3-ipc" + struct.pack("=II", len(p), t) + p)

    @staticmethod
    def _recv(s):
        def exact(n):
            b = b""
            while len(b) < n:
                c = s.recv(n - len(b))
                if not c:
                    raise EOFError
                b += c
            return b
        h = exact(14)
        n, t = struct.unpack("=II", h[6:])
        return t, exact(n).decode()

    def tree(self):
        self._send(self.cmd, 4)
        return json.loads(self._recv(self.cmd)[1])

    def run(self, command):
        self._send(self.cmd, 0, command)
        return json.loads(self._recv(self.cmd)[1])

    def drain(self):
        try:
            while True:
                c = self.ev.recv(65536)
                if not c:
                    break
        except BlockingIOError:
            pass
        self.buf = b""

    def wait_new(self, timeout):
        """Next 'window new' event: (receipt time, container)."""
        end = time.monotonic() + timeout
        self.ev.settimeout(0.05)
        try:
            while time.monotonic() < end:
                while len(self.buf) >= 14:
                    n, t = struct.unpack("=II", self.buf[6:14])
                    if len(self.buf) < 14 + n:
                        break
                    body, self.buf = self.buf[14:14 + n], self.buf[14 + n:]
                    e = json.loads(body)
                    if e.get("change") == "new":
                        return time.monotonic(), e["container"]
                try:
                    c = self.ev.recv(65536)
                    if c:
                        self.buf += c
                except socket.timeout:
                    pass
        finally:
            self.ev.setblocking(False)
        return None, None

    def window_of(self, pid):
        def walk(n):
            if n.get("pid") == pid:
                return n
            for c in n.get("nodes", []) + n.get("floating_nodes", []):
                r = walk(c)
                if r:
                    return r
        return walk(self.tree())


# ----------------------------------------------------------------------------------------------
# /proc readers


def loadavg():
    return open("/proc/loadavg").read().split()[:3]


def cpu_ticks(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return int(f[11]) + int(f[12])  # utime, stime (fields 14, 15)


def cpu_ns_threads(pid):
    tot = 0
    for t in os.listdir(f"/proc/{pid}/task"):
        try:
            tot += int(open(f"/proc/{pid}/task/{t}/schedstat").read().split()[0])
        except (FileNotFoundError, ProcessLookupError):
            pass
    return tot


def ctx_switches(pid):
    tot = 0
    for t in os.listdir(f"/proc/{pid}/task"):
        try:
            for line in open(f"/proc/{pid}/task/{t}/status"):
                if "ctxt_switches" in line:
                    tot += int(line.split()[1])
        except (FileNotFoundError, ProcessLookupError):
            pass
    return tot


def mem(pid):
    r = {}
    for line in open(f"/proc/{pid}/smaps_rollup"):
        p = line.split()
        if p[0] in ("Rss:", "Pss:", "Private_Clean:", "Private_Dirty:", "Pss_Anon:", "Pss_File:", "Pss_Shmem:", "Swap:", "SwapPss:"):
            r[p[0][:-1]] = int(p[1])
    st = {}
    for line in open(f"/proc/{pid}/status"):
        k, v = line.split(":", 1)
        st[k] = v.split()[0] if v.split() else ""
    return {"rss_kb": r["Rss"], "pss_kb": r["Pss"], "uss_kb": r["Private_Clean"] + r["Private_Dirty"],
            "pss_anon_kb": r.get("Pss_Anon"), "pss_file_kb": r.get("Pss_File"), "pss_shmem_kb": r.get("Pss_Shmem"),
            "hwm_kb": int(st["VmHWM"]), "threads": int(st["Threads"]),
            "swap_kb": r.get("Swap", 0), "swap_pss_kb": r.get("SwapPss", 0)}


def libs(pid):
    s = set()
    for line in open(f"/proc/{pid}/maps"):
        p = line.split()
        if len(p) >= 6 and ".so" in p[5]:
            s.add(p[5])
    return sorted(s)


# ----------------------------------------------------------------------------------------------
# Launching


class Run:
    def __init__(self, sway, app, cfg, db=None, extra_env=None, tag="x", tab="tasks"):
        argv, env = apps(db, tab)[app]
        prefix, cenv = CONFIGS[cfg]
        e = dict(os.environ)
        e.update(env)
        e.update(cenv)
        e.update(extra_env or {})
        e["KIT_AGENT_NAME"] = f"bench-{tag}-{os.getpid()}"
        e["APP_TITLE"] = f"bench-{tag}"
        os.makedirs(SCRATCH, exist_ok=True)
        self.log = os.path.join(SCRATCH, f"{app}-{tag}.log")
        sway.drain()
        logf = open(self.log, "w")
        e["START_AT"] = str(int(time.time() * 1000))
        self.t0 = time.monotonic()
        self.p = subprocess.Popen(prefix + argv, env=e, stdout=logf, stderr=subprocess.STDOUT,
                                  stdin=subprocess.DEVNULL, start_new_session=True, cwd=SCRATCH)
        self.t1, self.con = sway.wait_new(60)
        if self.con is None:
            self.kill()
            raise RuntimeError(f"{app}: no window in 60 s; log tail: {open(self.log).read()[-600:]}")
        self.pid = self.con["pid"]
        self.cpu_ticks_ff = cpu_ticks(self.pid)
        self.cpu_ns_ff = cpu_ns_threads(self.pid)
        self.first_frame_ms = (self.t1 - self.t0) * 1000

    def kill(self):
        try:
            os.killpg(self.p.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(self.p.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            self.p.wait(5)


def emit(out, rec):
    rec["load"] = loadavg()
    rec["at"] = time.strftime("%Y-%m-%dT%H:%M:%S")
    line = json.dumps(rec)
    print(line, flush=True)
    with open(out, "a") as f:
        f.write(line + "\n")


def fresh_db(app, rows):
    fam = DB_FAMILY.get(app)
    if not fam:
        return None
    src = os.path.join(SCRATCH, "templates", f"{fam}-{rows}.db")
    dst = os.path.join(SCRATCH, "db", f"{app}-{time.monotonic_ns()}.db")
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    shutil.copy(src, dst)
    return dst


def cleanup_dbs():
    shutil.rmtree(os.path.join(SCRATCH, "db"), ignore_errors=True)


# ----------------------------------------------------------------------------------------------
# Template databases: each task app creates and seeds its own database on first start; we then
# select the task screen through its UI-state row and, for the 1,000-row variant, add rows.


def prep(sway, out):
    tdir = os.path.join(SCRATCH, "templates")
    os.makedirs(tdir, exist_ok=True)
    for fam, app in [("xilem", "xilem-tasks"), ("gpui", "gpui-tasks"), ("dioxus", "dioxus-tasks"), ("react", "react-node-tasks")]:
        path = os.path.join(tdir, f"{fam}-base.db")
        for f in (path, path + "-wal", path + "-shm"):
            if os.path.exists(f):
                os.remove(f)
        r = Run(sway, app, "default", db=path, tag="prep", extra_env={"SPIKE_SEED": "5"} if fam == "gpui" else None)
        time.sleep(3)
        r.kill()
        c = sqlite3.connect(path)
        c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        if fam == "xilem":
            c.execute("INSERT INTO ui_state (key, value) VALUES ('screen', 'tasks') "
                      "ON CONFLICT(key) DO UPDATE SET value = excluded.value")
        elif fam == "react":
            c.execute("""INSERT INTO ui_state (key, value) VALUES ('app.tab', '"tasks"') """
                      "ON CONFLICT(key) DO UPDATE SET value = excluded.value")
        elif fam == "dioxus":
            c.execute("UPDATE ui_state SET tab = 'tasks' WHERE id = 1")
        c.commit()
        cols = [r[1] for r in c.execute("PRAGMA table_info(tasks)")]
        n0 = c.execute("SELECT count(*) FROM tasks").fetchone()[0]
        c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        c.close()
        for rows in (0, 1000):
            dst = os.path.join(tdir, f"{fam}-{rows}.db")
            shutil.copy(path, dst)
            if rows:
                c = sqlite3.connect(dst)
                first = c.execute(f"SELECT {', '.join(cols)} FROM tasks ORDER BY id LIMIT 1").fetchone()
                proto = dict(zip(cols, first))
                for i in range(n0, rows):
                    row = dict(proto)
                    row.pop("id")
                    row["title"] = f"Task number {i + 1}"
                    if "position" in row:
                        row["position"] = i + 1
                    if "done" in row:
                        row["done"] = 0
                    c.execute(f"INSERT INTO tasks ({', '.join(row)}) VALUES ({', '.join('?' * len(row))})", list(row.values()))
                c.commit()
                c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
                c.close()
        emit(out, {"kind": "prep", "family": fam, "columns": cols, "seed_rows": n0})


# ----------------------------------------------------------------------------------------------
# Measurements


def m_startup(sway, out, app_list, cfgs, size, runs):
    for app in app_list:
        for cfg in cfgs:
            for i in range(runs + 1):  # run 0 warms caches and is recorded as such
                db = fresh_db(app, 0)
                try:
                    r = Run(sway, app, cfg, db=db, tag=f"s{i}")
                except RuntimeError as e:
                    emit(out, {"kind": "startup", "app": app, "config": cfg, "size": size, "run": i, "error": str(e)})
                    continue
                if i == 1 and os.environ.get("BENCH_SHOTS"):
                    # What the first committed buffer shows, captured right after the map event.
                    os.makedirs(os.environ["BENCH_SHOTS"], exist_ok=True)
                    subprocess.run(["grim", f"{os.environ['BENCH_SHOTS']}/{app}-{cfg}-first-frame.png"], timeout=20)
                geom = r.con.get("geometry") or {}
                time.sleep(0.2)
                own = None
                for l in open(r.log).read().splitlines():
                    if '"first-frame"' in l:
                        try:
                            own = json.loads(l).get("sinceExternalStartMs")
                        except ValueError:
                            pass
                emit(out, {"kind": "startup", "app_reported_first_paint_ms": own, "app": app, "config": cfg, "size": size, "run": i, "warmup": i == 0,
                           "first_frame_ms": round(r.first_frame_ms, 2), "cpu_ff_ms_ticks": r.cpu_ticks_ff * 1000 / HZ,
                           "cpu_ff_ms_sched": round(r.cpu_ns_ff / 1e6, 2),
                           "first_buffer_size": [geom.get("width"), geom.get("height")]})
                r.kill()
                time.sleep(0.3)
            cleanup_dbs()


def m_memory(sway, out, app_list, cfgs, size, idle_secs=10):
    for app in app_list:
        for cfg in cfgs:
            runs, prev_total_pss = [], 0
            try:
                for k in range(1, 4):
                    r = Run(sway, app, cfg, db=fresh_db(app, 0), tag=f"m{k}")
                    runs.append(r)
                    time.sleep(3)
                    m = mem(r.pid)
                    w = sway.window_of(r.pid) or {}
                    rec = {"kind": "memory", "app": app, "config": cfg, "size": size, "instance": k,
                           "first_frame_ms": round(r.first_frame_ms, 2), "cpu_ff_ms_sched": round(r.cpu_ns_ff / 1e6, 2),
                           "cpu_3s_ms_ticks": cpu_ticks(r.pid) * 1000 / HZ, "cpu_3s_ms_sched": round(cpu_ns_threads(r.pid) / 1e6, 2),
                           "window_rect": [w.get("rect", {}).get(x) for x in ("width", "height")],
                           "window_geometry": [w.get("geometry", {}).get(x) for x in ("width", "height")], **m}
                    totals = [mem(x.pid) for x in runs]
                    total_pss = sum(t["pss_kb"] for t in totals)
                    rec["total_pss_kb"] = total_pss
                    rec["marginal_pss_kb"] = total_pss - prev_total_pss
                    prev_total_pss = total_pss
                    if k == 1:
                        rec["libs"] = libs(r.pid)
                        if os.environ.get("BENCH_SHOTS"):
                            os.makedirs(os.environ["BENCH_SHOTS"], exist_ok=True)
                            subprocess.run(["grim", f"{os.environ['BENCH_SHOTS']}/{app}-{cfg}-{size}-3s.png"], timeout=30)
                        c0, n0, s0, t0 = cpu_ns_threads(r.pid), cpu_ticks(r.pid), ctx_switches(r.pid), time.monotonic()
                        time.sleep(idle_secs)
                        c1, n1, s1, t1 = cpu_ns_threads(r.pid), cpu_ticks(r.pid), ctx_switches(r.pid), time.monotonic()
                        rec["idle_secs"] = round(t1 - t0, 2)
                        rec["idle_cpu_pct_sched"] = round((c1 - c0) / 1e9 / (t1 - t0) * 100, 3)
                        rec["idle_cpu_pct_ticks"] = round((n1 - n0) / HZ / (t1 - t0) * 100, 3)
                        rec["idle_ctx_switches_per_s"] = round((s1 - s0) / (t1 - t0), 2)
                    emit(out, rec)
            except RuntimeError as e:
                emit(out, {"kind": "memory", "app": app, "config": cfg, "size": size, "error": str(e)})
            finally:
                for r in runs:
                    r.kill()
                cleanup_dbs()
                time.sleep(0.5)


def m_rows(sway, out, app_list, cfgs, size, n=100, interval=0.1):
    for app in app_list:
        for cfg in cfgs:
            db = fresh_db(app, 1000)
            react = app.startswith("react-")
            extra = {"BENCH_ROWS": str(n), "BENCH_INTERVAL_MS": str(int(interval * 1000)), "BENCH_DELAY_MS": "4000"} if react else {}
            try:
                r = Run(sway, app, cfg, db=db, extra_env=extra, tag="rows")
            except RuntimeError as e:
                emit(out, {"kind": "rows", "app": app, "config": cfg, "size": size, "error": str(e)})
                continue
            try:
                if react:
                    end = time.monotonic() + 30
                    while "rows-start" not in open(r.log).read() and time.monotonic() < end:
                        time.sleep(0.005)
                    c0, t0 = cpu_ns_threads(r.pid), time.monotonic()
                    end = time.monotonic() + 120
                    while "rows-end" not in open(r.log).read() and time.monotonic() < end:
                        time.sleep(0.01)
                    c1, t1 = cpu_ns_threads(r.pid), time.monotonic()
                    ok = "rows-end" in open(r.log).read()
                else:
                    time.sleep(3)
                    con = sqlite3.connect(db, timeout=5)
                    c0, t0 = cpu_ns_threads(r.pid), time.monotonic()
                    for i in range(1, n + 1):
                        con.execute("UPDATE tasks SET title = ? WHERE id = ?", (f"Task {(i % 10) + 1}, edit {i}", (i % 10) + 1))
                        con.commit()
                        time.sleep(interval)
                    con.close()
                    c1, t1 = cpu_ns_threads(r.pid), time.monotonic()
                    ok = True
                w = sway.window_of(r.pid) or {}
                emit(out, {"kind": "rows", "app": app, "config": cfg, "size": size, "updates": n, "ok": ok,
                           "secs": round(t1 - t0, 2), "cpu_ms_total": round((c1 - c0) / 1e6, 2),
                           "cpu_ms_per_update": round((c1 - c0) / 1e6 / n, 3), "threads": mem(r.pid)["threads"],
                           "window_rect": [w.get("rect", {}).get(x) for x in ("width", "height")]})
            finally:
                r.kill()
                cleanup_dbs()
                time.sleep(0.5)


def m_anim(sway, out, app_list, cfgs, size, secs=8):
    kitctl = f"{BB}/bin/kitctl"
    for app in app_list:
        for cfg in cfgs:
            extra, db = {}, None
            if app == "xilem-tasks":
                db = fresh_db(app, 0)
                c = sqlite3.connect(db)
                c.execute("UPDATE ui_state SET value = 'effects' WHERE key = 'screen'")
                c.commit(); c.close()
            elif app == "gpui-tasks":
                db = fresh_db(app, 0)
                extra = {"SPIKE_TAB": "visuals", "SPIKE_ANIMATE": "1", "SPIKE_BENCH": "1"}
            elif app == "dioxus-tasks":
                db = fresh_db(app, 0)
                c = sqlite3.connect(db)
                c.execute("UPDATE ui_state SET tab = 'visual' WHERE id = 1")
                c.commit(); c.close()
                extra = {"ROUGE_FRAME_LOG": "1"}
            r = Run(sway, app, cfg, db=db, extra_env=extra, tag="anim", tab="visual")
            try:
                time.sleep(2)
                env = dict(os.environ, KIT_AGENT_NAME=f"bench-anim-{os.getpid()}")
                if app == "xilem-tasks":
                    subprocess.run([kitctl, "--app", env["KIT_AGENT_NAME"], "click", "loop-toggle"], env=env, timeout=10, capture_output=True)
                    time.sleep(1)
                    subprocess.run([kitctl, "--app", env["KIT_AGENT_NAME"], "stats"], env=env, timeout=10, capture_output=True)
                frames.acc = 0
                f0 = frames(app, r, env)
                c0, t0 = cpu_ns_threads(r.pid), time.monotonic()
                time.sleep(secs)
                c1, t1 = cpu_ns_threads(r.pid), time.monotonic()
                f1 = frames(app, r, env)
                nf = f1 - f0 if f0 is not None and f1 is not None else None
                emit(out, {"kind": "anim", "app": app, "config": cfg, "size": size, "secs": round(t1 - t0, 2),
                           "frames": nf, "fps": round(nf / (t1 - t0), 1) if nf else None,
                           "cpu_pct": round((c1 - c0) / 1e9 / (t1 - t0) * 100, 1),
                           "cpu_ms_per_frame": round((c1 - c0) / 1e6 / nf, 3) if nf else None,
                           "threads": mem(r.pid)["threads"]})
            finally:
                r.kill()
                cleanup_dbs()
                time.sleep(0.5)


def frames(app, r, env):
    """Frames presented so far, from each spike's own counter."""
    if app == "xilem-tasks":  # counter since the last `stats` call
        p = subprocess.run([f"{BB}/bin/kitctl", "--app", env["KIT_AGENT_NAME"], "stats"], env=env, timeout=10, capture_output=True, text=True)
        try:
            n = json.loads(p.stdout)["frames"]
        except Exception:
            return None
        frames.acc = getattr(frames, "acc", 0) + n
        return frames.acc
    log = open(r.log).read()
    if app == "dioxus-tasks":
        return sum(1 for l in log.splitlines() if l.startswith("frame"))
    if app == "gpui-tasks":  # "bench: X fps" every 2 s; approximate cumulative frames
        return sum(float(l.split()[1]) * 2 for l in log.splitlines() if l.startswith("bench:"))
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["prep", "startup", "memory", "rows", "anim"])
    ap.add_argument("--apps", default=",".join(ALL))
    ap.add_argument("--configs", default="default,single")
    ap.add_argument("--size", default="800x600")
    ap.add_argument("--runs", type=int, default=15)
    ap.add_argument("--out", default=os.path.join(HERE, "results", "raw.jsonl"))
    a = ap.parse_args()
    sway = Sway()
    al, cf = a.apps.split(","), a.configs.split(",")
    emit(a.out, {"kind": "begin", "what": a.what, "apps": al, "configs": cf, "size": a.size})
    if a.what == "prep":
        prep(sway, a.out)
    elif a.what == "startup":
        m_startup(sway, a.out, al, cf, a.size, a.runs)
    elif a.what == "memory":
        m_memory(sway, a.out, al, cf, a.size)
    elif a.what == "rows":
        m_rows(sway, a.out, [x for x in al if x in TASK_APPS], cf, a.size)
    elif a.what == "anim":
        m_anim(sway, a.out, [x for x in al if x in ("xilem-tasks", "gpui-tasks", "dioxus-tasks")], cf, a.size)
    emit(a.out, {"kind": "end", "what": a.what})


if __name__ == "__main__":
    main()
