from common import *
# T1881: 100 points of a finger over real windows, from fast to very slow, at full size and at three quarters, before and after.
HERE = "/src/kit/tests/trial-t1844"
STROKES = ((4, 25), (1, 100), (0.5, 200), (0.25, 400), (0.1, 1000))
print("each row: how far the content went, in points of the screen, for 100 points of a finger at", ", ".join(str(s) for s, _ in STROKES), "a movement; then a flick with its glide")
for size, word in (("full size", "gnome"), ("three quarters", "on")):
    style(word)
    for what, target in (("before", OLD), ("after", NEW)):
        name = f"wl-{word}-{what}"; comp, ctl, env, log = start(target, name, 1, (1000, 800))
        hc.ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1}); clock = 5_000_000_000
        for kind in ("gtk", "window", "wheel", "stc", "data"):
            had = len(answers(name)); said = O / f"wx-{kind}.log"
            args = ["python3", f"{HERE}/gtk_app.py"] if kind == "gtk" else ["python3", f"{HERE}/wx_app.py", kind]
            app = subprocess.Popen(args, env={**os.environ, "WAYLAND_DISPLAY": name, "GDK_BACKEND": "wayland"}, stdout=open(said, "w"), stderr=subprocess.STDOUT)
            if not until(lambda: answers(name)[had:], 25): print(f"  {what} {kind}: no window: {said.read_text()[-400:]}"); app.kill(); continue
            until(lambda: mapped(ctl), 10); time.sleep(3); w = mapped(ctl)[0]
            def at():
                n = len(said.read_text().split("at ")); until(lambda: len(said.read_text().split("at ")) > n + 2, 3)
                return float(said.read_text().split("at ")[-2].split()[0])
            hc.ask(ctl, {"cmd": "test_motion", "x": w["x"] + 100, "y": w["y"] + 200}); result = []
            for step, frames in STROKES + ((10, 10),):
                time.sleep(0.3); was = at(); clock += 1_000_000
                for i in range(frames + 1):
                    clock += 8_000 if i < frames or step == 10 else 400_000
                    hc.ask(ctl, {"cmd": "test_scroll", "source": "finger", "dy": step if i < frames else 0, "time_us": clock})
                time.sleep(3 if step == 10 else 0.8); result.append(f"{(at() - was) * w['factor']:.0f}")
            print(f"  {size}, {what}, {kind}: known as {w['toolkit']}, shown at {w['factor']}, own {w['own']}: {', '.join(result[:-1])}; flick {result[-1]}", flush=True)
            app.kill(); app.wait(); until(lambda: not mapped(ctl), 10)
        hc.stop(comp, log)
