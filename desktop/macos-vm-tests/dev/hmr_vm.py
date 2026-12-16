#!/usr/bin/env python3
"""Hot reload on macOS, with a visible window: the React demo's dev mode (Vite + Fast Refresh on
Rune) and Native Shell's `nsh dev` on its demo. Three kinds of edit, three runs each:
  class    a style class on the counter's text
  handler  the + button's handler (+1 -> +2)
  state    a new piece of component state (React: useState; NSH: a component signal)
Every edit also changes the counter card's title to a fresh marker, so save-to-frame can be read
the same way for both: the file is written, then the outside accessibility tree is polled (every
4 ms, `vmt waitfor`) until the marker appears. (The React dev worker's own save-to-frame figure,
mtime to presented frame, is recorded next to it.) Before each edit the counter is pressed so it
holds a known value; after, it is read again (state kept?) and, for the handler edit, pressed once
more to see the new handler run. Files are restored after each run.

    hmr_vm.py react|nsh   -> ~/rouge-test/results/hmr/<which>.json
"""
import json, os, re, signal, subprocess, sys, time

T = os.path.expanduser("~/rouge-test")
VMT = os.path.join(T, "bin", "vmt")
which = sys.argv[1]
OUT = os.path.join(T, "results", "hmr")
os.makedirs(OUT, exist_ok=True)
log_path = os.path.join(T, "logs", f"hmr-{which}.log")
env = dict(os.environ)
if which == "react":
    root = os.path.join(T, "build", "rune", "react-src", "desktop", "react-rune-spike")
    src = os.path.join(root, "app", "src", "Basics.tsx")
    node = os.path.join(T, "tools", "node", "bin", "node")
    cmd = [node, os.path.join(root, "dev", "launch.mjs"), "--dev", os.path.join(root, "app", "src", "main.tsx"), "--size", "1000x760"]
    env.update(DEMO_TAB="basics", DEMO_DB=os.path.join(T, "build", "run", "hmr.db"), DO_NOT_TRACK="1")
    title = ('<Card title="COUNTER">', '<Card title="COUNTER {m}">')
    EDITS = {
        "class": [('className="text-xl font-semibold text-ink min-w-24"', 'className="text-2xl font-semibold text-ink min-w-24"')],
        "handler": [('label="+" variant="primary" onPress={() => setCount((c) => c + 1)}', 'label="+" variant="primary" onPress={() => setCount((c) => c + 2)}')],
        "state": [("  const [count, setCount] = useState(0);\n  return (", "  const [count, setCount] = useState(0);\n  const [step] = useState(5);\n  return ("),
                  ('label="+" variant="primary"', 'label={"+" + (step > 0 ? "" : "?")} variant="primary"')],
    }
    count_key, inc_key = "count", "inc"
else:
    root = os.path.join(T, "src-macos-nsh", "desktop", "macos-nsh-spike", "app")
    src = os.path.join(root, "src", "basics.tsx")
    # The NSH spike's env.sh: cargo and the Rust toolchain on PATH, NSH_HOME, CARGO_HOME and TMPDIR
    # inside build/ (nsh dev compiles the demo's native SQLite extension with cargo).
    spike = os.path.join(T, "src-macos-nsh", "desktop", "macos-nsh-spike")
    cmd = ["bash", "-c", f'SPIKE_BUILD="{T}/build/nsh"; . "{spike}/dev/env.sh"; exec nsh dev "{root}"']
    env.update(HOME=os.path.join(T, "build", "nsh", "home"), DEMO_TAB="basics", DEMO_SIZE="1000x760",
               APP_DB=os.path.join(T, "build", "run", "hmr-nsh.db"))
    title = ('<Card title="Counter">', '<Card title="Counter {m}">')
    EDITS = {
        "class": [('class="text-2xl font-bold text-zinc-900"', 'class="text-3xl font-bold text-zinc-900"')],
        "handler": [('onPress={() => count.update((c) => c + 1)} class="rounded-lg bg-indigo-600', 'onPress={() => count.update((c) => c + 2)} class="rounded-lg bg-indigo-600')],
        "state": [('  const local = signal(0); // component state', '  const step = signal(5);\n  const local = signal(0); // component state'),
                  ('<Text class="text-white">local {local()}</Text>', '<Text class="text-white">local {local()}{step() > 0 ? "" : "?"}</Text>')],
    }
    count_key, inc_key = "count", "inc"


def vmt(*a, timeout=30):
    return subprocess.run([VMT, *map(str, a)], capture_output=True, text=True, timeout=timeout).stdout.strip()


def windows_of(pids):
    for pid in pids:
        for line in vmt("windows", pid).splitlines():
            m = re.search(r"bounds=-?\d+,-?\d+,(\d+),(\d+)", line)
            if "layer=0 " in line and m and int(m.group(1)) * int(m.group(2)) > 200 * 200:
                return pid, line
    return None, None


def descendants(pid):
    out = subprocess.run(["ps", "-axo", "pid=,ppid="], capture_output=True, text=True).stdout
    kids = {}
    for l in out.splitlines():
        p, pp = map(int, l.split())
        kids.setdefault(pp, []).append(p)
    res, todo = [pid], [pid]
    while todo:
        for k in kids.get(todo.pop(), []):
            res.append(k)
            todo.append(k)
    return res


def count_val(pid):
    v = vmt("get", pid, count_key, "AXValue")
    t = vmt("get", pid, count_key, "AXTitle")
    s = v if v and v != "nil" else t
    m = re.search(r"-?\d+", s or "")
    return int(m.group()) if m else s


orig = open(src).read()
logf = open(log_path, "w")
t_launch = time.time()
p = subprocess.Popen(cmd, cwd=root, env=env, stdout=logf, stderr=subprocess.STDOUT, start_new_session=True)
res = {"which": which, "runs": []}
try:
    pid = None
    end = time.time() + 600  # nsh dev may build its host first
    while time.time() < end and pid is None:
        pid, line = windows_of(descendants(p.pid))
        time.sleep(0.5)
    res["window_after_s"] = round(time.time() - t_launch, 2)
    if pid is None:
        raise SystemExit("no window")
    time.sleep(2.0)
    m = re.search(r"bounds=(-?\d+),(-?\d+),(\d+),(\d+)", line or "")
    if m:
        x, y, w, h = map(int, m.groups())
        vmt("click", x + w - 30, y + h - 30)  # bring it to the front
    time.sleep(0.5)
    n = 0
    for kind, subs in EDITS.items():
        for run in range(3):
            n += 1
            marker = f"R{n}{kind[0]}"
            vmt("act", pid, inc_key, "AXPress")
            time.sleep(0.4)
            before = count_val(pid)
            new = orig.replace(title[0], title[1].format(m=marker), 1)
            for a, b in subs:
                assert a in new, (kind, a)
                new = new.replace(a, b, 1)
            nlog = os.path.getsize(log_path)
            t_save = time.time()
            open(src, "w").write(new)
            found = vmt("waitfor", pid, f"{marker}", 20, timeout=30)
            ms = round(1000 * (float(found.split("=")[1]) - t_save), 1) if found.startswith("found_at=") else None
            time.sleep(0.4)
            after = count_val(pid)
            check = None
            if kind == "handler":
                vmt("act", pid, inc_key, "AXPress")
                time.sleep(0.4)
                check = count_val(pid)
            if kind == "class":
                check = vmt("find", pid, count_key).splitlines()[:1]
            local = vmt("find", pid, "local ").splitlines()[:1] if which == "nsh" else None
            tail = open(log_path, errors="replace").read()[nlog:]
            worker = [json.loads(l)["saveToFrameMs"] for l in tail.splitlines() if l.startswith("{") and '"event":"hmr"' in l]
            alive = p.poll() is None and pid in descendants(p.pid)
            r = {"kind": kind, "run": run, "save_to_ax_ms": ms, "worker_save_to_frame_ms": worker[:1] or None,
                 "count_before": before, "count_after": after, "state_kept": before == after, "check": check,
                 "local": local, "same_process": alive, "log": tail[-300:]}
            res["runs"].append(r)
            print(json.dumps({k: r[k] for k in ("kind", "run", "save_to_ax_ms", "worker_save_to_frame_ms", "count_before", "count_after", "check", "same_process")}), flush=True)
            open(src, "w").write(orig)
            vmt("waitfor", pid, "Counter", 1)
            time.sleep(1.2)
finally:
    open(src, "w").write(orig)
    try:
        os.killpg(p.pid, signal.SIGTERM)
    except Exception:
        pass
    time.sleep(1)
    try:
        os.killpg(p.pid, signal.SIGKILL)
    except Exception:
        pass
    json.dump(res, open(os.path.join(OUT, f"{which}.json"), "w"), indent=1)
