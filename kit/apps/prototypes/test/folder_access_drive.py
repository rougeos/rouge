# A one-off drive of "Folder access: Try it" (T2891) with real presses and keys.
import os, subprocess, sys, time
from pathlib import Path
kit = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(kit / "tests" / "lib"))
from kitapp import App, centre, pointer
from driving import click, key
from reading import walk

out = Path(os.environ["KIT_JOB_FILES"])
bundle = kit.parent / "build" / "try-canvas.mjs"
bundle.parent.mkdir(exist_ok=True)
subprocess.run(["node", "--input-type=module", "-e",
    "import {bundleCanvas} from './packages/canvas/node/snapshot.mjs'; await bundleCanvas(['apps/prototypes'], process.argv[1]); process.exit(0)",
    str(bundle)], cwd=kit, check=True, timeout=180)
env = {"KIT_LANG": "en", "KIT_CANVAS_MODE": "snapshot", "KIT_CANVAS_ONLY": "Folder access: Try it", "KIT_CANVAS_ONE_PER_FILE": "", "KIT_CANVAS_NOW": "", "KIT_CANVAS_HELD": "1"}

def run(tag, script):
    app = App(bundle=str(bundle), cwd=str(kit / "apps" / "prototypes"), size="1500x1000", env=env)
    def ids():
        return [n["id"] for n in walk(app.tree()) if n.get("id")]
    def one(suffix):
        found = [i for i in ids() if i.endswith(suffix)]
        if not found:
            raise RuntimeError(f"no {suffix}; have {[i for i in ids() if i.startswith('folder')][:60]}")
        return found[0]
    def press(suffix):
        click(app, one(suffix))
        time.sleep(1.0)
    def texts(root):
        node = [n for n in walk(app.tree()) if n.get("id") == root]
        said = []
        for n in walk(node[0]) if node else []:
            for k in ("label", "text", "value"):
                if isinstance(n.get(k), str) and n[k] not in said:
                    said.append(n[k])
        return said
    def say(step):
        time.sleep(0.6)
        app.inspect.snapshot(str(out / f"{tag}-{step}.png"))
        page = [i for i in ids() if i == "folder-settings-app"]
        print("NOTE", tag, step, "dialog" if "question-card" in ids() else "no-dialog",
              "app-window" if "desktop-photos-1" in ids() else "no-app-window",
              texts("folder-settings-app") if page else "", flush=True)
    try:
        app.wait_first_frame(); app.wait_sockets(); app.inspect.idle(5); time.sleep(1); app.action("snap-start"); time.sleep(4)
        script(say, press, one, ids)
    except Exception as e:
        import traceback
        print("NOTE failed", tag, type(e).__name__, str(e)[:1500], traceback.format_exc().split("\n")[-4], flush=True)
        say("failed")
    finally:
        app.stop()

def to_page(say, press, name="photos"):
    press("dock-settings"); say("settings")
    press("area-apps"); say("apps")
    press(f"-apps.list-{name}"); say(f"page-{name}")

def main_flow(say, press, one, ids):
    say("start")
    press("dock-photos"); say("dialog")
    press("question-answer"); say("opened")
    to_page(say, press)
    press("app.files-select"); say("choices")
    key("Down"); key("Return"); time.sleep(0.8); say("changed")
    print("NOTE main nav", [i for i in ids() if "nav" in i], flush=True)
    press("nav-back"); say("back")
    press("-apps.list-studio"); say("studio")
    press("nav-back"); press("-apps.list-photos"); say("again")
    press("desktop-photos-1-close"); say("app-closed")
    press("dock-photos"); say("app-reopened")

def refused_four(say, press, one, ids):
    press("folder-case"); say("case-list")
    key("Down"); key("Down"); key("Return"); time.sleep(1); say("case-four")
    press("dock-photos"); say("dialog")
    press("question-files-switch"); say("switched-off")
    press("question-answer"); say("opened")
    to_page(say, press)
    press("app.files-select"); say("choices")
    key("Up"); key("Return"); time.sleep(0.8); say("allowed")

def older(say, press, one, ids):
    press("folder-older"); say("older")
    press("dock-photos"); say("opened")
    to_page(say, press)
    press("app.files-select"); say("choices")
    key("Down"); key("Down"); key("Return"); time.sleep(0.8); say("off")
    press("app.files-select"); say("choices-after")
    key("Escape"); say("escaped")

run("main", main_flow)
run("four", refused_four)
run("older", older)
