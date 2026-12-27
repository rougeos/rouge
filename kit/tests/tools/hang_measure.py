#!/usr/bin/env python3
"""T2211, for measuring only, to be taken out before it lands: how long a sound desktop program's
drawing thread and app thread take to answer, under our compositor (the probe in busy.rs)."""
import os, re, shutil, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
SHELL = os.path.join(KIT, "apps", "shell")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import CLI, NODE  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402


def hog(kind):
    if kind == "cpu":
        return [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(4 * os.cpu_count())]
    # All the memory that is free but 300 MB, touched again and again.
    free = int(re.search(r"MemAvailable:\s+(\d+)", open("/proc/meminfo").read()).group(1)) // 1024
    code = ("import time\nopen('/proc/self/oom_score_adj','w').write('1000')\n"
            f"b=bytearray({max(free - 300, 100)}*1024*1024)\n"
            "while True:\n for i in range(0,len(b),4096): b[i]=(b[i]+1)&255\n")
    p = [subprocess.Popen([sys.executable, "-c", code])]
    print("memory: free MB before", free, flush=True)
    time.sleep(8)
    return p


def run(name, seconds, load=None, lock=False, launcher=False, locked_start=False):
    work = tempfile.mkdtemp(prefix="kit-hang-", dir="/tmp")
    env = dict(os.environ, XDG_RUNTIME_DIR=work, XDG_CACHE_HOME=os.path.join(work, "cache"), MESA_SHADER_CACHE_DISABLE="true",
               ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SYSTEM_HELPER="/nonexistent", KIT_HANG_MEASURE="redraw" if lock else "on")
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(work, "compositor.log")
    text = lambda: open(log_path, errors="replace").read()
    hogs = hog(load) if load else []
    t0 = time.monotonic()
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "desktop", "--control",
                             "--no-shell-folders", "--wallpaper", "none", *(["--start", "locked"] if locked_start else []), "--shell-reserving",
                             f"{NODE} {CLI} start --app {SHELL} --bundle {os.path.join(SHELL, 'dist', 'app.mjs')}"],
                            cwd=KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
    ctl = os.path.join(work, "desktop.control")
    try:
        first = wait_for(lambda: "hang-measure first-frame" in text(), 20 if locked_start else 150)
        wall = round((time.monotonic() - t0) * 1000)
        time.sleep(3)
        if launcher and first:
            for code, state in [(125, "press"), (57, "press"), (57, "release"), (125, "release")]:
                ask(ctl, {"cmd": "test_key", "code": code, "state": state})
        if lock and first:
            print(name, "lock:", ask(ctl, {"cmd": "test_lock", "event": "sleep"}), flush=True)
        time.sleep(seconds)
        log = text()
        get = lambda what: re.findall(rf"hang-measure {what} at=(\d+)", log)
        maxima = lambda what: [int(v) for v in re.findall(rf"hang-measure {what} ms=(\d+)", log)]
        now = re.findall(r"hang-measure now (.*)", log)
        print(f"RESULT {name}: wall_to_first_frame={wall if first else 'NEVER'} began={get('began')} draw={get('first-draw')} "
              f"app={get('first-app')} frame={get('first-frame')} max_draw={max(maxima('max-draw'), default=0)} "
              f"max_app={max(maxima('max-app'), default=0)} last: {now[-1] if now else None} ends={log.count('ended (')}", flush=True)
        if locked_start:
            print(name, "lock:", [l for l in log.splitlines() if "lock" in l.lower()][:6], flush=True)
        elif not first:
            print(log[-3000:])
    finally:
        comp.terminate()
        try:
            comp.wait(5)
        except subprocess.TimeoutExpired:
            comp.kill()
        for h in hogs:
            h.kill()
            h.wait()
        shutil.rmtree(work, ignore_errors=True)


print("cpus", os.cpu_count(), flush=True)
for i in range(3):
    run(f"cold-{i}", 30, launcher=True)
for i in range(5):
    run(f"cold-busy-{i}", 30, load="cpu", launcher=True)
run("starts-locked", 90, locked_start=True)
run("starts-locked-busy", 90, load="cpu", locked_start=True)
