# A one-off walk through "Environment: Try it" (T3155) with a real pointer and real keys.
import json, os, subprocess, sys, time, traceback
from pathlib import Path
root = Path(__file__).resolve().parents[3]
kit = root / "kit"
sys.path.insert(0, str(kit / "tests" / "lib"))
from kitapp import App
from driving import click, key, typed
from reading import walk

out = Path(os.environ["KIT_JOB_FILES"])
bundle = root / "build" / "walk-canvas.mjs"
bundle.parent.mkdir(exist_ok=True)
subprocess.run(["node", "--input-type=module", "-e",
    "import {bundleCanvas} from './packages/canvas/node/snapshot.mjs'; await bundleCanvas(['../apps/settings'], process.argv[1]); process.exit(0)",
    str(bundle)], cwd=kit, check=True, timeout=180)
# The focused canvas, as a design round opens it: the entry is in a real window there, which a
# confirmation needs (mayConfirm).
board = root / "build" / "walk-board"
board.mkdir(exist_ok=True)
env = {"KIT_LANG": "en", "KIT_CANVAS_MODE": "focus",
       "KIT_CANVAS_FOCUS": json.dumps({"tid": "T3155", "folder": str(board), "entries": ["Environment: Try it"]})}
S = "settings-environments-"
count = 0

def run(tag, script):
    app = App(bundle=str(bundle), cwd=str(root / "apps" / "settings"), size="1480x920", env=env)
    def nodes():
        return list(walk(app.tree()))
    def ids():
        return [n["id"] for n in nodes() if n.get("id")]
    def say(step):
        global count
        count += 1
        app.inspect.snapshot(str(out / f"{count:02d}-{tag}-{step}.png"))
        said = []
        for n in nodes():
            i = n.get("id") or ""
            t = n.get("label") or n.get("text")
            if isinstance(t, str) and t not in said and not i.startswith("settings-area"):
                said.append(t)
        print("NOTE", f"{count:02d}", tag, step, said[-45:], flush=True)
    def press(id, wait=0.7):
        if id not in ids():
            raise RuntimeError(f"no {id}; have {[i for i in ids() if 'environments' in i or 'sample' in i]}")
        click(app, id)
        time.sleep(wait)
    def gone(id, seconds=20):
        end = time.time() + seconds
        while time.time() < end:
            if not any(i.startswith(id) for i in ids()):
                return
            time.sleep(0.3)
        raise RuntimeError(f"{id} is still there")
    def has(id, seconds=20):
        end = time.time() + seconds
        while time.time() < end:
            if any(i.startswith(id) for i in ids()):
                return
            time.sleep(0.3)
        raise RuntimeError(f"{id} never came")
    try:
        app.wait_first_frame(); app.wait_sockets(); app.inspect.idle(5); time.sleep(4)
        script(say, press, gone, has, ids)
        print("NOTE done", tag, flush=True)
    except Exception as e:
        print("NOTE failed", tag, type(e).__name__, str(e)[:1500], traceback.format_exc().split("\n")[-4], flush=True)
        say("failed")
    finally:
        app.stop()

def must(condition, what):
    print("PASS" if condition else "FAIL", what, flush=True)

def cancel(say, press, gone, has, ids):
    started = lambda: any(i.startswith(S + "restart") for i in ids())
    press(S + "development"); press(S + "folders-add")
    press(S + "rebuild-button"); say("question"); press(S + "question-confirm", 1.2); say("downloading")
    must(S + "rebuild-cancel" in ids(), "Cancel is there in the download")
    must(started(), "what runs is still told as running in the download")
    press(S + "remove-button"); must(S + "question" not in ids(), "Remove does nothing in a rebuild")
    press(S + "rebuild-cancel"); say("canceled")
    must(S + "rebuild-button" in ids() and S + "question" not in ids(), "canceled without a question, the row is as before")
    must(started(), "what runs still runs after Cancel")
    press(S + "rebuild-button"); key("Return"); time.sleep(1); press("sample-downloads-offline"); say("offline")
    press(S + "rebuild-cancel"); say("canceled-offline"); press("sample-downloads-work")
    press(S + "rebuild-button"); key("Return")
    has(S + "rebuild-value"); gone(S + "rebuild-value"); say("building")
    must(not any(i.startswith(S + "rebuild-value") for i in ids()), "the build has no amounts")
    must(S + "rebuild-cancel" in ids() and started(), "Cancel is there in the build, and what runs still runs")
    press(S + "rebuild-cancel"); say("canceled-build")
    must(S + "rebuild-button" in ids() and started(), "canceled in the build, the row is as before")
    press(S + "rebuild-button"); key("Return"); has(S + "rebuild-cancel"); gone(S + "rebuild-cancel"); say("last-moment")
    must(S + "rebuild-button" not in ids() and not started(), "no Cancel in the last moment, and what ran has ended")
    has(S + "rebuild-button"); say("rebuilt")
    press(S + "rebuild-button"); say("question-nothing-runs"); key("Return"); time.sleep(0.6)
    press("sample-downloads-fail", 2.5); say("failed")

def restart(say, press, gone, has, ids):
    press(S + "development"); press(S + "folders-add"); press(S + "restart-button"); say("question")
    key("Return"); time.sleep(0.4); say("restarting"); gone(S + "restart"); say("after")
    press("settings-back"); say("list-after")

def remove(say, press, gone, has, ids):
    press(S + "development"); press(S + "remove-button"); say("question-in-use")
    press(S + "question-cancel"); say("canceled")
    press(S + "remove-button"); press(S + "question-confirm", 0.3); say("removing")
    has(S + "new"); say("list"); must(S + "development" not in ids(), "it is gone from the list")
    press(S + "experiments"); press(S + "remove-button"); say("question-no-folders"); key("Return")
    has(S + "new"); say("list-one-left")

for name, script in (("cancel", cancel), ("restart", restart), ("remove", remove)):
    run(name, script)
