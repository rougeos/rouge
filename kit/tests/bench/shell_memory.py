#!/usr/bin/env python3
"""The memory of the desktop's shell pieces (T323): starts our compositor headless with one or more
pieces as its shell processes, lets them settle, and reads where their memory goes from /proc
(tests/bench/shell_memory_report.mjs: Rss, Pss, unique set size, by kind of mapping) and from V8's
own statistics (tests/bench/shell_memory_v8.mjs, preloaded).

    tests/bench/shell_memory.py [--scenario NAME ...] [--settle S] [--size WxH] [--out FILE]
    tests/bench/shell_memory.py --list

Linux, inside the workflow's container, after the native module, the apps (shell-background,
shell-painter) and the compositor are built (tests/bench/shell_memory.sh does all of it). The
compositor's binary: KIT_COMPOSITOR, or target/compositor/rouge-compositor. Measuring only: it
changes nothing of the apps; a scenario changes only the environment or Node's flags of the
process it starts."""
import argparse, glob, json, os, re, shutil, signal, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
NODE = shutil.which("node") or "node"
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
REPORT = os.path.join(HERE, "shell_memory_report.mjs")
V8_PRELOAD = os.path.join(HERE, "shell_memory_v8.mjs")
COMPOSITOR = os.environ.get("KIT_COMPOSITOR") or os.path.join(KIT, "target", "compositor", "rouge-compositor")
ADDON = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
BG = os.path.join(KIT, "apps", "shell-background")
PAINTER = os.path.join(KIT, "apps", "shell-painter")


def app(path, flags=""):
    return f"{NODE} {flags} {CLI} start --app {path} --bundle {path}/dist/app.mjs".replace("  ", " ")


# Scripts for the bare scenarios, written into the run's folder ({rt}): the compositor runs a shell
# command through /bin/sh, so a script's text is kept off its command line.
SCRIPTS = {
    "idle.mjs": "setInterval(() => {}, 1 << 30);\n",
    "addon.cjs": "require(process.env.KIT_ADDON);\nsetInterval(() => {}, 1 << 30);\n",
}
SCENARIOS = {
    # name: (shell commands, extra environment); {rt} is the run's folder
    "bare-node": ([f"{NODE} {{rt}}/idle.mjs"], {}),
    "node-addon": ([f"{NODE} {{rt}}/addon.cjs"], {}),
    "background": ([app(BG)], {}),
    "background-interface": ([app(BG)], {"KIT_THREAD": "interface"}),
    "background-cpu": ([app(BG)], {"RUNE_CPU_FIRST": "only"}),
    "background-cpu-interface": ([app(BG)], {"RUNE_CPU_FIRST": "only", "KIT_THREAD": "interface"}),
    "painter": ([app(PAINTER)], {}),
    "background-x2": ([app(BG)] * 2, {}),
    "background-x3": ([app(BG)] * 3, {}),
    "background-x5": ([app(BG)] * 5, {}),
    "background-cpu-x5": ([app(BG)] * 5, {"RUNE_CPU_FIRST": "only"}),
    "background-interface-x5": ([app(BG)] * 5, {"KIT_THREAD": "interface"}),
    "background-x4-painter": ([app(BG)] * 4 + [app(PAINTER)], {}),
    # V8's and the C library's knobs, one at a time.
    "bg-semi1": ([app(BG, "--max-semi-space-size=1")], {}),
    "bg-old32": ([app(BG, "--max-old-space-size=32")], {}),
    "bg-lite": ([app(BG, "--lite-mode")], {}),
    "bg-jitless": ([app(BG, "--jitless")], {}),
    "bg-single-threaded": ([app(BG, "--single-threaded")], {}),
    "bg-pool0": ([app(BG, "--v8-pool-size=0")], {}),
    "bg-arena2": ([app(BG)], {"MALLOC_ARENA_MAX": "2"}),
    "bg-mmap64k": ([app(BG)], {"MALLOC_MMAP_THRESHOLD_": "65536"}),
    "bg-arena1": ([app(BG)], {"MALLOC_ARENA_MAX": "1"}),
    "bg-lp1": ([app(BG)], {"LP_NUM_THREADS": "1"}),
    "bg-lp0": ([app(BG)], {"LP_NUM_THREADS": "0"}),
    "bg-arena2-lp1": ([app(BG)], {"MALLOC_ARENA_MAX": "2", "LP_NUM_THREADS": "1"}),
    "bg-heaptrack": ([f"{{heaptrack}} -o {{rt}}/heaptrack " + app(BG)], {}),
    "bg-arena2-lp1-x5": ([app(BG)] * 5, {"MALLOC_ARENA_MAX": "2", "LP_NUM_THREADS": "1"}),
    "bg-all-knobs": ([app(BG, "--max-semi-space-size=1 --lite-mode --single-threaded")],
                     {"MALLOC_ARENA_MAX": "2", "KIT_THREAD": "interface"}),
    "bg-cpu-all-knobs": ([app(BG, "--max-semi-space-size=1 --lite-mode --single-threaded")],
                         {"MALLOC_ARENA_MAX": "2", "KIT_THREAD": "interface", "RUNE_CPU_FIRST": "only"}),
}


def ask(path, req, timeout=10):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(timeout)
        s.connect(path)
        s.sendall((json.dumps(req) + "\n").encode())
        buf = b""
        while not buf.endswith(b"\n"):
            chunk = s.recv(1)
            if not chunk:
                break
            buf += chunk
        answer = json.loads(buf)
        if answer.get("ok") and "bytes" in answer:
            data = b""
            while len(data) < answer["bytes"]:
                chunk = s.recv(answer["bytes"] - len(data))
                if not chunk:
                    break
                data += chunk
            answer["png_bytes"] = len(data)
        return answer


def icu_range():
    """ICU's data built into the node binary (nodejs.org's builds): its file offset and size, from
    the symbol table; None where Node uses the system's ICU."""
    try:
        syms = subprocess.run(["readelf", "-Ws", NODE], capture_output=True, text=True).stdout
        secs = subprocess.run(["readelf", "-SW", NODE], capture_output=True, text=True).stdout
    except OSError:
        return None
    m = re.search(r":\s+([0-9a-f]+)\s+(0x[0-9a-f]+|\d+)\s+OBJECT\s+GLOBAL\s+DEFAULT\s+(\d+)\s+icudt\d+_dat", syms)
    if not m:
        return None
    addr, size, ndx = int(m.group(1), 16), int(m.group(2), 0), int(m.group(3))
    s = re.search(rf"\[\s*{ndx}\]\s+\S+\s+\S+\s+([0-9a-f]+)\s+([0-9a-f]+)", secs)
    if not s:
        return None
    return addr - int(s.group(1), 16) + int(s.group(2), 16), size


def resident_in_file(pid, path, off, size):
    """kB of a file's range [off, off+size) resident in this process (pagemap's present bit,
    which an unprivileged reader of its own processes gets)."""
    page = os.sysconf("SC_PAGE_SIZE")
    present = 0
    try:
        maps = open(f"/proc/{pid}/maps").read().splitlines()
        pm = open(f"/proc/{pid}/pagemap", "rb")
    except OSError:
        return None
    with pm:
        for line in maps:
            parts = line.split()
            if len(parts) < 6 or os.path.realpath(parts[5]) != os.path.realpath(path):
                continue
            start, end = (int(x, 16) for x in parts[0].split("-"))
            moff = int(parts[2], 16)
            lo, hi = max(off, moff), min(off + size, moff + end - start)
            if lo >= hi:
                continue
            first, last = (start + lo - moff) // page, (start + hi - moff - 1) // page
            pm.seek(first * 8)
            data = pm.read((last - first + 1) * 8)
            present += sum(1 for i in range(0, len(data), 8) if data[i + 7] & 0x80)
    return present * page // 1024


def descendants(pid):
    kids = {}
    for d in os.listdir("/proc"):
        if d.isdigit():
            try:
                ppid = int(open(f"/proc/{d}/stat").read().rsplit(")", 1)[1].split()[1])
            except (OSError, IndexError, ValueError):
                continue
            kids.setdefault(ppid, []).append(int(d))
    out, todo = [], [pid]
    while todo:
        p = todo.pop()
        for k in kids.get(p, []):
            out.append(k)
            todo.append(k)
    return out


def heaptrack_report(pids, rt):
    """The node process under heaptrack is killed outright, so that what it holds stays in the data
    as not freed (the native heap at that moment); then heaptrack_print lists it by backtrace."""
    for p in pids:
        for k in descendants(p):
            try:
                if "node" in open(f"/proc/{k}/comm").read():
                    os.kill(k, signal.SIGKILL)
            except OSError:
                pass
    time.sleep(5)
    files = sorted(glob.glob(os.path.join(rt, "heaptrack*")))
    print(f"  heaptrack files: {files}", flush=True)
    printer = os.environ.get("T323_HEAPTRACK_PRINT", "heaptrack_print")
    env = dict(os.environ, LD_LIBRARY_PATH=os.environ.get("T323_HEAPTRACK_LIBS", ""))
    for f in files:
        out = subprocess.run([printer, "-f", f, "--print-leaks", "1", "--print-peaks", "0", "--print-allocators", "0",
                              "--print-temporary", "0", "--peak-limit", "40", "--sub-peak-limit", "6"],
                             capture_output=True, text=True, env=env, timeout=600)
        saved = os.path.join(KIT, "tests", "results", "shell-memory-heaptrack.txt")
        open(saved, "w").write(out.stdout + out.stderr)
        lines = (out.stdout + out.stderr).splitlines()
        print(f"  heaptrack_print: {len(lines)} lines, saved to {saved}")
        for l in lines[:400]:
            print("  HT " + l[:220])
        for l in lines[-12:]:
            print("  HT " + l[:220])


def report(pids):
    out = subprocess.run([NODE, REPORT, "--json", "--pids", ",".join(map(str, pids)), "--match", "."],
                         capture_output=True, text=True, timeout=60)
    return json.loads(out.stdout)


def run(name, settle, size, work, text_report=False, hold=0):
    shells, extra = SCENARIOS[name]
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    for f, text in SCRIPTS.items():
        open(os.path.join(rt, f), "w").write(text)
    shells = [s.format(rt=rt, heaptrack=os.environ.get("T323_HEAPTRACK", "heaptrack")) for s in shells]
    v8dir = os.path.join(rt, "v8")
    os.mkdir(v8dir)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, KIT_ADDON=ADDON, T323_V8_DIR=v8dir,
               T323_V8_AFTER_MS=str(int(settle * 1000) - 2000),
               NODE_OPTIONS=(os.environ.get("NODE_OPTIONS", "") + f" --import {V8_PRELOAD}").strip(), **extra)
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    sock = f"t323-{os.getpid()}-{len(os.listdir(work))}"
    cmd = [COMPOSITOR, "--headless", "--size", size, "--scale", "1", "--renderer", "pixman",
           "--socket", sock, "--control", "--no-shell-folders"]
    for s in shells:
        cmd += ["--shell", s]
    t0 = time.monotonic()
    comp = subprocess.Popen(cmd, cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    result = {"scenario": name, "shells": shells, "env": extra, "size": size}
    try:
        pids = []
        end = time.monotonic() + 30
        while time.monotonic() < end and len(pids) < len(shells):
            text = open(log_path, errors="replace").read()
            pids = [int(m) for m in re.findall(r"started \(pid (\d+)\)", text)]
            time.sleep(0.2)
        time.sleep(settle)
        text = open(log_path, errors="replace").read()
        pids = sorted(set(int(m) for m in re.findall(r"started \(pid (\d+)\)", text)))
        alive = [p for p in pids if os.path.exists(f"/proc/{p}")]
        result["starts"] = len(pids)
        result["alive"] = len(alive)
        ctl = os.path.join(rt, sock + ".control")
        try:
            result["picture"] = {k: v for k, v in ask(ctl, {"cmd": "picture"}).items() if k != "png"}
        except OSError as e:
            result["picture"] = str(e)
        rep = report(alive + [comp.pid])
        result["procs"] = rep["procs"]
        icu = icu_range()
        if icu:
            result["icu_resident_kb"] = {p: resident_in_file(p, os.path.realpath(NODE), *icu) for p in alive}
            result["icu_size_kb"] = icu[1] // 1024
        if text_report:
            subprocess.run([NODE, REPORT, "--pids", ",".join(map(str, alive + [comp.pid]))], timeout=60)
        if hold:
            print(f"  holding {hold} s more", flush=True)
            time.sleep(hold)
        if "heaptrack" in name:
            heaptrack_report(alive, rt)
        result["v8"] = [json.load(open(f)) for f in sorted(glob.glob(os.path.join(v8dir, "*.json")))]
        result["log_tail"] = text.splitlines()[-12:]
        result["seconds"] = round(time.monotonic() - t0, 1)
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
    return result


def summary(r):
    procs = [p for p in r.get("procs", []) if p["name"] != "rouge-composito"]
    comp = [p for p in r.get("procs", []) if p["name"] == "rouge-composito"]
    print(f"\n=== {r['scenario']}  ({r['size']}, env {r['env']}, starts {r.get('starts')}, alive {r.get('alive')})")
    for p in procs:
        ro = p["rollup"]
        print(f"  piece {p['pid']:>7}  Rss {ro['Rss']:>7}  Pss {ro['Pss']:>7}  USS {p['uss']:>7}  Anon {ro['Anonymous']:>7}  threads {p['threads']}")
    if procs:
        print(f"  pieces: sum Pss {sum(p['rollup']['Pss'] for p in procs)} kB, sum USS {sum(p['uss'] for p in procs)} kB, sum Rss {sum(p['rollup']['Rss'] for p in procs)} kB")
    for p in comp:
        print(f"  compositor Rss {p['rollup']['Rss']} Pss {p['rollup']['Pss']} USS {p['uss']}")
    if procs and procs[0].get("detail"):
        d = procs[0]["detail"]
        print(f"  first piece by kind (kB):            Rss      Pss  PrivCln  PrivDty   ShrCln   ShrDty")
        for k, v in list(d["byKind"].items()) + [("total", d["total"])]:
            if v["Rss"]:
                print(f"    {k:<30} {v['Rss']:>8} {v['Pss']:>8} {v['Private_Clean']:>8} {v['Private_Dirty']:>8} {v['Shared_Clean']:>8} {v['Shared_Dirty']:>8}")
        print("  files by Pss (kB): Rss Pss PrivClean PrivDirty")
        for f in d["topFiles"][:14]:
            print(f"    {f['Rss']:>8} {f['Pss']:>8} {f['Private_Clean']:>8} {f['Private_Dirty']:>8}  {f['path']}")
        print("  largest anonymous (kB): size rss kind")
        for a_ in d["topAnon"][:8]:
            print(f"    {a_['sizeKb']:>8} {a_['rss']:>8}  {a_['perms']} {a_['kind']}")
        print("  threads: " + ", ".join(f"{n}x{c}" for n, c in procs[0].get("threadNames", {}).items()))
    for v in r.get("v8", []):
        h = v["heap"]
        print(f"  v8 {v['pid']} {v['thread']}: physical {h['total_physical_size'] >> 10} kB, used {h['used_heap_size'] >> 10} kB, "
              f"external {h['external_memory'] >> 10} kB, malloced {h['malloced_memory'] >> 10} kB (peak {h['peak_malloced_memory'] >> 10}), "
              f"code+meta {(v['code']['code_and_metadata_size'] + v['code']['bytecode_and_metadata_size']) >> 10} kB; "
              + ", ".join(f"{s['name']} {s['physical'] >> 10}" for s in v["spaces"] if s["physical"]))
    if "icu_resident_kb" in r:
        print(f"  ICU data in the node binary ({r['icu_size_kb']} kB): resident per piece {r['icu_resident_kb']}")
    print(f"  picture: {r.get('picture')}")
    if r.get("alive", 0) < len(r["shells"]) or "heaptrack" in r["scenario"]:
        print("  LOG: " + "\n  LOG: ".join(r.get("log_tail", [])))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--scenario", nargs="*", default=["bare-node", "node-addon", "background", "background-interface", "background-cpu", "painter"])
    ap.add_argument("--settle", type=float, default=12)
    ap.add_argument("--size", default="1920x1080")
    ap.add_argument("--out", default=os.path.join(KIT, "tests", "results", "shell-memory.json"))
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--text-report", action="store_true", help="print the report's own tables too")
    ap.add_argument("--hold", type=float, default=0, help="seconds to keep the pieces after reading (a profiler's data)")
    a = ap.parse_args()
    if a.list:
        for k, (s, e) in SCENARIOS.items():
            print(f"{k}: {len(s)} process(es), env {e}, {s[0]}")
        return
    if not os.path.exists(COMPOSITOR):
        sys.exit(f"no compositor at {COMPOSITOR}")
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    results = []
    with tempfile.TemporaryDirectory(prefix="t323-") as work:
        for name in a.scenario:
            r = run(name, a.settle, a.size, work, a.text_report, a.hold)
            summary(r)
            results.append(r)
            json.dump(results, open(a.out, "w"))
            time.sleep(1)
    print(f"\nwritten {a.out}")


if __name__ == "__main__":
    main()
