from common import *
RULES = {"none": "", "lower": "combobox button, combobox entry { min-height: 0; padding-top: 0; padding-bottom: 0; }\n",
         "box": "combobox button > box { margin-top: -3px; margin-bottom: -3px; }\n", "cell": "combobox cellview { margin-top: -3px; margin-bottom: -3px; }\n", "none-again": ""}
for rule, css in RULES.items():
    style("on", css); name = f"wl-{rule}"; comp, ctl, env, log = start(NEW, name, 2, (1200, 1200)); said = O / f"{rule}.log"
    p = subprocess.Popen(["python3", "/src/kit/tests/trial-t1844/gtk_combos.py"], env={**os.environ, "WAYLAND_DISPLAY": name, "GDK_BACKEND": "wayland"}, stdout=open(said, "w"), stderr=subprocess.STDOUT)
    until(lambda: "heights" in said.read_text(), 20); time.sleep(1); (out / f"window-{rule}.png").write_bytes(hc.ask(ctl, {"cmd": "picture"})["png"])
    print(f"{rule}: {said.read_text()[-900:].strip()}", flush=True); p.kill(); hc.stop(comp, log)
