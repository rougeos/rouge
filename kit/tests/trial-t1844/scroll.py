from common import *
style("on")
for what, target in (("before", OLD), ("after", NEW)):
    name = f"wl-scroll-{what}"; comp, ctl, env, log = start(target, name, 1, (1000, 800))
    hc.ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1}); clock = 5_000_000_000
    for kind in ("window", "data", "wheel", "stc"):
        had = len(answers(name)); said = O / f"wx-{kind}.log"
        app = subprocess.Popen(["python3", "/src/kit/tests/trial-t1844/wx_app.py", kind], env={**os.environ, "WAYLAND_DISPLAY": name, "GDK_BACKEND": "wayland"}, stdout=open(said, "w"), stderr=subprocess.STDOUT)
        got = until(lambda: answers(name)[had:], 25)
        if not got: print(f"  {what} {kind}: no window: {said.read_text()[-400:]}"); app.kill(); continue
        until(lambda: mapped(ctl), 10); time.sleep(3); w = mapped(ctl)[0]
        if what == "before" and kind == "window":
            print("  Fedora's wxPython has:", sorted({l.rsplit("/", 1)[-1].strip() for l in Path(f"/proc/{got[0][1]}/maps").read_text().splitlines() if re.search(r"/lib(gtk-3|SDL|wx_|decor)", l)}), said.read_text().splitlines()[0])
        at = lambda: float(said.read_text().split("at ")[-1].split()[0])
        hc.ask(ctl, {"cmd": "test_motion", "x": w["x"] + 100, "y": w["y"] + 200}); result = []
        for step, frames in ((4, 25), (1, 100), (0.5, 200), (0.25, 400)):     # 100 points each time, slower and slower
            time.sleep(0.5); was = at(); clock += 1_000_000
            for i in range(frames + 1):
                clock += 8_000 if i < frames else 400_000
                hc.ask(ctl, {"cmd": "test_scroll", "source": "finger", "dy": step if i < frames else 0, "time_us": clock})
            time.sleep(1.5); result.append(f"{step} a frame: {(at() - was) * w['factor']:.0f}")
        print(f"  {what} {kind}: known as {w['toolkit']}, at {w['factor']}, own {w['own']}: 100 points of a finger move it, in points of the screen: {'; '.join(result)}", flush=True)
        app.kill(); app.wait(); until(lambda: not mapped(ctl), 10)
    hc.stop(comp, log)
