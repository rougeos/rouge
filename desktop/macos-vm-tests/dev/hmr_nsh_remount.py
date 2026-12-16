#!/usr/bin/env python3
"""Follow-up to hmr_vm.py nsh: `nsh dev` rebuilt and sent every edit ("rebuilt App.tsx, 1 device")
but the window never showed it. Does the update appear once the screen is mounted again?
Edit the counter card's title, wait 3 s, look; switch to the Tasks tab and back, look again.
Three runs, then the same with an edit to the root App.tsx (a tab label).
-> ~/rouge-test/results/hmr/nsh-remount.json
"""
import json, os, subprocess, time

sys_path = os.path.dirname(os.path.abspath(__file__))
import sys  # noqa: E402
sys.argv = [sys.argv[0], "nsh"]
T = os.path.expanduser("~/rouge-test")
VMT = os.path.join(T, "bin", "vmt")
spike = os.path.join(T, "src-macos-nsh", "desktop", "macos-nsh-spike")
root = os.path.join(spike, "app")
env = dict(os.environ, HOME=os.path.join(T, "build", "nsh", "home"), DEMO_TAB="basics", DEMO_SIZE="1000x760",
           APP_DB=os.path.join(T, "build", "run", "hmr-nsh.db"))
log = open(os.path.join(T, "logs", "hmr-nsh-remount.log"), "w")
p = subprocess.Popen(["bash", "-c", f'SPIKE_BUILD="{T}/build/nsh"; . "{spike}/dev/env.sh"; exec nsh dev "{root}"'],
                     cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)


def vmt(*a):
    return subprocess.run([VMT, *map(str, a)], capture_output=True, text=True, timeout=40).stdout.strip()


def host_pid():
    out = subprocess.run(["pgrep", "-f", "nsh-app-kit-sqlite-macos-host"], capture_output=True, text=True).stdout.split()
    return int(out[0]) if out else None


res = {"runs": []}
try:
    pid = None
    for _ in range(600):
        pid = host_pid()
        if pid and "layer=0" in vmt("windows", pid):
            break
        time.sleep(0.5)
    time.sleep(3)
    line = [l for l in vmt("windows", pid).splitlines() if "layer=0" in l][0]
    x, y, w, h = map(int, line.split("bounds=")[1].split()[0].split(","))
    vmt("click", x + w - 30, y + h - 30)
    for name, path, old, fmt in [("basics card title", os.path.join(root, "src", "basics.tsx"), '<Card title="Counter">', '<Card title="Counter {m}">'),
                                 ("root tab label", os.path.join(root, "App.tsx"), "accessibilityLabel={t}", 'accessibilityLabel={{t + "{m}"}}')]:
        src = open(path).read()
        if old is None:  # find the Tasks tab's label in App.tsx
            for cand in ('"Tasks"', "'Tasks'", ">Tasks<"):
                if cand in src:
                    old, fmt = cand, cand.replace("Tasks", "Tasks {m}")
                    break
        if old is None or old not in src:
            res["runs"].append({"edit": name, "error": "pattern not found"})
            continue
        for run in range(3):
            m = f"M{run}{name[0]}"
            t0 = time.time()
            open(path, "w").write(src.replace(old, fmt.format(m=m), 1))
            r1 = vmt("waitfor", pid, m, 3)
            seen_in_place = r1.startswith("found_at")
            vmt("act", pid, "tab-tasks", "AXPress")
            time.sleep(0.5)
            vmt("act", pid, "tab-basics", "AXPress")
            r2 = vmt("waitfor", pid, m, 3)
            res["runs"].append({"edit": name, "run": run, "seen_without_remount": seen_in_place,
                                "seen_after_tab_switch": r2.startswith("found_at"),
                                "ms_to_seen": round(1000 * (float((r1 if seen_in_place else r2).split("=")[1]) - t0)) if (seen_in_place or r2.startswith("found_at")) else None})
            print(json.dumps(res["runs"][-1]), flush=True)
            open(path, "w").write(src)
            time.sleep(2)
finally:
    for path in (os.path.join(root, "src", "basics.tsx"), os.path.join(root, "App.tsx")):
        subprocess.run(["git", "-C", root, "checkout", "--", path])
    import signal
    try:
        os.killpg(p.pid, signal.SIGTERM)
        time.sleep(1)
        os.killpg(p.pid, signal.SIGKILL)
    except Exception:
        pass
    os.makedirs(os.path.join(T, "results", "hmr"), exist_ok=True)
    json.dump(res, open(os.path.join(T, "results", "hmr", "nsh-remount.json"), "w"), indent=1)
