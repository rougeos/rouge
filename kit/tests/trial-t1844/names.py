from common import *
import shutil
sys.path[:0] = ["/src/kit/tests/lib"]
from kitapp import Inspect, InspectError, find
# T2065: what the menu bar and the strip say of each of LibreOffice's windows, with the desktop's own program.
KIND, APP, KIT = sys.argv[1], "org.libreoffice.LibreOffice", "/src/kit"
CLI, NODE = f"{KIT}/packages/cli/node/cli.mjs", shutil.which("node")
work = O / f"names-{KIND}"; shutil.rmtree(work, ignore_errors=True); folder = work / "shell.d"; folder.mkdir(parents=True)
socks = {n: str(Path(rt) / f"{KIND}-{n}") for n in ("shell", "dev-strip")}
launcher = work / "kit-react"
launcher.write_text(f"#!/bin/sh\nexport XDG_DATA_DIRS={os.environ['XDG_DATA_DIRS']} KIT_SYSTEM_HELPER={KIT}/target/addon/kit-system KIT_ADDON={KIT}/target/addon/kit_node_host.node\n"
                    f'case "$*" in *dev-strip*) export KIT_INSPECT={socks["dev-strip"]};; *) export KIT_INSPECT={socks["shell"]};; esac\nexec {NODE} {CLI} "$@"\n')
launcher.chmod(0o755)
for name, order in (("shell", 20), ("dev-strip", 90)):
    r = subprocess.run([NODE, CLI, "shell-piece", "--name", name, "--installed", f"{KIT}/apps/{name}", "--launcher", str(launcher), "--order", str(order), "--reserves", "--out", str(folder / f"{name}.shell")],
                       cwd=f"{KIT}/apps/{name}", capture_output=True, text=True)
    if r.returncode: print("shell-piece", name, r.stderr[-300:])
shutil.rmtree(home / f".var/app/{APP}", ignore_errors=True)
os.environ.pop("XDG_CONFIG_HOME", None)
hc.SIZE = (1400, 900); name = f"wl-{KIND}"
comp, ctl, env, log = hc.start("pixman", OLD if KIND == "before" else NEW, rt, name, {"LD_LIBRARY_PATH": lib, "ROUGE_COMPOSITOR_TEST_INPUT": "1", "XDG_STATE_HOME": str(work / "state")}, ("--shell-folders", str(folder), "--scale", "1"))
print(f"--- {KIND}", flush=True)
def label(piece, id):
    try: return (find(Inspect(socks[piece]).tree(), id) or {}).get("label")
    except (OSError, InspectError, ValueError) as e: return repr(e)
def bar(): return label("shell", "menu-bar-app-name")
def strip(): return label("dev-strip", "asking")
def picture(what): (out / f"{what}-{KIND}.png").write_bytes(hc.ask(ctl, {"cmd": "picture"})["png"])
def its(): return [w for w in mapped(ctl) if w["sandbox"]]
def say(w): return f"says {w['app_id']!r}, title {w['title'][:44]!r}, sandbox {w['sandbox']['app']}"
def key(code, state=None): return hc.ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})
def settle(read, seconds=4):
    end, was = time.monotonic() + seconds, None
    while time.monotonic() < end: was = read(); time.sleep(0.4)
    return was
def each(when):
    for w in its():
        hc.ask(ctl, {"cmd": "test_focus", "id": w["id"]}); print(f"  {when}: a window that {say(w)}: the menu bar says {settle(bar)!r}", flush=True)
def run(*args):
    subprocess.Popen(["flatpak", "run", "--user", APP, *args], env={**os.environ, "WAYLAND_DISPLAY": name}, stdout=open(O / f"lo-{KIND}.log", "a"), stderr=subprocess.STDOUT, start_new_session=True)
def end():
    subprocess.run(["flatpak", "kill", APP], capture_output=True); until(lambda: not its(), 10); time.sleep(2)
try:
    up = lambda read: not str(read()).endswith(")")  # an error reads as one
    print("the pieces run:", until(lambda: up(bar) and up(strip), 90), repr(bar()), repr(strip()), flush=True)
    o = hc.Probe(NEW, env); o("toplevel 420 260 3355aa app=org.example.Notes"); time.sleep(1); key(30)
    print(f"  a program in no sandbox that says org.example.Notes: the menu bar says {settle(bar)!r}", flush=True)
    run(); until(lambda: len(its()) > 1, 60); time.sleep(6); print(f"  opened by itself: {[(say(w), w['attention']) for w in its()]}\n  the strip says {strip()!r}", flush=True); picture("asking")
    each("first start"); picture("welcome"); end()
    run("--writer"); until(lambda: len(its()) > 1, 60); time.sleep(8)
    print(f"  Writer, opened by itself: {[(say(w), w['attention']) for w in its()]}\n  the strip says {strip()!r}", flush=True); picture("both-ask")
    each("Writer"); hello = next((w for w in its() if "Welcome" in w["title"]), None)
    if hello:
        hc.ask(ctl, {"cmd": "test_focus", "id": hello["id"]}); time.sleep(1); picture("welcome-focused"); key(1)
        print("  the welcome goes at Escape:", bool(until(lambda: hello["id"] not in {x["id"] for x in its()}, 10)), flush=True)
    w = next((w for w in its() if "Untitled" in w["title"]), None)
    def close(meanwhile=None):
        hc.ask(ctl, {"cmd": "test_focus", "id": w["id"]}); time.sleep(1); had = {x["id"] for x in its()}
        key(29, "press"); key(17); key(29, "release")
        if meanwhile: hc.ask(ctl, {"cmd": "test_focus", "id": meanwhile}); key(30)
        return until(lambda: [x for x in its() if x["id"] not in had], 10) or []
    if w:
        hc.ask(ctl, {"cmd": "test_focus", "id": w["id"]}); time.sleep(1); picture("writer")
        for c in (30, 48, 46): key(c); time.sleep(0.2)
        time.sleep(1); asks = close(); time.sleep(1)
        print(f"  its question at saving: {[say(x) for x in asks]}; the menu bar says {settle(bar)!r}", flush=True); picture("saving")
        gone = lambda: not ({x["id"] for x in asks} & {x["id"] for x in its()})
        key(1); print("  the question goes at Escape:", bool(until(gone, 10)), flush=True)
        probe = next(x["id"] for x in mapped(ctl) if not x["sandbox"]); asks = close(probe); time.sleep(2)
        print(f"  asked while the person types in another window: {[(say(x), x['attention']) for x in its()]}\n  the menu bar says {settle(bar)!r}, the strip says {strip()!r}", flush=True); picture("saving-asks")
    end(); o.close()
finally:
    hc.stop(comp, log)
    print("the log:", [l[-200:] for l in Path(rt, name + ".log").read_text(errors="replace").splitlines() if "shell process" in l and ("WARN" in l or "ERROR" in l)][:6], flush=True)
