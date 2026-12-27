from common import *
import json
NARROW = "combobox button cellview { margin-top: -3px; margin-bottom: -3px; }\n"
WIDE = NARROW.replace("button ", "")
FIVE = NARROW.replace("-3px", "-5px"); UNEVEN = NARROW.replace("bottom: -3px", "bottom: -6px")
NINE = NARROW.replace("top: -3px", "top: -4px").replace("bottom: -3px", "bottom: -5px")
RULES = {"none": "", "three": NARROW, "nine": NINE, "wide": WIDE, "none-again": ""}
def ours(rule):
    style("on"); text = CSS.read_text(); assert text.count(NARROW) == 1, text; CSS.write_text(text.replace(NARROW, RULES[rule]))
def picture(ctl, name): (out / f"{name}.png").write_bytes(hc.ask(ctl, {"cmd": "picture"})["png"])
def click(ctl, x, y): hc.ask(ctl, {"cmd": "test_click", "x": x, "y": y}); time.sleep(1.2)
def escape(ctl): hc.ask(ctl, {"cmd": "test_key", "code": 1}); time.sleep(0.6)
if "apps" not in sys.argv:
    seen = {}
    for rule in RULES:
        ours(rule); name = f"wl-{rule}"; comp, ctl, env, log = start(NEW, name, 2, (1700, 1900)); said = O / f"{rule}.log"
        p = subprocess.Popen(["python3", "/src/kit/tests/trial-t1844/cases_window.py"], env={**os.environ, "WAYLAND_DISPLAY": name, "GDK_BACKEND": "wayland"}, stdout=open(said, "w"), stderr=subprocess.STDOUT)
        if not until(lambda: "cases {" in said.read_text(), 20): print(said.read_text()[-1500:]); p.kill(); hc.stop(comp, log); continue
        got = json.loads(said.read_text().split("cases ", 1)[1].splitlines()[0]); time.sleep(1); picture(ctl, f"cases-{rule}"); seen[rule] = got["lists"]
        w = mapped(ctl)[0]; gx, gy, gw, gh = got["grid"]; f = w["factor"]
        title = w["own"][1] - gh - 24
        print(f"--- {rule}: {w['toolkit']} at {f}, own {w['own']}, grid {got['grid']}")
        for n, c in got["lists"].items(): print(f"  {n}: {c['high']} high, the button {c['button']}, rows when opened {c['opened']}")
        for n in ("words", "two lines, picture 32", "tight, two lines"):
            cx, cy = got["lists"][n]["at"]; click(ctl, w["x"] + (cx - gx + 12) * f, w["y"] + (cy - gy + 12 + title) * f)
            picture(ctl, f"open-{n.replace(', ', '-').replace(' ', '-')}-{rule}"); escape(ctl)
        p.kill(); hc.stop(comp, log)
    sys.exit()
APPS = {"Tenacity": "org.tenacityaudio.Tenacity", "GIMP": "org.gimp.GIMP", "Inkscape": "org.inkscape.Inkscape"}
subprocess.run(["flatpak", "override", "--user", "--filesystem=xdg-config/gtk-4.0/gtk.css:ro", "--filesystem=xdg-config/gtk-3.0/gtk.css:ro"])
for rule in ("none", "three", "nine"):
    ours(rule); name = f"wl-app-{rule}"; comp, ctl, env, log = start(NEW, name, 2, (3000, 2000))
    subprocess.run(["dbus-update-activation-environment", f"WAYLAND_DISPLAY={name}"])
    for short, app in APPS.items():
        for v in ("3.0", "4.0"): (home / f".var/app/{app}/config/gtk-{v}").mkdir(parents=True, exist_ok=True)
        subprocess.Popen(["flatpak", "run", "--user", app], env={**os.environ, "WAYLAND_DISPLAY": name}, stdout=open(O / f"{short}-{rule}.log", "w"), stderr=subprocess.STDOUT, start_new_session=True)
        if not until(lambda: any(w["own"][0] > 500 for w in mapped(ctl)), 90): print(f"  {short}: no window in 90 s: {(O / f'{short}-{rule}.log').read_text()[-400:]}")
        time.sleep(12); picture(ctl, f"{short}-{rule}-a"); before = len(mapped(ctl))
        for _ in range(2):
            if len(mapped(ctl)) < 2: break
            escape(ctl); time.sleep(1.5)
        time.sleep(3); picture(ctl, f"{short}-{rule}-b")
        print(f"  {short}, {rule}: {[(w['title'], w['toolkit'], w['factor'], w['own']) for w in mapped(ctl)]}", flush=True)
        subprocess.run(["flatpak", "kill", app], capture_output=True); until(lambda: not mapped(ctl), 10)
    hc.stop(comp, log)
