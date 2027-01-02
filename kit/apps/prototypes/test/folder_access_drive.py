# A one-off drive of "Folder access: Try it" (T2891, third round) with real presses and keys.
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
        script(say, press, one, ids, app)
    except Exception as e:
        import traceback
        print("NOTE failed", tag, type(e).__name__, str(e)[:1500], traceback.format_exc().split("\n")[-4], flush=True)
        say("failed")
    finally:
        app.stop()

def label(press_node):
    return press_node

def nodes(app):
    return [n for n in walk(app.tree()) if n.get("id")]

def scroll(app, one, dy):
    x, y = centre(app, one("folder-settings-app"))
    pointer("move", int(x), int(y))
    pointer("scroll", dy)
    time.sleep(1.2)

def to_page(say, press, name="photos"):
    press("dock-settings"); say("settings")
    press("area-apps"); say("apps")
    press(f"-apps.list-{name}"); say(f"page-{name}")

def pick(press, say, n, tag):
    press("app.files-add"); say(f"add-{tag}")
    press(f"app.files-dialog-choice-{n}"); say(f"added-{tag}")

def choose_case(press, say, downs):
    press("folder-case")
    for _ in range(downs):
        key("Down")
    key("Return"); time.sleep(1); say("case")

def main_flow(say, press, one, ids, app):
    choose_case(press, say, 2)
    press("dock-photos"); say("dialog")
    press("question-folder-1-switch"); say("videos-off")
    press("question-folder-1-switch"); say("videos-on")
    press("question-folder-1-switch"); say("videos-off-again")
    press("question-answer"); say("opened")
    to_page(say, press)
    scroll(app, one, 20000); say("page-folders")
    press("app.files-remove-0"); say("none-left")
    pick(press, say, 1, "invoices")
    pick(press, say, 5, "same-name"); scroll(app, one, 20000); say("two-invoices")
    pick(press, say, 0, "documents"); scroll(app, one, 20000); say("parent")
    pick(press, say, 1, "inside-again")
    pick(press, say, 2, "downloads-again"); scroll(app, one, 20000); say("downloads-back")
    press("desktop-photos-1-close"); say("app-closed")
    press("dock-photos"); say("app-reopened")

def asked_only(say, press, one, ids, app):
    press("dock-photos"); say("dialog")
    press("question-answer"); say("opened")
    to_page(say, press)
    scroll(app, one, 20000)
    seg = [n for n in nodes(app) if n["id"].startswith("folder-offers")]
    print("NOTE segments", [(n["id"], n.get("label")) for n in seg], flush=True)
    click(app, [n["id"] for n in walk(app.tree()) if n.get("label") == "Only Removed Ones" and n.get("id")][-1]); time.sleep(1); say("asked-only")
    press("app.files-remove-0"); say("removed")
    pick(press, say, 0, "back"); say("no-add-row")

def older(say, press, one, ids, app):
    press("folder-older"); say("older")
    press("dock-photos"); say("opened")
    to_page(say, press)
    scroll(app, one, 20000); say("all-folders")
    press("app.files-remove-all"); say("all-removed")
    press("app.files-remove-0"); say("none-left")

run("main", main_flow)
run("asked", asked_only)
run("older", older)
