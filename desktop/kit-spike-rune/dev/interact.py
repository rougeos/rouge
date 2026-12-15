#!/usr/bin/env python3
"""Steps 1, 2, 5, 6 and 8 live, at scale 1.5, with real compositor input (dev/input.sh), inside a
session from dev/session.sh. Writes screenshots and results/interact.json.

    interact.py [cpu|vk|auto]     RUNE_CPU_FIRST=only | off | unset
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from rune_inspect import call  # noqa: E402

mode = sys.argv[1] if len(sys.argv) > 1 else "auto"
RES = os.path.join(HERE, "..", "results")
work = os.path.expanduser(f"~/rune-spike/run/interact-{mode}"); subprocess.run(["rm", "-rf", work]); os.makedirs(work)
sock = os.path.join(work, "i.sock")
env = dict(os.environ, DEMO_DB=os.path.join(work, "demo.db"), DEMO_TAB="basics", RUNE_GPU_LOG="1")
if mode == "cpu":
    env["RUNE_CPU_FIRST"] = "only"
elif mode == "vk":
    env["RUNE_CPU_FIRST"] = "off"
log = open(os.path.join(work, "demo.log"), "w")
app = subprocess.Popen([os.path.expanduser("~/rune-spike/target/release/rune-demo"), "--inspect-socket", sock], env=env, stdout=log, stderr=log)
out = {"mode": mode, "load": open("/proc/loadavg").read().split()[:3]}


def sh(*a):
    subprocess.run([os.path.join(HERE, "input.sh"), *a], check=True, timeout=30)


def tree():
    return call(sock, "tree", {})[0]["result"]


def node(key, t=None):
    def f(n):
        if isinstance(n, dict):
            if n.get("key") == key:
                return n
            for v in n.values():
                r = f(v)
                if r:
                    return r
        elif isinstance(n, list):
            for v in n:
                r = f(v)
                if r:
                    return r
    return f(t or tree())


def click(key):
    b = node(key)["bounds"]
    sh("click", str(int(b[0] + b[2] / 2)), str(int(b[1] + b[3] / 2)))
    time.sleep(0.25)


def shot(name):
    subprocess.run(["grim", os.path.join(RES, name)], timeout=10)


for _ in range(200):
    if os.path.exists(sock):
        break
    time.sleep(0.05)
time.sleep(1.0)

# Step 1/2: pointer and keyboard.
for _ in range(3):
    click("inc")
out["count_after_3_clicks"] = node("count").get("name")
click("name")
sh("type", "Zoë")
time.sleep(0.3)
out["name_field"] = node("name").get("value") or node("name").get("text")
out["greeting"] = node("greeting").get("name")
click("load"); time.sleep(1.5)
shot(f"live-basics-{mode}.png")

# Agent access by key over the inspect socket, no pointer: click "inc" and time it.
t = tree(); rev = t.get("revision")
t0 = time.monotonic()
a, _ = call(sock, "action", {"revision": rev, "key": "inc", "action": "click"})
out["inspect_click_ms"] = round((time.monotonic() - t0) * 1000, 1)
out["inspect_click_reply"] = a.get("result", a.get("error"))
out["count_after_inspect_click"] = node("count").get("name")

# Step 6: right-to-left editing with the real keyboard.
click("tab-text"); time.sleep(0.5)
click("rtl-field")
sh("key", "ctrl+a", "BackSpace")
sh("type", "مرحبا بالعالم")
sh("key", "Home")
sh("type", "«")
sh("key", "End", "Left", "Left")
sh("type", "X")
time.sleep(0.3)
n = node("rtl-field")
out["rtl_field"] = n.get("value") or n.get("text")
shot(f"live-text-{mode}.png")

# Step 8: motion. Spring toggle, then a screen transition sampled mid-flight.
click("tab-visual"); time.sleep(0.6)
click("toggle-spring")
time.sleep(0.08); shot(f"live-spring-mid-{mode}.png")
time.sleep(1.0); shot(f"live-spring-end-{mode}.png")
click("next")
time.sleep(0.12); shot(f"live-transition-mid-{mode}.png")
time.sleep(1.0)
click("shuffle"); time.sleep(0.1); shot(f"live-shuffle-mid-{mode}.png")
time.sleep(1.0)
click("spin"); time.sleep(1.0)
f0 = call(sock, "hello")[0]["result"]["frame"]; time.sleep(2.0); f1 = call(sock, "hello")[0]["result"]["frame"]
out["visual_running_fps"] = (f1 - f0) / 2.0
shot(f"live-visual-running-{mode}.png")
click("spin"); time.sleep(1.5)
f0 = call(sock, "hello")[0]["result"]["frame"]; time.sleep(3.0); f1 = call(sock, "hello")[0]["result"]["frame"]
out["visual_idle_frames_3s"] = f1 - f0

app.terminate()
try:
    app.wait(5)
except subprocess.TimeoutExpired:
    app.kill()
out["gpu_log"] = [l.strip() for l in open(os.path.join(work, "demo.log")) if l.startswith("rune:")][:12]
json.dump(out, open(os.path.join(RES, f"interact-{mode}.json"), "w"), indent=1, ensure_ascii=False)
print(json.dumps(out, indent=1, ensure_ascii=False))
