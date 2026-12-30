"""The control socket's `input` says who takes the pointer and the keys now, and since when
(T2807; taken.rs): an app's window, the lock, a hold of the keyboard, another session in front.
It says no key that was typed."""
import os
import subprocess
import time

SECONDS = (6, 0)


def step(hc, renderer, target, work):
    # Nothing of it depends on the renderer.
    if renderer != "pixman":
        return
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2807)")
    rt = os.path.join(work, f"{renderer}-input-line")
    os.mkdir(rt, 0o700)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-input-line", env)
    app = None

    def line():
        return hc.ask(ctl, {"cmd": "input"})

    def who():
        answer = line()
        return answer["pointer"]["by"], answer["keys"]["by"], [s["name"] for s in answer["states"]]

    def told(want, what):
        hc.wait_for(lambda: who() == want, 5)
        say(who() == want, f"{what}: {who()}")

    try:
        hc.told_to(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
        told(("desktop", "nobody", []), "with nothing open, the pointer is the desktop's and the keys are nobody's")
        app = subprocess.Popen([os.path.join(target, "examples", "test-client"), "300", "200", "336699", "line"], env=cenv, stdout=subprocess.DEVNULL)
        assert hc.wait_for(lambda: line()["keys"]["by"] == "app", 5), line()
        w = hc.ask(ctl, {"cmd": "windows"})["windows"][0]
        hc.told_to(ctl, {"cmd": "test_motion", "x": w["x"] + 20, "y": w["y"] + 20})
        told(("app", "app", []), "over a window with the keyboard, both are the app's")

        hc.told_to(ctl, {"cmd": "test_keys_held", "on": True})
        told(("app", "keyboard_grab", ["keyboard_grab"]), "a hold of the keyboard takes the keys alone")
        hc.told_to(ctl, {"cmd": "test_keys_held", "on": False})

        hc.told_to(ctl, {"cmd": "lock"})
        told(("lock", "lock", ["lock"]), "locked, both are the lock's")
        for code in (16, 17, 18):
            hc.told_to(ctl, {"cmd": "test_key", "code": code})
        first = line()
        time.sleep(1)
        later = line()
        grew = [later[k]["since_s"] - first[k]["since_s"] for k in ("pointer", "keys")]
        say(all(0.8 <= g <= 3 for g in grew), f"and it says since when: {grew} s more after 1 s")
        say(set(later) == {"ok", "pointer", "keys", "at", "states"}
            and all(set(later[k]) == {"by", "since_s"} for k in ("pointer", "keys"))
            and all(set(s) == {"name", "since_s"} for s in later["states"]),
            f"after keys typed there, it holds names, times and the pointer's place and no more: {later}")

        hc.told_to(ctl, {"cmd": "test_lock", "event": "away"})
        told(("behind", "behind", ["behind", "lock"]), "behind another session, that takes both, and the lock is named too")
        hc.told_to(ctl, {"cmd": "test_lock", "event": "front"})
        hc.told_to(ctl, {"cmd": "unlock"})
        told(("app", "app", []), "in front and open again, both are the app's")
    finally:
        if app:
            app.kill()
            app.wait()
        hc.stop(comp, log)
