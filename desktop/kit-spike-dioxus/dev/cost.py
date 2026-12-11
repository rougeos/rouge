#!/usr/bin/env python3
"""What the HTML/CSS model costs: start-up, memory, frame and restyle times.

Run inside the headless session (dev/session.sh start), release builds present.
Everything uses the CPU renderer (vello_cpu) unless --renderer gpu.

  dev/cost.py startup [--runs N]        start to first presented frame, minimal app and demo
  dev/cost.py memory                    RSS and PSS idle, 1, 2 and 3 instances
  dev/cost.py frames [--secs S]         animation and 10,000-row scrolling, per frame
  dev/cost.py restyle [--runs N]        style+layout after a one-row database change
  dev/cost.py all

Add --pin to run the app on one core (taskset -c 0), to compare with a
single-threaded renderer.
"""
import argparse
import json
import os
import socket
import statistics
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TARGET = os.environ.get("CARGO_TARGET_DIR", os.path.expanduser("~/target/kit-spike-dioxus"))
DEMO = os.path.join(TARGET, "release/rouge-dx-demo")
MINIMAL = os.path.join(TARGET, "release/rouge-dx-minimal")
SOCK = "/tmp/dx-session/cost-agent.sock"


def session_env():
    env = dict(os.environ)
    with open("/tmp/dx-session/env") as f:
        for line in f:
            line = line.strip()
            if line.startswith("export "):
                k, _, v = line[7:].partition("=")
                env[k] = v.strip('"')
    return env


def launch(cmd, args, pin=False, renderer="cpu", agent=False, extra_env=None):
    env = session_env()
    env.update(ROUGE_FRAME_LOG="1", ROUGE_RENDERER=renderer)
    env.pop("ROUGE_AGENT_SOCKET", None)
    if agent:
        env["ROUGE_AGENT_SOCKET"] = SOCK
    if extra_env:
        env.update(extra_env)
    full = (["taskset", "-c", "0"] if pin else []) + [cmd] + args
    t0 = time.monotonic()
    p = subprocess.Popen(full, env=env, stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True, bufsize=1)
    return p, t0


def first_frame(p, t0, timeout=60):
    """Seconds from exec to the first presented frame (its log line)."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        line = p.stderr.readline()
        if not line:
            break
        if line.startswith("frame "):
            return time.monotonic() - t0
    raise RuntimeError("no frame")


def drain(p):
    """Read the rest of stderr in a thread so the pipe never blocks the app."""
    import threading

    lines = []

    def run():
        for line in p.stderr:
            lines.append((time.monotonic(), line))

    t = threading.Thread(target=run, daemon=True)
    t.start()
    return lines


def mem(pid):
    out = {}
    with open(f"/proc/{pid}/smaps_rollup") as f:
        for line in f:
            parts = line.split()
            if parts[0] in ("Rss:", "Pss:", "Private_Clean:", "Private_Dirty:", "Shared_Clean:"):
                out[parts[0][:-1]] = int(parts[1]) / 1024
    with open(f"/proc/{pid}/status") as f:
        for line in f:
            if line.startswith("VmHWM:"):
                out["Peak"] = int(line.split()[1]) / 1024
    return out


def stop(p):
    p.terminate()
    try:
        p.wait(5)
    except subprocess.TimeoutExpired:
        p.kill()
        p.wait()


def app_pid(p, pin):
    # With taskset the app execs in place, so the pid is the same.
    return p.pid


def fresh_db(i):
    path = f"/tmp/dx-session/cost-{i}.sqlite"
    for suffix in ("", "-wal", "-shm"):
        try:
            os.remove(path + suffix)
        except FileNotFoundError:
            pass
    return path


def apps():
    return [
        ("minimal (one div, Dioxus + Blitz)", MINIMAL, []),
        ("demo, Tasks screen", DEMO, ["--db", "/tmp/dx-session/cost-start.sqlite", "--tab", "tasks"]),
    ]


def startup(runs, pin):
    print(f"## Start to first frame (median of {runs}, warm page cache; first run listed separately)\n")
    print("| app | first run | median | min | max | RSS after 2 s idle | PSS after 2 s idle |")
    print("|---|---|---|---|---|---|---|")
    fresh_db("start")
    for label, cmd, args in apps():
        times, m = [], None
        for _ in range(runs + 1):
            p, t0 = launch(cmd, args, pin)
            times.append(first_frame(p, t0))
            drain(p)
            time.sleep(2)
            m = mem(app_pid(p, pin))
            stop(p)
            time.sleep(0.5)
        first, rest = times[0], times[1:]
        print(f"| {label} | {first*1000:.0f} ms | {statistics.median(rest)*1000:.0f} ms | {min(rest)*1000:.0f} ms "
              f"| {max(rest)*1000:.0f} ms | {m['Rss']:.0f} MB | {m['Pss']:.0f} MB |")
    print()


def memory(pin):
    print("## Memory, idle after first frame (all instances alive at once)\n")
    print("| app | instances | RSS each (MB) | PSS each (MB) | total PSS (MB) | marginal PSS vs one fewer (MB) |")
    print("|---|---|---|---|---|---|")
    for label, cmd, args in apps():
        prev_total = 0
        for n in (1, 2, 3):
            procs = []
            for i in range(n):
                a = list(args)
                if "--db" in a:
                    a[a.index("--db") + 1] = fresh_db(f"m{i}")
                p, t0 = launch(cmd, a, pin)
                first_frame(p, t0)
                drain(p)
                procs.append(p)
            time.sleep(3)
            ms = [mem(p.pid) for p in procs]
            total = sum(m["Pss"] for m in ms)
            rss = "/".join(f"{m['Rss']:.0f}" for m in ms)
            pss = "/".join(f"{m['Pss']:.0f}" for m in ms)
            marg = f"{total - prev_total:.0f}" if n > 1 else "–"
            print(f"| {label} | {n} | {rss} | {pss} | {total:.0f} | {marg} |")
            prev_total = total
            for p in procs:
                stop(p)
            time.sleep(1)
    print()


def request(obj):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(5)
    s.connect(SOCK)
    s.sendall((json.dumps(obj) + "\n").encode())
    buf = b""
    while not buf.endswith(b"\n"):
        chunk = s.recv(1 << 20)
        if not chunk:
            break
        buf += chunk
    s.close()
    return json.loads(buf)


def parse(line):
    out = {}
    for tok in line.split()[1:]:
        k, _, v = tok.partition("=")
        out[k] = v
    return out


def frames_between(lines, t_a, t_b):
    return [parse(l) for (t, l) in list(lines) if t_a <= t < t_b and l.startswith("frame ")]


def cpu_ticks(pid):
    with open(f"/proc/{pid}/stat") as f:
        parts = f.read().rsplit(")", 1)[1].split()
    return int(parts[11]) + int(parts[12])


def summarize(label, fs, secs, ticks):
    hz = os.sysconf("SC_CLK_TCK")
    if not fs:
        print(f"| {label} | 0 | – | – | – | – | – | {100*ticks/hz/secs:.0f} % |")
        return
    tot = sorted(int(f["total_us"]) for f in fs)
    res = statistics.mean(int(f["resolve_us"]) for f in fs)
    a11y = statistics.mean(int(f["a11y_us"]) for f in fs)
    paint = statistics.mean(int(f["paint_present_us"]) for f in fs)
    p95 = tot[max(0, int(len(tot) * 0.95) - 1)]
    print(f"| {label} | {len(fs)/secs:.1f} | {statistics.mean(tot)/1000:.1f} | {p95/1000:.1f} | {res/1000:.2f} "
          f"| {a11y/1000:.2f} | {paint/1000:.1f} | {100*ticks/hz/secs:.0f} % |")


def wait_sock():
    for _ in range(100):
        if os.path.exists(SOCK):
            return
        time.sleep(0.1)


def frames(secs, pin, renderer):
    print(f"## Per-frame cost at 1920x1080, scale 1, renderer {renderer}{', pinned to one core' if pin else ''}\n")
    print("| scenario | frames/s | avg frame ms | p95 ms | style+layout ms | a11y ms | paint+present ms | CPU (of one core) |")
    print("|---|---|---|---|---|---|---|---|")
    try:
        os.remove(SOCK)
    except FileNotFoundError:
        pass
    p, t0 = launch(DEMO, ["--db", fresh_db("f"), "--tab", "visual"], pin, renderer, agent=True)
    first_frame(p, t0)
    lines = drain(p)
    wait_sock()
    time.sleep(2)
    t_a, c_a = time.monotonic(), cpu_ticks(p.pid)
    time.sleep(secs)
    summarize("Visual screen, animation running", frames_between(lines, t_a, time.monotonic()), secs, cpu_ticks(p.pid) - c_a)
    request({"cmd": "click", "id": "toggle-animation"})
    time.sleep(1)
    t_a, c_a = time.monotonic(), cpu_ticks(p.pid)
    time.sleep(secs)
    summarize("Visual screen, idle", frames_between(lines, t_a, time.monotonic()), secs, cpu_ticks(p.pid) - c_a)
    request({"cmd": "click", "id": "tab-big"})
    time.sleep(1)
    # Scroll the 10,000-row list with the real (virtual) pointer wheel.
    subprocess.run([os.path.join(HERE, "dev/input.sh"), "move", "900", "600"], check=True)
    t_a, c_a = time.monotonic(), cpu_ticks(p.pid)
    end = t_a + secs
    while time.monotonic() < end:
        subprocess.run([os.path.join(HERE, "dev/input.sh"), "scroll", "40"], check=True)
        time.sleep(0.05)
    summarize("10,000-row list, continuous wheel scrolling", frames_between(lines, t_a, time.monotonic()), secs,
              cpu_ticks(p.pid) - c_a)
    stop(p)
    print()


def restyle(runs, pin):
    print("## One-row change: the frame after a database write (bump a visible row)\n")
    print("| screen | runs | style+layout ms (median) | a11y ms | paint+present ms | whole frame ms |")
    print("|---|---|---|---|---|---|")
    try:
        os.remove(SOCK)
    except FileNotFoundError:
        pass
    p, t0 = launch(DEMO, ["--db", fresh_db("r"), "--tab", "big"], pin, agent=True)
    first_frame(p, t0)
    lines = drain(p)
    wait_sock()
    time.sleep(2)
    got = []
    for _ in range(runs):
        t_a = time.monotonic()
        request({"cmd": "click", "id": "bump-first-visible"})
        time.sleep(0.4)
        fs = frames_between(lines, t_a, time.monotonic())
        if fs:
            got.append(fs[0])
    med = lambda k: statistics.median(int(f[k]) for f in got) / 1000
    print(f"| 10,000-row list (36 rows mounted) | {len(got)} | {med('resolve_us'):.2f} | {med('a11y_us'):.2f} "
          f"| {med('paint_present_us'):.1f} | {med('total_us'):.1f} |")
    stop(p)
    print()


def breakdown(pin):
    """Where one idle instance's memory is, by mapping type (from /proc/PID/smaps)."""
    print("## Memory breakdown, one idle instance, 1920x1080 window (PSS, MB)\n")
    print("| app | heap and anonymous | binary (code and data) | shared libraries | fonts (mapped files) | window buffers (shm/memfd) | other | total |")
    print("|---|---|---|---|---|---|---|---|")
    for label, cmd, args in apps():
        a = list(args)
        if "--db" in a:
            a[a.index("--db") + 1] = fresh_db("b")
        p, t0 = launch(cmd, a, pin)
        first_frame(p, t0)
        drain(p)
        time.sleep(3)
        cats = {k: 0.0 for k in ("anon", "bin", "lib", "font", "shm", "other")}
        cur = None
        with open(f"/proc/{p.pid}/smaps") as f:
            for line in f:
                parts = line.split()
                if "-" in parts[0] and len(parts) >= 5 and ":" in parts[3]:
                    path = parts[5] if len(parts) > 5 else ""
                    if path == "" or path.startswith("[heap") or path.startswith("[stack") or path.startswith("[anon"):
                        cur = "anon"
                    elif os.path.realpath(path) == os.path.realpath(cmd):
                        cur = "bin"
                    elif ".so" in path:
                        cur = "lib"
                    elif "/fonts/" in path or path.endswith((".ttf", ".otf", ".ttc")):
                        cur = "font"
                    elif "memfd" in path or "/dev/shm" in path or "wayland" in path or "softbuffer" in path:
                        cur = "shm"
                    else:
                        cur = "other"
                elif parts[0] == "Pss:" and cur:
                    cats[cur] += int(parts[1]) / 1024
        total = sum(cats.values())
        print(f"| {label} | {cats['anon']:.1f} | {cats['bin']:.1f} | {cats['lib']:.1f} | {cats['font']:.1f} "
              f"| {cats['shm']:.1f} | {cats['other']:.1f} | {total:.1f} |")
        stop(p)
    print()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["startup", "memory", "breakdown", "frames", "restyle", "all"])
    ap.add_argument("--runs", type=int, default=7)
    ap.add_argument("--secs", type=float, default=5)
    ap.add_argument("--pin", action="store_true")
    ap.add_argument("--renderer", default="cpu")
    a = ap.parse_args()
    with open("/proc/loadavg") as f:
        print(f"load average at start: {f.read().split()[:3]}\n")
    if a.what in ("startup", "all"):
        startup(a.runs, a.pin)
    if a.what in ("memory", "all"):
        memory(a.pin)
    if a.what in ("breakdown", "all"):
        breakdown(a.pin)
    if a.what in ("frames", "all"):
        frames(a.secs, a.pin, a.renderer)
    if a.what in ("restyle", "all"):
        restyle(a.runs, a.pin)


if __name__ == "__main__":
    sys.exit(main())
