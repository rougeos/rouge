#!/usr/bin/env python3
"""T486 measurement (kit/docs/proposals/app-lifetime.md): what a framework process holds with no
window, and what a first frame costs warm against cold. Needs the probe of the T486 branch
(crates/backend-rune/src/t486_probe.rs), inside a headless session (tests/lib/session.sh).

    tests/bench/t486_lifetime.py --painter cpu|shipped [--repeat 7] [--out FILE]

Modes: cold (a new process each time), keep (the process kept when its window closes, the
window's renderer kept), release (kept, the GPU device and renderer released on close).
"""
import argparse, json, os, re, statistics, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, RUN, NODE, summary, pss_kb  # noqa: E402

CLK = os.sysconf("SC_CLK_TCK")


def rollup(pid):
    out = {}
    for line in open(f"/proc/{pid}/smaps_rollup"):
        k, _, v = line.partition(":")
        if k in ("Rss", "Pss", "Private_Clean", "Private_Dirty", "Shared_Clean", "Shared_Dirty", "Anonymous", "Swap"):
            out[k] = int(v.split()[0])
    out["threads"] = len(os.listdir(f"/proc/{pid}/task"))
    return out


def cpu_ms(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) * 1000 / CLK


def switches(pid):
    n = 0
    for t in os.listdir(f"/proc/{pid}/task"):
        try:
            for line in open(f"/proc/{pid}/task/{t}/status"):
                if line.startswith("voluntary_ctxt_switches") or line.startswith("nonvoluntary_ctxt_switches"):
                    n += int(line.split()[1])
        except OSError:
            pass
    return n


def idle(pid, secs=10):
    c0, s0 = cpu_ms(pid), switches(pid)
    time.sleep(secs)
    return {"cpu_ms_per_s": round((cpu_ms(pid) - c0) / secs, 2), "wakeups_per_s": round((switches(pid) - s0) / secs, 1)}


def windows_of(pid):
    try:
        tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    except Exception:
        return None
    n, stack = 0, [tree]
    while stack:
        x = stack.pop()
        if x.get("pid") == pid:
            n += 1
        stack += x.get("nodes", []) + x.get("floating_nodes", [])
    return n


def wait_line(path, pattern, after=0, timeout=10):
    end = time.time() + timeout
    while time.time() < end:
        text = open(path, errors="replace").read()[after:]
        m = re.search(pattern, text)
        if m:
            return m
        time.sleep(0.002)
    return None


def cold(args):
    runs = []
    for i in range(args.repeat):
        a = App(painter=args.painter, size="800x600", n=10 + i)
        f = a.wait_first_frame()
        m = wait_line(a.err_path, r"t486: first frame drawn at ([\d.]+)")
        runs.append({"react_first_frame_ms": round(f["ms"] - a.spawn_ms, 1),
                     "drawn_ms": round(float(m.group(1)) - a.spawn_ms, 1) if m else None,
                     "process_cpu_ms": f["processCpuMs"]})
        a.stop()
        time.sleep(0.3)
    return {"runs": runs, "drawn_ms": summary([r["drawn_ms"] for r in runs if r["drawn_ms"] is not None]),
            "react_first_frame_ms": summary([r["react_first_frame_ms"] for r in runs])}


def kept(args, release):
    fifo = os.path.join(RUN, f"t486-{os.getpid()}-{int(release)}.fifo")
    if os.path.exists(fifo):
        os.remove(fifo)
    os.mkfifo(fifo)
    env = {"KIT_T486_KEEP": "1", "KIT_T486_FIFO": fifo}
    if release:
        env["KIT_T486_RELEASE"] = "1"
    a = App(painter=args.painter, size="800x600", n=30 + int(release), env=env)
    a.wait_first_frame()
    pid = a.p.pid
    w = os.open(fifo, os.O_WRONLY)
    say = lambda s: os.write(w, (s + "\n").encode())  # noqa: E731
    time.sleep(3)
    out = {"open": rollup(pid), "open_idle": idle(pid), "windows_open": windows_of(pid)}
    reopens, closes = [], []
    for i in range(args.repeat):
        mark = len(open(a.err_path, errors="replace").read())
        t = time.time()
        r = subprocess.run(["swaymsg", f"[pid={pid}] kill"], capture_output=True, text=True, timeout=5)
        if r.returncode != 0:
            say("close")
        time.sleep(2)
        alive = a.p.poll() is None
        closes.append({"alive": alive, "windows": windows_of(pid)})
        if not alive:
            out["died"] = open(a.err_path, errors="replace").read()[-1500:]
            break
        if i == 0:
            time.sleep(1)
            out["closed"] = rollup(pid)
            out["closed_idle"] = idle(pid)
        mark = len(open(a.err_path, errors="replace").read())
        say("open")
        m = wait_line(a.err_path, r"t486: frame 1 after open: ([\d.]+) ms", after=mark)
        reopens.append(float(m.group(1)) if m else None)
        time.sleep(1.5)
        if i == 0:
            time.sleep(1.5)
            out["reopened"] = rollup(pid)
            out["windows_reopened"] = windows_of(pid)
    out["closes"] = closes
    out["reopen_frame_ms"] = reopens
    out["reopen_summary"] = summary([x for x in reopens if x is not None]) if any(x is not None for x in reopens) else None
    os.close(w)
    a.stop()
    os.remove(fifo)
    out["log_tail"] = [l for l in open(a.err_path, errors="replace").read().splitlines() if "t486" in l or "kit:" in l][-30:]
    return out


def helper(args):
    """A Node process with no renderer, holding a folder cache and its watches: the floor of the
    helper-process option."""
    d = tempfile.mkdtemp(dir=RUN)
    for i in range(100):
        os.makedirs(os.path.join(d, f"dir{i}"))
        for j in range(100):
            open(os.path.join(d, f"dir{i}", f"file{j}.txt"), "w").close()
    res = {}
    for name, code in (
        ("node_idle", "setInterval(()=>{}, 1e9)"),
        ("node_cache_10k_100_watches", "const fs=require('fs'),p=require('path');const root=process.argv[1];const cache=new Map();for(const d of fs.readdirSync(root)){const full=p.join(root,d);cache.set(full,fs.readdirSync(full,{withFileTypes:true}).map(e=>({name:e.name,dir:e.isDirectory(),st:fs.statSync(p.join(full,e.name))})));fs.watch(full,()=>{})}setInterval(()=>{},1e9)"),
    ):
        p = subprocess.Popen([NODE, "-e", code, d])
        time.sleep(3)
        res[name] = rollup(p.pid) | idle(p.pid, 5)
        p.terminate()
        p.wait()
    return res


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--painter", default="cpu")
    ap.add_argument("--repeat", type=int, default=7)
    ap.add_argument("--out")
    args = ap.parse_args()
    res = {"painter": args.painter, "cold": cold(args), "keep": kept(args, False), "release": kept(args, True), "helper": helper(args)}
    text = json.dumps(res, indent=1)
    print(text)
    if args.out:
        open(args.out, "w").write(text)


if __name__ == "__main__":
    main()
