#!/usr/bin/env python3
"""Dev mode (Vite + Fast Refresh) on macOS: launch inactive, edit a string in app/src/Basics.tsx of
the scratch copy, see the new text in Rune's tree, restore the file.

    python3 react/hmr.py RUNTIME REACT_DIR RUN_DIR OUT.json
"""
import json, os, re, shutil, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "dev"))
from rune_inspect import call  # noqa: E402

rt, react, run, out = sys.argv[1:5]
sock = os.path.join(run, f"hmr-{rt}.sock")
if os.path.exists(sock):
    os.remove(sock)
src = os.path.join(react, "app/src/Basics.tsx")
orig = open(src).read()
env = dict(os.environ, RUNE_OPEN_INACTIVE="1", DEMO_DB=os.path.join(run, "hmr.db"), DEMO_TAB="basics", DO_NOT_TRACK="1")
t0 = time.monotonic()
p = subprocess.Popen([shutil.which(rt), os.path.join(react, "dev/launch.mjs"), "--dev", os.path.join(react, "app/src/main.tsx"),
                      "--size", "900x700", "--", "--inspect-socket", sock], env=env, cwd=run,
                     stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
res = {"runtime": rt}
n = [0]


def pump():
    n[0] += 1
    name = f"hmr-pump-{n[0]}.png"
    try:
        call(sock, "snap", {"path": name}, timeout=5)
    except Exception:
        pass
    if os.path.exists(os.path.join(run, name)):
        os.remove(os.path.join(run, name))


def seen(t, secs):
    end = time.monotonic() + secs
    while time.monotonic() < end:
        try:
            r, _ = call(sock, "tree", {}, timeout=5)
            if t in json.dumps(r, ensure_ascii=False):
                return True
            pump()
        except Exception:
            pass
        time.sleep(0.05)
    return False


try:
    while not os.path.exists(sock) and time.monotonic() - t0 < 60:
        time.sleep(0.05)
    # Any text the Basics screen shows, to know it is up.
    marker = "Type a name" if '"Type a name"' in orig else None
    res["first_screen_ms"] = round((time.monotonic() - t0) * 1000) if marker and seen(marker, 60) else None
    res["marker"] = marker
    if marker:
        t1 = time.monotonic()
        open(src, "w").write(orig.replace(marker, marker + " (hot)", 1))
        res["hot_update_seen"] = seen(marker + " (hot)", 15)
        res["edit_to_tree_ms"] = round((time.monotonic() - t1) * 1000)
finally:
    open(src, "w").write(orig)
    p.terminate()
    try:
        p.wait(timeout=5)
    except Exception:
        p.kill()
    log = p.stdout.read() if p.stdout else ""
    res["log"] = [l for l in log.replace(os.path.abspath(react), "<react-rune-spike>").replace(os.path.expanduser("~"), "~").splitlines() if l.strip()][-10:]
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res, indent=1))
