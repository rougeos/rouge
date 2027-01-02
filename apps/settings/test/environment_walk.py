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

def again(say, press, gone, has, ids):
    asks = lambda: S + "question-confirm" in ids()
    press(S + "development"); press(S + "rebuild-button"); key("Return"); time.sleep(0.5)
    press("sample-downloads-fail", 2.5); say("failed"); press("sample-downloads-work")
    press(S + "rebuild-button"); say("question"); must(asks(), "with a terminal open, Try Again asks")
    key("Escape"); time.sleep(0.5); say("escaped")
    must(not asks() and S + "rebuild-cancel" not in ids(), "Escape starts nothing")
    press(S + "rebuild-button"); press(S + "question-confirm"); say("again")
    must(not asks() and S + "rebuild-cancel" in ids(), "confirmed, it rebuilds")
    press("sample-downloads-fail", 2.5); press("sample-downloads-work"); press("sample-terminals-closed"); say("failed-closed")
    press(S + "rebuild-button"); say("at-once")
    must(not asks() and S + "rebuild-cancel" in ids(), "with nothing running, Try Again goes on at once")
    press("sample-downloads-fail", 2.5); press("sample-downloads-work"); press("sample-terminals-open"); press(S + "rebuild-button"); say("opened-since")
    must(asks(), "with a terminal opened since the failure, Try Again asks"); key("Return"); time.sleep(0.6)
    must(S + "rebuild-cancel" in ids(), "Return confirms it")

def stopping(say, press, gone, has, ids):
    press(S + "development"); press(S + "folders-add"); press(S + "restart-button"); say("question")
    key("Return"); time.sleep(0.3); say("row"); gone(S + "restart"); say("after")
    must(S + "rebuild-button" in ids(), "the page is as before after the stop")
    press(S + "folders-remove-1"); must(not any(i.startswith(S + "restart") for i in ids()), "no restart is asked for while nothing runs")

def starts(say, press, gone, has, ids):
    press(S + "development"); press("sample-start"); key("Down"); key("Return"); time.sleep(0.8); say("none")
    must(any(i.startswith(S + "none") for i in ids()), "another start shows its own list")
    press("sample-start"); key("Up"); key("Return"); time.sleep(0.8); say("three")
    must(S + "development" in ids() and S + "experiments" in ids(), "and the first is back")

for name, script in (("again", again), ("stopping", stopping), ("starts", starts)):
    run(name, script)
