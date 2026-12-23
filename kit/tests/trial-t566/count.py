#!/usr/bin/env python3
"""T566's count (a trial, never lands): which props and styles the nodes of our apps have, and what
they weigh. Runs in a headless session, over a module that has the count.   count.py OUT.json"""
import json, os, re, shutil, subprocess, sys, tempfile, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, CLI, Inspect, NODE, PAINTER_ENV, RUN, find, ids, inspect_path

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
REPO = os.path.dirname(KIT)
APPS = {
    "messages": (f"{KIT}/apps/prototypes/messages", "main.tsx", "../app.css", "messages-thread"),
    "tasks": (f"{KIT}/apps/tasks", "src/main.tsx", "src/app.css", "tasks-list-list"),
    "files": (f"{REPO}/apps/files", "src/main.tsx", "src/app.css", "files-table-list"),
}


def private(pid):
    return sum(int(l.split()[1]) for l in open(f"/proc/{pid}/smaps") if l.startswith("Private_Dirty:"))


def count(call, pid):
    kb = private(pid)
    r = call("memory", trim=True, wait=70)
    return {"private_kb": kb, "in_use": r["malloc"]["in_use"], "tree": r["tree"]["census"], "rows": r["tree"]["census_rows"]}


def app(name, work):
    folder, entry, css, list_id = APPS[name]
    bundle = f"{folder}/dist/app.mjs"
    subprocess.run([NODE, CLI, "build", "--entry", entry, "--css", css, "--out", bundle], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=120)
    env = {}
    if name == "tasks":
        d = os.path.join(work, "tasks")
        shutil.copytree(os.path.join(REPO, "tasks"), d)
        for f in os.listdir(d):  # in a group that is open, so that there is a list to scroll
            if re.match(r"T\d+", f):
                p = os.path.join(d, f)
                text = open(p).read()
                open(p, "w").write(re.sub(r"^status: .*$", "status: queued", text, count=1, flags=re.M))
        env = {"TASKS_DIR": d, "TASK_TOOL": os.path.join(REPO, "tools", "task")}
    if name == "files":
        home = os.path.join(work, "home")
        os.makedirs(os.path.join(home, "user"))
        for i in range(3000):
            open(os.path.join(home, "user", f"Document {i:04}.txt"), "w").close()
        env = {"HOME": home}
    a = App(bundle=bundle, cwd=folder, size="1000x700", env=env)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        end = time.time() + 20
        while not find(a.tree(), list_id) and time.time() < end:
            time.sleep(0.1)
        time.sleep(4)
        out = {"opened": count(a.inspect.call, a.p.pid)}
        for y in list(range(0, 9001, 500)) + [0]:  # a person's way through the first few screens and back
            a.inspect.call("scroll", id=list_id, y=y, glide=150)
            time.sleep(0.3)
        time.sleep(1)
        out["scrolled"] = count(a.inspect.call, a.p.pid)
        return out
    finally:
        a.stop()


def canvas():
    sock = inspect_path(os.path.join(RUN, "canvas.sock"))
    log = open(os.path.join(RUN, "canvas.log"), "w")
    p = subprocess.Popen([NODE, "packages/canvas/node/cli.mjs", "dev", "."], cwd=KIT, env={**os.environ, **PAINTER_ENV["cpu"], "KIT_INSPECT": sock},
                         stdout=log, stderr=log, start_new_session=True)
    try:
        ins, end, entries = Inspect(sock), time.time() + 60, []
        while time.time() < end and not entries:
            time.sleep(0.5)
            try:
                entries = ids(ins.tree(), "entry:")
            except Exception:
                pass
        out = {}
        for e in entries[::max(1, len(entries) // 40)]:
            try:
                ins.act(e)
                time.sleep(0.6)
                c = ins.call("memory", trim=True, wait=70)["tree"]
                out[e] = {"tree": c["census"], "rows": c["census_rows"]}
            except Exception as err:
                print("left out", e, str(err)[:200])
        return out
    finally:
        os.killpg(p.pid, 15)


work, out = tempfile.mkdtemp(prefix="t566-", dir="/tmp"), {}
for name in APPS:
    try:
        out[name] = app(name, work)
    except Exception as e:
        print(name, "failed:", str(e)[-1500:])
out["canvas"] = canvas()
json.dump(out, open(sys.argv[1], "w"))
shutil.rmtree(work, ignore_errors=True)
