#!/usr/bin/env python3
"""Rune in the uniform benchmark (desktop/bench). Imports desktop/bench/bench.py unchanged and
adds the Rune apps, so every figure uses the same definitions (sway map event, schedstat CPU,
smaps_rollup PSS, the same one-row-change loop). Run inside the machine, in a session started by
desktop/bench/session.sh, exactly like bench.py:

    dev/bench_rune.py prep|startup|memory|rows|anim [--apps ...] [--configs ...] [--size WxH] [--out FILE]

Three renderer settings per app, chosen with Rune's own switch RUNE_CPU_FIRST:
  -auto : as shipped (CpuFirst::Auto). Frame 1 on the CPU painter; a GPU device is created in the
          background, and on a software adapter (lavapipe here) the window stays on the CPU
          painter unless a frame needs the GPU.
  -cpu  : RUNE_CPU_FIRST=only. CPU painter only, no GPU device at all.
  -vk   : RUNE_CPU_FIRST=off. Straight to the GPU path, i.e. Vulkan on lavapipe here.
"""
import json, os, shutil, sqlite3, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(REPO, "desktop", "bench"))
import bench  # noqa: E402

RBIN = os.environ.get("RUNE_BIN", os.path.expanduser("~/rune-spike/target/release"))
MODES = {"auto": {}, "cpu": {"RUNE_CPU_FIRST": "only"}, "vk": {"RUNE_CPU_FIRST": "off"}}
_orig_apps = bench.apps


def apps(db=None, tab="tasks"):
    a = _orig_apps(db, tab)
    for m, env in MODES.items():
        a[f"rune-min-{m}"] = ([f"{RBIN}/rune-min"], dict(env))
        a[f"rune-tasks-{m}"] = ([f"{RBIN}/rune-demo"], dict(env, DEMO_DB=db or "", **({"DEMO_TAB": tab} if tab != "tasks" else {})))
    return a


bench.apps = apps
RUNE = [k for k in apps() if k.startswith("rune-")]
bench.ALL = list(apps().keys())
bench.TASK_APPS = [a for a in bench.ALL if a.endswith("-tasks") or "-tasks-" in a]
for m in MODES:
    bench.DB_FAMILY[f"rune-tasks-{m}"] = "rune"


def prep(sway, out):
    """Template databases for the Rune demo, the same way bench.prep makes them for Dioxus."""
    tdir = os.path.join(bench.SCRATCH, "templates")
    os.makedirs(tdir, exist_ok=True)
    path = os.path.join(tdir, "rune-base.db")
    for f in (path, path + "-wal", path + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    r = bench.Run(sway, "rune-tasks-auto", "default", db=path, tag="prep")
    time.sleep(3)
    r.kill()
    c = sqlite3.connect(path)
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.execute("UPDATE ui_state SET tab = 'tasks' WHERE id = 1")
    c.commit()
    cols = [x[1] for x in c.execute("PRAGMA table_info(tasks)")]
    n0 = c.execute("SELECT count(*) FROM tasks").fetchone()[0]
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.close()
    for rows in (0, 1000):
        dst = os.path.join(tdir, f"rune-{rows}.db")
        shutil.copy(path, dst)
        if rows:
            c = sqlite3.connect(dst)
            proto = dict(zip(cols, c.execute(f"SELECT {', '.join(cols)} FROM tasks ORDER BY id LIMIT 1").fetchone()))
            for i in range(n0, rows):
                row = dict(proto); row.pop("id")
                row.update(title=f"Task number {i + 1}", position=i + 1, done=0)
                c.execute(f"INSERT INTO tasks ({', '.join(row)}) VALUES ({', '.join('?' * len(row))})", list(row.values()))
            c.commit(); c.execute("PRAGMA wal_checkpoint(TRUNCATE)"); c.close()
    bench.emit(out, {"kind": "prep", "family": "rune", "columns": cols, "seed_rows": n0})


def inspect_frame(sock):
    import socket as so
    s = so.socket(so.AF_UNIX, so.SOCK_STREAM); s.settimeout(10); s.connect(sock)
    s.sendall(b'{"jsonrpc":"2.0","id":1,"method":"hello"}\n')
    buf = b""
    while b"\n" not in buf:
        buf += s.recv(65536)
    s.close()
    return json.loads(buf.split(b"\n")[0])["result"]["frame"]


def anim(sway, out, app_list, cfgs, size, secs=8):
    """Continuous animation: the Visual tab with its loops running (DEMO_SPIN=1: a rotating
    square and three sliding blobs under a backdrop-blurred panel). Frames counted by Rune's own
    window frame counter, read over its inspect socket."""
    for app in app_list:
        for cfg in cfgs:
            db = bench.fresh_db(app, 0)
            sock = os.path.join(bench.SCRATCH, f"insp-{os.getpid()}.sock")
            if os.path.exists(sock):
                os.remove(sock)
            argv, env = apps(db, "visual")[app]
            bench_apps = bench.apps
            bench.apps = lambda d=None, t="tasks": {app: (argv + ["--inspect-socket", sock], dict(env, DEMO_SPIN="1"))}
            try:
                r = bench.Run(sway, app, cfg, db=db, tag="anim", tab="visual")
            finally:
                bench.apps = bench_apps
            try:
                time.sleep(3)
                f0 = inspect_frame(sock)
                c0, t0 = bench.cpu_ns_threads(r.pid), time.monotonic()
                time.sleep(secs)
                c1, t1 = bench.cpu_ns_threads(r.pid), time.monotonic()
                f1 = inspect_frame(sock)
                nf = f1 - f0
                bench.emit(out, {"kind": "anim", "app": app, "config": cfg, "size": size, "secs": round(t1 - t0, 2),
                                 "frames": nf, "fps": round(nf / (t1 - t0), 1) if nf else None,
                                 "cpu_pct": round((c1 - c0) / 1e9 / (t1 - t0) * 100, 1),
                                 "cpu_ms_per_frame": round((c1 - c0) / 1e6 / nf, 3) if nf else None,
                                 "threads": bench.mem(r.pid)["threads"]})
            finally:
                r.kill()
                bench.cleanup_dbs()
                time.sleep(0.5)


def main():
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["prep", "startup", "memory", "rows", "anim"])
    ap.add_argument("--apps", default=",".join(RUNE))
    ap.add_argument("--configs", default="default,single")
    ap.add_argument("--size", default="800x600")
    ap.add_argument("--runs", type=int, default=15)
    ap.add_argument("--out", default=os.path.join(HERE, "..", "results", "raw.jsonl"))
    a = ap.parse_args()
    sway = bench.Sway()
    al, cf = a.apps.split(","), a.configs.split(",")
    bench.emit(a.out, {"kind": "begin", "what": a.what, "apps": al, "configs": cf, "size": a.size})
    if a.what == "prep":
        prep(sway, a.out)
    elif a.what == "startup":
        bench.m_startup(sway, a.out, al, cf, a.size, a.runs)
    elif a.what == "memory":
        bench.m_memory(sway, a.out, al, cf, a.size)
    elif a.what == "rows":
        bench.m_rows(sway, a.out, [x for x in al if x in bench.TASK_APPS], cf, a.size)
    elif a.what == "anim":
        anim(sway, a.out, [x for x in al if "-tasks-" in x], cf, a.size)
    bench.emit(a.out, {"kind": "end", "what": a.what})


if __name__ == "__main__":
    main()
