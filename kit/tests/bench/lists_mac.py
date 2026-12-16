#!/usr/bin/env python3
"""The list measurements on macOS, off screen: the demo runs with the renderer's headless host on
the GPU (no window, as `kit-canvas snapshot` runs on a Mac), and the lists are scrolled through
the inspect interface only (jumps and glides; no input is sent to the system). Reports, per list
and script, the frames with empty rows and each frame's own work (update plus encode).
Run through tests/bench/lists_mac.sh, which sets up the macOS build's environment."""
import argparse, json, os, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kitapp import ROOT, RESULTS, line_call  # noqa: E402
import lists  # noqa: E402

TARGETS = {"jump": [(200000, None), (40000, None), (250000, None), (1000, None), (120000, None)],
           "glide": [(180000, 300), (20000, 300), (260000, 300)]}


def call(sock, op, wait=30, **kw):
    r = line_call(sock, dict(op=op, **kw), wait)
    if "error" in r:
        raise RuntimeError(f"{op}: {r['error']}")
    return r["ok"]


def run(tab, script, size, scale, mode):
    tmp = tempfile.mkdtemp(prefix="kl-", dir=os.environ.get("KIT_LISTS_TMP"))
    # Relative to the kit folder, both processes' working directory: a socket's path is limited
    # to 104 bytes on macOS, and a checkout's absolute path can be longer.
    os.chdir(ROOT)
    sock = os.path.relpath(os.path.join(tmp, "i.sock"), ROOT)
    env = dict(os.environ, KIT_INSPECT=sock, DEMO_TAB=tab, DEMO_DB=os.path.join(tmp, "demo.db"), KIT_LIST_TRACE="1")
    if mode != "sync":
        env["KIT_ROWS_SYNC"] = "0"
    if mode == "fixed":
        env["KIT_VLIST_AHEAD"] = "fixed"
    cmd = ["node", os.path.join(ROOT, "packages/react/node/cli.mjs"), "start",
           "--bundle", os.path.join(ROOT, "apps/demo/dist/app.mjs"), "--size", size, "--", "--realtime", "--scale", str(scale)]
    err = open(os.path.join(tmp, "app.err"), "w")
    p = subprocess.Popen(cmd, env=env, stdout=subprocess.DEVNULL, stderr=err, cwd=ROOT)
    try:
        t0 = time.time()
        while not os.path.exists(sock):
            if p.poll() is not None or time.time() - t0 > 60:
                raise RuntimeError("the app did not start: " + open(err.name).read()[-800:])
            time.sleep(0.2)
        time.sleep(3)
        lid = lists.LIST[tab]
        call(sock, "scroll", id=lid, y=0)
        time.sleep(0.5)
        call(sock, "lists", record=True)
        for y, glide in TARGETS[script]:
            if glide:
                call(sock, "scroll", id=lid, y=y, glide=glide)
                time.sleep(1.2)
            else:
                call(sock, "scroll", id=lid, y=y)
                time.sleep(0.6)
        time.sleep(1)
        rec = call(sock, "lists", record=False)
        res = lists.analyse(rec, lid)
        res.update(tab=tab, script=script, mode=mode, size=size, scale=scale)
        return res
    finally:
        p.terminate()
        try:
            p.wait(10)
        except subprocess.TimeoutExpired:
            p.kill()


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--size", default="800x600")
    ap.add_argument("--scale", type=int, default=2)
    ap.add_argument("--repeat", type=int, default=2)
    ap.add_argument("--out", default=os.path.join(RESULTS, "lists-mac.json"))
    args = ap.parse_args()
    out = []
    for _ in range(args.repeat):
        for tab, mode in (("big", "fixed"), ("big", "sync"), ("template", "sync")):
            for script in ("jump", "glide"):
                r = run(tab, script, args.size, args.scale, mode)
                print(json.dumps({k: r.get(k) for k in ("tab", "mode", "script", "frames", "blank_frames", "most_empty_rows", "frame_work_ms", "frame_ms", "waits")}), flush=True)
                out.append(r)
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    json.dump(out, open(args.out, "w"), indent=1)
