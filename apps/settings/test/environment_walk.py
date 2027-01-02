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

def make(say, press, gone, has, ids):
    print("NOTE ids", [i for i in ids() if "sample" in i], flush=True)
    say("list")
    press("settings-area-general"); press("settings-area-environments"); say("way-in")
    press(S + "new"); say("dialog")
    typed("Alone"); press(S + "draft-remove-0"); say("dialog-no-folders")
    key("Return"); time.sleep(1.5); say("downloading")
    press("sample-downloads-offline"); say("offline")
    press("settings-back"); say("list-offline")
    press("sample-downloads-fail"); time.sleep(3); say("list-failed")
    press(S + "new-1"); say("failed-page")
    press("sample-downloads-work"); press(S + "download-button"); say("again")
    gone(S + "download"); say("ready")
    press(S + "folders-add"); say("folder-added")
    press(S + "folders-remove-0"); say("last-removed")

def change(say, press, gone, has, ids):
    press(S + "development"); say("page")
    press(S + "folders-add"); say("restart-needed")
    press("settings-back"); say("list-restart-needed"); press(S + "development")
    press(S + "restart-button"); say("question")
    key("Escape"); time.sleep(0.5); say("escaped")
    press(S + "restart-button"); key("Return"); time.sleep(0.4); say("restarting")
    gone(S + "restart"); say("restarted")
    press(S + "folders-remove-1"); press(S + "folders-remove-0"); say("no-folders")
    press(S + "rename"); typed("Workshop"); say("rename"); key("Return"); time.sleep(0.8); say("renamed")
    press(S + "color-purple"); say("color")
    press("settings-back"); say("list")

def rebuild(say, press, gone, has, ids):
    press(S + "development"); press(S + "rebuild-button"); say("question")
    key("Escape"); time.sleep(0.5); say("escaped")
    press(S + "rebuild-button"); press(S + "question-confirm", 1.5); say("rebuilding")
    press("sample-downloads-offline"); say("offline")
    press("settings-back"); say("list-offline"); press(S + "development")
    press("sample-downloads-fail", 3); say("failed")
    press("sample-downloads-work"); press(S + "rebuild-button", 1.2); say("again")
    has(S + "rebuild-button"); say("rebuilt")

def remove(say, press, gone, has, ids):
    press(S + "development"); press(S + "remove-button"); say("question-in-use")
    press(S + "question-cancel"); say("canceled")
    press(S + "remove-button"); key("Return"); time.sleep(0.4); say("removing")
    has(S + "new"); say("list")
    press(S + "experiments"); press(S + "remove-button"); say("question-no-folders"); key("Return")
    has(S + "new"); press(S + "website"); press(S + "remove-button"); say("question-idle"); key("Return")
    has(S + "none"); say("none-left")
    press("sample-start"); say("starts"); key("Down"); key("Down"); key("Return"); time.sleep(1); say("older-list")
    press(S + "website"); say("older-page")

def link(say, press, gone, has, ids):
    press(S + "experiments"); press(S + "code"); say("question"); key("Return"); time.sleep(0.8); say("linked")

for name, script in (("make", make), ("change", change), ("rebuild", rebuild), ("remove", remove), ("link", link)):
    run(name, script)
