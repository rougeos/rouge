#!/usr/bin/env python3
"""Step 10: hot reload, measured from saving a file to the change on screen.

    dev/hot-reload.py css N       live CSS reload: N edits of the theme file, app keeps running
    dev/hot-reload.py restart N   rebuild and restart (debug build) after an edit to Rust code

'On screen' is the first frame the app paints after the change (its own frame log, which
records the time of each painted frame), for CSS; for a restart it is the compositor's map event
of the new window plus the first painted frame. State is checked through AT-SPI: the counter on
the Basics tab lives in component state; the selected tab and the tasks live in SQLite.
Run inside the test session (dev/session.sh).
"""
import json, os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
SPIKE = os.path.dirname(HERE)
T = os.environ.get("CARGO_TARGET_DIR", os.path.expanduser("~/target/kit-spike-gtk"))
RT = "/tmp/gtk-session"
LOG = f"{RT}/hr-demo.log"
DB = f"{RT}/hr.sqlite"
THEME = f"{RT}/theme/theme.css"


def at(*a):
    p = subprocess.run([f"{HERE}/atctl.py", *a], capture_output=True, text=True, timeout=30)
    return p.stdout.strip()


def counter():
    out = at("tree", "gtk-rs-demo")
    for line in out.splitlines():
        j = json.loads(line)
        if j.get("role") == "label" and re.fullmatch(r"-?\d+", j.get("name", "")):
            return int(j["name"])


def frames():
    return [int(l.split()[1]) for l in open(LOG).read().splitlines() if l.startswith("frame ") and len(l.split()) == 2]


def launch():
    env = dict(os.environ, APP_DB=DB, APP_THEME=THEME, APP_FRAME_LOG="1", GSK_RENDERER="cairo")
    return subprocess.Popen([f"{T}/debug/gtk-rs-demo"], env=env, stdout=open(LOG, "w"), stderr=subprocess.STDOUT,
                            stdin=subprocess.DEVNULL, start_new_session=True)


def wait_for(pred, timeout=30):
    end = time.time() + timeout
    while time.time() < end:
        v = pred()
        if v:
            return v
        time.sleep(0.005)


def css(n):
    os.makedirs(os.path.dirname(THEME), exist_ok=True)
    shutil.copy(f"{SPIKE}/crates/demo/src/theme.css", THEME)
    for f in (DB, DB + "-wal", DB + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    p = launch()
    time.sleep(3)
    at("click", "gtk-rs-demo", "counter-inc"); at("click", "gtk-rs-demo", "counter-inc"); at("click", "gtk-rs-demo", "counter-inc")
    time.sleep(0.5)
    before = counter()
    colours = ["#e5484d", "#2563eb", "#16a34a", "#9333ea", "#ea580c"]
    res = []
    for i in range(n):
        base = open(f"{SPIKE}/crates/demo/src/theme.css").read()
        new = base.replace("@define-color accent #e5484d;", f"@define-color accent {colours[(i + 1) % len(colours)]};")
        nreload = open(LOG).read().count("css-reload")
        time.sleep(0.3)
        t0 = time.time() * 1000
        with open(THEME + ".tmp", "w") as f:
            f.write(new)
        os.replace(THEME + ".tmp", THEME)  # how most editors save
        ok = wait_for(lambda: open(LOG).read().count("css-reload") > nreload, 10)
        fr = wait_for(lambda: [x for x in frames() if x >= t0], 10)
        rl = [l for l in open(LOG).read().splitlines() if l.startswith("css-reload")][-1]
        parsed = float(re.search(r"parsed_ms=([\d.]+)", rl).group(1))
        res.append({"edit": i + 1, "reloaded": bool(ok), "save_to_frame_ms": round(fr[0] - t0, 1) if fr else None, "parse_ms": parsed})
        time.sleep(0.5)
    after = counter()
    subprocess.run(["grim", f"{SPIKE}/results/step10-css-reloaded.png"], timeout=20)
    p.terminate(); p.wait(5)
    print(json.dumps({"kind": "css", "edits": res, "counter_before": before, "counter_after": after, "load": open("/proc/loadavg").read().split()[:3]}))


def restart(n):
    """Edit the derived-state label's text in basics.rs (a handler-side change), rebuild, restart."""
    src = f"{SPIKE}/crates/demo/src/basics.rs"
    orig = open(src).read()
    for f in (DB, DB + "-wal", DB + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    env = dict(os.environ, CARGO_TARGET_DIR=T, CARGO_BUILD_JOBS="3")
    subprocess.run(["cargo", "build", "-p", "gtk-rs-demo"], cwd=SPIKE, env=env, capture_output=True, timeout=600)
    p = launch()
    time.sleep(3)
    subprocess.run([f"{HERE}/sql.py", DB, "tab", "tasks"], timeout=10)
    time.sleep(0.5)
    res = []
    try:
        for i in range(n):
            word = ["doubled", "twice", "times two", "x2"][(i + 1) % 4]
            new = re.sub(r'"\{\} is \{\}; [^"]*\{\}"', f'"{{}} is {{}}; {word} {{}}"', open(src).read())
            t0 = time.time()
            open(src, "w").write(new)
            b0 = time.time()
            r = subprocess.run(["cargo", "build", "-p", "gtk-rs-demo"], cwd=SPIKE, env=env, capture_output=True, text=True, timeout=600)
            b1 = time.time()
            p.terminate(); p.wait(5)
            p = launch()
            fr = wait_for(lambda: frames(), 30)
            t1 = fr[0] / 1000 if fr else None
            time.sleep(1.0)
            tab_kept = '"id": "task-list"' in at("tree", "gtk-rs-demo")
            res.append({"edit": i + 1, "build_s": round(b1 - b0, 2), "save_to_first_frame_s": round(t1 - t0, 2) if t1 else None,
                        "build_ok": r.returncode == 0, "tab_kept_from_sqlite": tab_kept})
    finally:
        open(src, "w").write(orig)
        p.terminate(); p.wait(5)
    print(json.dumps({"kind": "restart", "edits": res, "load": open("/proc/loadavg").read().split()[:3]}))


if __name__ == "__main__":
    {"css": css, "restart": restart}[sys.argv[1]](int(sys.argv[2]) if len(sys.argv) > 2 else 5)
