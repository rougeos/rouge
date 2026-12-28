#!/usr/bin/env python3
"""A trial, never lands (T1922, for step B). The order of finished text and the key after it, in three
toolkits under a headless compositor: with what the engine does not take given back as a key, and as text."""
import os, re, shutil, subprocess, sys, time, traceback

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
from world import ROOT, Broken, World

HERE, BASE = os.path.dirname(os.path.realpath(__file__)), f"{os.environ['TRIAL_WORK']}/order"
OFF = ["classicui", "virtualkeyboard", "notificationitem", "notifications", "cloudpinyin", "clipboard", "quickphrase", "unicode", "imselector", "xcb", "xim",
       "ibusfrontend", "fcitx4frontend", "dbusfrontend", "spell", "luaaddonloader", "imeapi"]
WORDS = (["dkssudgktpdy gksrmfdmf Qkffl dlqfurgkqslek "], "안녕하세요 한글을 빨리 입력합니다 ")
LINES = (["gks", "-k", "Return", "rmf ", "-k", "Return", "dkssud "], "한\n글 \n안녕 ")
ACCENTS = (["-k", "dead_acute", "et", "-k", "dead_acute", "esa"], "étésa")
SITE = next((f"{ROOT}/usr/lib64/{d}/site-packages" for d in sorted(os.listdir(f"{ROOT}/usr/lib64")) if d.startswith("python3.")), "")
shutil.rmtree(BASE, ignore_errors=True)
os.makedirs(f"{BASE}/run", mode=0o700)
env = {k: v for k, v in os.environ.items() if k in ("PATH", "HOME")}
env.update(XDG_RUNTIME_DIR=f"{BASE}/run", LANG="C.UTF-8", WLR_BACKENDS="headless", WLR_LIBINPUT_NO_DEVICES="1", WLR_RENDERER="pixman")
running, tries, broken = [], 0, 0


def begin(args, log, **more):
    p = subprocess.Popen(args, env={**env, **more}, stdin=subprocess.DEVNULL, stdout=open(f"{BASE}/{log}", "w"), stderr=subprocess.STDOUT)
    running.append(p)
    return p


def wait(true, seconds, what, log=None):
    end = time.monotonic() + seconds
    while not true():
        if time.monotonic() > end:
            raise Broken(f"no {what}" + (": " + open(f"{BASE}/{log}", errors="replace").read()[-900:] if log else ""))
        time.sleep(0.02)


with open(f"{BASE}/conf", "w") as f:
    f.write("output HEADLESS-1 resolution 1280x800 scale 1 bg #3b4252 solid_color\ndefault_border none\nxwayland disable\n")
begin(["sway", "-c", f"{BASE}/conf"], "sway.log")
wait(lambda: any(re.fullmatch(r"wayland-\d+", n) for n in os.listdir(f"{BASE}/run")), 10, "display", "sway.log")
display = f"{BASE}/run/" + next(n for n in os.listdir(f"{BASE}/run") if re.fullmatch(r"wayland-\d+", n))
begin(["wtype", "-s", "4000000"], "held.log", WAYLAND_DISPLAY=display)
libraries = dict(LD_LIBRARY_PATH=f"{ROOT}/usr/lib64", GI_TYPELIB_PATH=f"{ROOT}/usr/lib64/girepository-1.0:/usr/lib64/girepository-1.0", XDG_DATA_DIRS=f"{ROOT}/usr/share:/usr/share",
                 GDK_BACKEND="wayland", GSK_RENDERER="cairo", QT_QPA_PLATFORM="wayland", QT_PLUGIN_PATH=f"{ROOT}/usr/lib64/qt6/plugins", PYTHONPATH=SITE, GTK_A11Y="none", NO_AT_BRIDGE="1")
modules = f"{ROOT}/usr/lib64/gtk-3.0/3.0.0/immodules"
if os.path.isdir(modules):
    query = next((f"{ROOT}/usr/bin/{n}" for n in os.listdir(f"{ROOT}/usr/bin") if n.startswith("gtk-query-immodules-3.0")), None)
    if query:
        r = subprocess.run([query] + [f"{modules}/{m}" for m in os.listdir(modules)], env={**env, **libraries}, capture_output=True, text=True)
        open(f"{BASE}/immodules", "w").write(r.stdout)
        libraries["GTK_IM_MODULE_FILE"] = f"{BASE}/immodules"


def rounds(kind, cases, method, as_text, engine=True):
    global tries
    name = f"{kind}-{method}-{'text' if as_text else 'key'}"
    world = World(name, ["keyboard-us", method] if method == "hangul" else [method], OFF, {"config": "[Behavior]\nShowInputMethodInformation=False\n",
                  "conf/waylandim.conf": f"PreferKeyEvent={not as_text}\n"}, panel=False, env={"WAYLAND_DISPLAY": display}) if engine else None
    out = f"{BASE}/{name}.txt"
    if os.path.exists(out):
        os.unlink(out)
    app = begin(["python3", f"{HERE}/field.py", kind, out], f"{name}.app", WAYLAND_DISPLAY=display, **libraries)
    read = lambda: open(out, encoding="utf-8").read()

    def send(args):
        r = subprocess.run(["wtype"] + args, env={**env, "WAYLAND_DISPLAY": display}, capture_output=True, text=True, timeout=60)
        if r.returncode:
            raise Broken("wtype: " + r.stderr)
    try:
        wait(lambda: os.path.exists(out) or app.poll() is not None, 40, "field", f"{name}.app")
        if app.poll() is not None:
            raise Broken("the app ended: " + open(f"{BASE}/{name}.app", errors="replace").read()[-900:])
        time.sleep(1.5)
        if method == "hangul" and engine:
            send(["-M", "ctrl", "-k", "space", "-m", "ctrl", "-s", "300"])
        for title, (keys, want) in cases:
            for pause in ("40", "5", "0"):
                wrong = []
                for _ in range(8):
                    before = read()
                    send((["-d", pause] if pause != "0" else []) + keys + ["-s", "30"])
                    end = time.monotonic() + 1.5
                    while time.monotonic() < end and read()[len(before):] != want:
                        time.sleep(0.02)
                    time.sleep(0.05)
                    got = read()[len(before):]
                    tries += 1
                    if got != want:
                        wrong.append(got)
                print(f"   {kind:5} {title:26} {'given back as text' if as_text else 'given back as keys' if engine else 'no engine':20} {pause:>2} ms between keys: {len(wrong)} of 8 wrong" + (f"  e.g. {wrong[0]!r}" if wrong else ""), flush=True)
    finally:
        app.terminate()
        app.wait()
        if world:
            world.stop()


print("\n######## E. Finished text and the key after it")
for kind in ("gtk3", "gtk4", "qt6"):
    for args in ([("words and spaces", WORDS), ("words and Return", LINES)], "hangul", False), ([("words and spaces", WORDS), ("words and Return", LINES)], "hangul", True), \
                ([("accents by dead keys", ACCENTS)], "keyboard-us", False, False), ([("accents by dead keys", ACCENTS)], "keyboard-us", False), ([("accents by dead keys", ACCENTS)], "keyboard-us", True):
        try:
            rounds(kind, *args)
        except Exception as e:
            broken += 1
            print(f"BROKEN {kind} {args[1:]}: {e}", flush=True)
            if not isinstance(e, Broken):
                traceback.print_exc()
for p in reversed(running):
    if p.poll() is None:
        p.terminate()
        p.wait()
print(f"\nEND: {tries} tries, {broken} rounds broken")
sys.exit(9 if broken or not tries else 0)
