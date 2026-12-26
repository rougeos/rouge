from common import *
APPS = ["org.tenacityaudio.Tenacity", "org.filezillaproject.Filezilla", "org.aegisub.Aegisub", "net.poedit.Poedit", "org.gnome.gedit"]
there = subprocess.run(["flatpak", "list", "--user", "--app", "--columns=application"], capture_output=True, text=True).stdout.split()
subprocess.run(["flatpak", "override", "--user", "--filesystem=xdg-config/gtk-4.0/gtk.css:ro", "--filesystem=xdg-config/gtk-3.0/gtk.css:ro"])
for app in APPS:
    for v in ("3.0", "4.0"): (home / f".var/app/{app}/config/gtk-{v}").mkdir(parents=True, exist_ok=True)
LOWER = "combobox button, combobox entry { min-height: 0; padding-top: 0; padding-bottom: 0; }\n"
MARK = re.compile(r"^lib(gtk-|SDL|sdl|decor|wx_|Qt|xul|cef)")
BOX = "combobox button > box { margin-top: -3px; margin-bottom: -3px; }\n"
CELL = "combobox cellview { margin-top: -3px; margin-bottom: -3px; }\n"
for mode, target, word, more, scale, size in (("before", OLD, "on", "", 1, (1500, 1000)), ("after", NEW, "on", "", 1, (1500, 1000)), ("lower", NEW, "on", LOWER, 1, (1500, 1000)),
                                              ("box", NEW, "on", BOX, 1, (1500, 1000)), ("cell", NEW, "on", CELL, 1, (1500, 1000))):
    print(f"\n--- {mode}"); style(word, more); name = f"wl-{mode}"
    comp, ctl, env, log = start(target, name, scale, size)
    subprocess.run(["dbus-update-activation-environment", f"WAYLAND_DISPLAY={name}"])
    for app in APPS:
        if app not in there: continue
        had = len(answers(name)); short = app.split(".")[-1]
        subprocess.Popen(["flatpak", "run", "--user", app], env={**os.environ, "WAYLAND_DISPLAY": name}, stdout=open(O / f"{short}-{mode}.log", "w"), stderr=subprocess.STDOUT, start_new_session=True)
        got = until(lambda: answers(name)[had:], 60)
        if not got: print(f"  {short}: no window in 60 s: {(O / f'{short}-{mode}.log').read_text()[-300:]}"); subprocess.run(["flatpak", "kill", app]); continue
        said, pid, ms, late = got[0]
        if mode == "never":
            names = sorted({l.rsplit("/", 1)[-1].strip() for l in Path(f"/proc/{pid}/maps").read_text().splitlines() if "/" in l}) if pid else []
            (out / f"{short}-libraries.txt").write_text("\n".join(names) + "\n")
            print(f"  {short}: at its first window: {[n for n in names if MARK.match(n)]}, of {len(names)} files")
        until(lambda: mapped(ctl), 20); time.sleep(6)
        hc_pic = lambda n: (out / f"{short}-{mode}{n}.png").write_bytes(hc.ask(ctl, {"cmd": "picture"})["png"])
        hc_pic("-a")
        for _ in range(3):
            if len(mapped(ctl)) < 2: break
            hc.ask(ctl, {"cmd": "test_key", "code": 1}); time.sleep(1.5)
        time.sleep(1); hc_pic("-b")
        # The first list with a word in it, opened: found by hand in the pictures of the run before, in the app's own points.
        spot = {"Tenacity": (427 if mode == "before" else 679, 624), "Aegisub": (292, 95)}.get(short); w = next((w for w in mapped(ctl) if w["own"][0] > 600), None)
        if spot and w and mode in ("before", "after"):
            hc.ask(ctl, {"cmd": "test_click", "x": w["x"] + spot[0] * w["factor"], "y": w["y"] + spot[1] * w["factor"]}); time.sleep(1.5); hc_pic("-open"); hc.ask(ctl, {"cmd": "test_key", "code": 1}); time.sleep(0.5)
        print(f"  {short}: known as {said or 'not in time'} in {ms} ms: {[(w['title'], w['toolkit'], w['factor'], w['own'], [w['width'], w['height']]) for w in mapped(ctl)]}", flush=True)
        subprocess.run(["flatpak", "kill", app], capture_output=True); until(lambda: not mapped(ctl), 10)
    with open(O / "combos.log", "w") as said:
        p = subprocess.Popen(["python3", "/src/kit/tests/trial-t1844/gtk_combos.py"], env={**os.environ, "WAYLAND_DISPLAY": name, "GDK_BACKEND": "wayland"}, stdout=said, stderr=subprocess.STDOUT)
    until(lambda: "heights" in (O / "combos.log").read_text(), 15); time.sleep(1); (out / f"combos-{mode}.png").write_bytes(hc.ask(ctl, {"cmd": "picture"})["png"])
    print("  an ordinary window:", (O / "combos.log").read_text()[-700:].strip()); p.kill()
    hc.stop(comp, log)
