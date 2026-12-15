#!/usr/bin/env python3
"""In-app checks of the React-on-Rune demo on macOS, with no synthetic system input: everything is
driven through Rune's inspect socket (its own `action` method) and a write from another process.

    python3 react/check.py RUNTIME(node|bun) REACT_DIR RUN_DIR OUT.json

Opens one small window without taking focus (RUNE_OPEN_INACTIVE=1) and closes it at the end.
"""
import json, os, shutil, sqlite3, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "dev"))
from rune_inspect import call  # noqa: E402

rt, react, run, out = sys.argv[1:5]
os.makedirs(run, exist_ok=True)
sock = os.path.join(run, f"{rt}.sock")
db = os.path.join(run, f"check-{rt}.db")
for p in (sock, db, db + "-wal", db + "-shm"):
    if os.path.exists(p):
        os.remove(p)
env = dict(os.environ, RUNE_OPEN_INACTIVE="1", DEMO_DB=db, DEMO_TAB="tasks", DO_NOT_TRACK="1")
exe = shutil.which(rt)
cmd = [exe, os.path.join(react, "dev/launch.mjs"), "--bundle", os.path.join(react, "dist/app.mjs"), "--size", "900x700",
       "--", "--inspect-socket", sock]
t0 = time.monotonic()
p = subprocess.Popen(cmd, env=env, cwd=run, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
res = {"runtime": rt, "version": subprocess.run([exe, "--version"], capture_output=True, text=True).stdout.strip(),
       "load": [round(x, 2) for x in os.getloadavg()], "checks": {}}


def tree():
    r, _ = call(sock, "tree", {}, timeout=5)
    return r.get("result", {})


def text(t):
    return json.dumps(t, ensure_ascii=False)


def wait_for(pred, secs=8):
    end = time.monotonic() + secs
    while time.monotonic() < end:
        try:
            t = tree()
            if pred(t):
                return t
        except Exception:
            pass
        time.sleep(0.02)
    return None


PUMPS = [0]


def pump():
    """When the window is covered, macOS stops its display link and Rune draws no frame; Rune's
    own `snap` renders one offscreen. Used to let a step's frame happen while the window is hidden."""
    PUMPS[0] += 1
    name = f"pump-{rt}-{PUMPS[0]}.png"
    try:
        call(sock, "snap", {"path": name}, timeout=5)
    finally:
        if os.path.exists(os.path.join(run, name)):
            os.remove(os.path.join(run, name))


def wait_text(t, secs=5):
    end = time.monotonic() + secs
    t0 = time.monotonic()
    while time.monotonic() < end:
        if t in text(tree()):
            return True, round((time.monotonic() - t0) * 1000, 1), None
        pump()
        time.sleep(0.01)
    return False, None, "not seen"


def act(key, action="click"):
    for _ in range(20):
        rev = tree().get("revision")
        r, ms = call(sock, "action", {"revision": rev, "key": key, "action": action})
        if "stale tree revision" not in json.dumps(r):
            return r.get("result", r.get("error")), round(ms, 1)
        pump()
    return r.get("result", r.get("error")), round(ms, 1)


try:
    while not os.path.exists(sock) and time.monotonic() - t0 < 20:
        time.sleep(0.01)
    t = wait_for(lambda t: "Write the view in TSX" in text(t), 20)
    res["tree_with_tasks_wall_ms"] = round((time.monotonic() - t0) * 1000, 1)
    res["checks"]["tasks_rendered"] = t is not None

    # A write from another process reaches the live query through the file watcher (fs.watch on macOS).
    t1 = time.monotonic()
    c = sqlite3.connect(db)
    c.execute("INSERT INTO tasks (title) VALUES ('Written by another process')")
    c.commit()
    c.close()
    ok, ms, r = wait_text("Written by another process", 5)
    res["checks"]["external_write_seen"] = ok
    res["external_write_ms"] = round((time.monotonic() - t1) * 1000, 1) if ok else None
    res["external_write_wait_reply"] = r
    h, _ = call(sock, "hello", {})
    res["frame_after_write"] = h.get("result", {}).get("frame")

    # Toggle a task with Rune's own action, then see the open count change.
    before = text(tree())
    r, ms = act("check-3")
    t = wait_for(lambda t: text(t) != before and "check-3" in text(t), 3)
    res["checks"]["action_click_check"] = {"reply": r, "ms": ms, "tree_changed": t is not None}

    # Switch tabs through the inspect action and see each screen mount.
    for tab in ("basics", "big", "text", "motion", "bench", "tasks"):
        try:
            r, ms = act(f"tab-{tab}")
            wait_text(f"screen-{tab}", 3)
            t = wait_for(lambda t: f"screen-{tab}" in text(t), 2)
            res["checks"][f"tab_{tab}"] = {"ms": ms, "mounted": t is not None, "reply": r if not isinstance(r, dict) or "dispatched" not in r else "dispatched"}
        except Exception as e:
            res["checks"][f"tab_{tab}"] = {"error": str(e)}

    # One snapshot of our own window, through Rune's own snapshot method.
    shot = f"react-{rt}.png"
    if os.path.exists(os.path.join(run, shot)):
        os.remove(os.path.join(run, shot))
    try:
        r, ms = call(sock, "snap", {"path": shot}, timeout=15)
        res["snap"] = {"reply": r.get("result", r.get("error")), "ms": round(ms, 1)}
    except Exception as e:
        res["snap"] = {"error": str(e)}

    pid = p.pid
    kids = subprocess.run(["pgrep", "-P", str(pid)], capture_output=True, text=True).stdout.split()
    fp = subprocess.run(["footprint", "-p", str(pid)], capture_output=True, text=True, timeout=30).stdout
    for line in fp.splitlines():
        if "phys_footprint:" in line:
            res["footprint"] = line.split("phys_footprint:")[1].strip()
    res["rss_kb"] = int(subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, text=True).stdout.strip() or 0)
    res["child_processes"] = len(kids)
    try:
        call(sock, "quit", {"confirm": True}, timeout=3)
    except Exception:
        pass
finally:
    try:
        p.wait(timeout=5)
    except Exception:
        p.kill()
    res["exit_code"] = p.returncode
    log = p.stdout.read() if p.stdout else ""
    res["log_tail"] = log.replace(os.path.abspath(react), "<react-rune-spike>").replace(os.path.expanduser("~"), "~").splitlines()[-12:]
    with open(out, "w") as f:
        json.dump(res, f, indent=1)
    print(json.dumps(res, indent=1))
