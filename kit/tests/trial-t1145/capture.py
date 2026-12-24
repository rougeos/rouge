#!/usr/bin/env python3
"""T1100's count (a trial, never lands): the batches of our apps as they are sent, a folder an app.
Runs in a headless session, over a module that keeps them.   capture.py FOLDER"""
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


def keep(name):
    os.environ["T1100_OUT"] = d = os.path.join(sys.argv[1], name)
    os.makedirs(d)
    return d


def app(name, work):
    folder, entry, css, list_id = APPS[name]
    bundle = f"{folder}/dist/app.mjs"
    subprocess.run([NODE, CLI, "build", "--entry", entry, "--css", css, "--out", bundle], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=120)
    env = {"T1100_OUT": keep(name)}
    if name == "tasks":
        d = os.path.join(work, "tasks")
        shutil.copytree(os.path.join(REPO, "tasks"), d)
        for f in os.listdir(d):  # in a group that is open, so that there is a list to scroll
            if re.match(r"T\d+", f):
                p = os.path.join(d, f)
                text = open(p).read()
                open(p, "w").write(re.sub(r"^status: .*$", "status: queued", text, count=1, flags=re.M))
        env |= {"TASKS_DIR": d, "TASK_TOOL": os.path.join(REPO, "tools", "task")}
    if name == "files":
        home = os.path.join(work, "home")
        os.makedirs(os.path.join(home, "user"))
        data = os.path.join(home, "apps", "com.rougeos.Files", "data")
        os.makedirs(data)
        for i in range(3000):
            open(os.path.join(home, "user", f"Document {i:04}.txt"), "w").close()
        env |= {"HOME": home, "XDG_DATA_HOME": data}
    a = App(bundle=bundle, cwd=folder, size="1000x700", env=env)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        end = time.time() + 20
        while not find(a.tree(), list_id) and time.time() < end:
            time.sleep(0.1)
        time.sleep(4)
        for y in list(range(0, 9001, 500)) + [0]:  # a person's way through the first few screens and back
            a.inspect.call("scroll", id=list_id, y=y, glide=150)
            time.sleep(0.3)
        time.sleep(1)
    finally:
        a.stop()


def canvas(is_kept=True):
    if is_kept:
        keep("canvas")
    else:
        os.environ.pop("T1100_OUT", None)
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
        for e in entries[::max(1, len(entries) // 40)]:
            try:
                ins.act(e)
                time.sleep(0.6)
            except Exception as err:
                print("left out", e, str(err)[:200])
        pid = ins.call("memory").get("pid") or next(int(x) for x in subprocess.run(["pgrep", "-g", str(p.pid)], capture_output=True, text=True).stdout.split()[::-1] if any("node_addon" in l or ".node" in l for l in open(f"/proc/{x}/maps")))
        private = sum(int(l.split()[1]) for l in open(f"/proc/{pid}/smaps") if l.startswith("Private_Dirty:")) / 1024
        print(f"canvas, {len(entries)} entries, {'kept' if is_kept else os.environ.get('KIT_ADDON', '').split('/')[-1]}: private {private:.1f} MB, in use {ins.call('memory')['malloc']['in_use'] / 2**20:.1f} MB", flush=True)
    finally:
        os.killpg(p.pid, 15)


work = tempfile.mkdtemp(prefix="t1100-", dir="/tmp")
if sys.argv[1] == "canvas":  # memory alone, with the module of KIT_ADDON
    canvas(False)
    sys.exit()
for name in APPS:
    try:
        app(name, work)
    except Exception as e:
        print(name, "failed:", str(e)[-1500:])

try:
    canvas()
except Exception as e:
    print("canvas failed:", str(e)[-1500:])
shutil.rmtree(work, ignore_errors=True)
