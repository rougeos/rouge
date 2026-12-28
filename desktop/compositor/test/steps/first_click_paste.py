"""The first click on a window behind, for an app on GTK 3: it knows of another app's copy before it is
sent the release (T1683, first_click.rs). Every other app is sent the release as the hand lets go."""
import json
import os
import time

SECONDS = (27, 27)  # pixman and gles on a hosted runner, as the check prints them

GTK3 = ("libgtk-3.so.0",)
WAIT, LONG = 30, 1500  # ms: the compositor's own, and one long enough to do something in
KEY = 30


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: the first click, a paste: {what} (T1683)")
    now = lambda: time.monotonic_ns() // 1000
    count = [0]

    class Scene:
        """`behind`, whose top left is seen, and `front`, over it and active, whose bottom right is."""

        def __init__(self, ctl, cenv, rt, files, copier="front", between=None):
            count[0] += 1
            self.ctl, self.file = ctl, os.path.join(rt, f"log-{count[0]}")
            maps = []
            for f in files:
                at = os.path.join(rt, f"mapped-{count[0]}", f)
                os.makedirs(os.path.dirname(at), exist_ok=True)
                with open(at, "wb") as out:
                    out.write(b"x" * 4096)
                maps.append(at)
            self.behind = hc.Probe(target, dict(cenv, PROBE_V120="1", **({"PROBE_MAPS": ":".join(maps)} if maps else {})))
            self.front = hc.Probe(target, cenv)
            for p, name in ((self.behind, "behind"), (self.front, "front")):
                p(f"toplevel 300 200 3355aa app={name}")
                p("frame 300")
                p("clipboard")
                if name == copier:
                    p(f"copy by {name}")
            if between:
                between(self)
            self.on = self.at("behind")
            self.ask(cmd="test_motion", x=self.on[0], y=self.on[1])
            self.behind(f"log {self.file} all")

        def ask(self, **req):
            return hc.told_to(self.ctl, req)

        def window(self, name):
            return next((w for w in hc.ask(self.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == name), {})

        def at(self, name):
            w = self.window(name)
            return (w["x"] + 10, w["y"] + 10) if name == "behind" else (w["x"] + w["width"] - 10, w["y"] + w["height"] - 10)

        def button(self, state, us=None):
            self.ask(cmd="test_button", x=0, y=0, state=state, still=True, **({"time_us": us} if us else {}))

        def click(self):
            self.button("press")
            self.button("release")

        def got(self):
            """What `behind` was sent since its first press."""
            self.behind("pointer")  # (reads for 100 ms)
            with open(self.file) as f:
                lines = [e for e in map(json.loads, f) if e["k"] != "probe"]
            for e in lines:
                e["is"] = {"button": e.get("state"), "key": e.get("key"), "copy": "copy" if e.get("is_some") else "no copy",
                           "hold": f"hold {e.get('phase')}", "pinch": f"pinch {e.get('phase')}"}.get(e["k"], e["k"])
            first = next((i for i, e in enumerate(lines) if e["is"] == "press"), len(lines))
            return lines[first:]

        def words(self):
            return [e["is"] for e in self.got()]

        def waited(self):
            """From the offer to the release, in ms, as the app read them."""
            got = self.got()
            at = lambda what: next((e["arr"] for e in got if e["is"] == what), None)
            return at("release") and at("copy") and (at("release") - at("copy")) / 1000

        def close(self):
            for p in (self.behind, self.front):
                p.close()
            hc.wait_for(lambda: not hc.ask(self.ctl, {"cmd": "windows"})["windows"], 3)

    told = ["press", "here", "copy", "release"]
    as_ever = ["press", "release", "here", "copy"]

    # As it is for a person.
    rt = os.path.join(work, f"{renderer}-first-click-paste")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-first-click-paste", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    try:
        for how, held in (("a tap", 0), ("a click", 0.06), ("a press of a third of a second", 0.3)):
            s = Scene(ctl, cenv, rt, GTK3)
            s.button("press")
            time.sleep(held)
            before = s.window("behind")["focused"]
            s.button("release")
            time.sleep(0.2)
            words, ms = s.words(), s.waited()
            say(words == told and not before and ms and WAIT / 3 <= ms < 10 * WAIT,
                f"{how}: the window comes forward as the hand lets go, and its app has the keyboard and the copy {ms} ms before the release: {words}")
            s.close()
    finally:
        hc.stop(comp, log)

    # With a longer wait, to do something in it.
    rt = os.path.join(work, f"{renderer}-first-click-paste-long")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-first-click-paste-long", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FIRST_CLICK_MS": str(LONG)})
    scene = lambda files=GTK3, **more: Scene(ctl, cenv, rt, files, **more)
    try:
        # Nothing else happens but a hand that is not quite still.
        s = scene()
        t0 = now()
        s.button("press", t0)
        s.button("release", t0 + 60_000)
        s.ask(cmd="test_motion", x=s.on[0] + 3, y=s.on[1] + 2, time_us=t0 + 70_000)
        early, front = s.words(), s.window("behind")["focused"]
        hc.wait_for(lambda: "release" in s.words(), 4)
        got, ms = s.got(), s.waited()
        at = {e["is"]: e for e in got}
        say(early == told[:3] and front, f"until the release the window is in front and nothing more is sent: {early}")
        say([e["is"] for e in got] == told + ["move"] and ms and ms > LONG * 0.9, f"then the release, after {ms} ms, and the pointer's way after it: {[e['is'] for e in got]}")
        times = [(at[a]["t"] - at["press"]["t"]) / 1000 for a in ("release", "move") if a in at]
        moved = (at["move"]["x"], at["move"]["y"]) if "move" in at else None
        say(times == [60, 70] and moved == (13, 12), f"their times are the hand's, 60 and 70 ms after the press: {times}, to {moved}")
        s.close()

        # What sends it first.
        def key(s):
            s.ask(cmd="test_key", code=KEY)

        def leaves(s):
            x, y = s.at("front")
            s.ask(cmd="test_motion", x=x, y=y)

        def pinch(s):
            s.ask(cmd="test_pinch", phase="begin", fingers=2)
            s.ask(cmd="test_pinch", phase="end")

        for what, does, then in (
            ("a key", key, [f"+{KEY}", f"-{KEY}"]),
            ("another press", Scene.click, ["press", "release"]),
            ("a scroll", lambda s: s.ask(cmd="test_scroll", source="wheel", dy=15, v120_y=120), ["scroll"]),
            ("a pinch", pinch, ["pinch begin", "pinch end"]),
            ("the pointer leaving the window", leaves, ["leave"]),
        ):
            s = scene()
            if does is pinch:
                s.behind("pinch")
            s.click()
            does(s)
            words, ms = s.words(), s.waited()
            say(words == told + then and ms < LONG / 2, f"{what} sends it first, {ms} ms after the copy: {words}")
            time.sleep(LONG / 1000 - 0.3)
            later = s.words()
            say(later == words, f"{what}: and it is not sent again: {later}")
            s.close()

        # It may read the copy meanwhile (D247): the click is a press in it.
        s = scene()
        s.click()
        s.behind("paste")
        words, text = s.words(), s.behind("pasted")
        say(words == told[:3] and text == "text by front", f"an app that asks before the release is given the copy: {text}, {words}")
        s.close()

        # Two quick clicks are two, by the hand's times.
        s = scene()
        t0 = now()
        for state, ms in (("press", 0), ("release", 50), ("press", 120), ("release", 170)):
            s.button(state, t0 + ms * 1000)
        got = [e for e in s.got() if e["k"] == "button"]
        times = [(e["t"] - got[0]["t"]) / 1000 for e in got]
        say([e["is"] for e in got] == ["press", "release"] * 2 and times == [0, 50, 120, 170], f"a double click has the hand's times: {times}")
        s.close()

        # Fingers that rest and lift are part of the click.
        s = scene()
        s.behind("hold")
        s.click()
        s.ask(cmd="test_hold", phase="begin", fingers=1)
        s.ask(cmd="test_hold", phase="end")
        words = s.words()
        say("release" not in words and "hold end" in words, f"a finger that rests on the touchpad and lifts sends nothing first: {words}")
        s.close()

        # What the app asks for with the press once the hand has let go.
        s = scene()
        s.click()
        r = s.behind("popup 100 60 22aa22 grab last")
        words = s.words()
        say(r == "ok done 0" and words[:4] == told, f"a menu asked for meanwhile opens after the release: {r}, {words}")
        s.click()
        words = s.words()
        say(words.count("release") == words.count("press"), f"and no release is left for the next press: {words}")
        s.close()
        for ask in ("drag", "move"):
            s = scene()
            was = s.window("behind")
            s.click()
            s.behind(ask)
            words = [w for w in s.words() if w != "copy"]  # (`drag` makes a data device more, which is offered it too)
            s.ask(cmd="test_motion", x=s.on[0] + 40, y=s.on[1] + 30)
            leaves(s)
            is_, over = s.window("behind"), s.front("dragged")
            say(words == ["press", "here", "release"] and (is_["x"], is_["y"]) == (was["x"], was["y"]) and over == "over 0 dropped 0",
                f"a {ask} asked for meanwhile is none, as with no button down: {words}, {over}")
            s.close()

        # A drag begun while the button is down is one as ever.
        s = scene()
        s.button("press")
        s.behind("drag")
        x, y = s.at("front")
        s.ask(cmd="test_motion", x=x, y=y)
        over, front = s.front("dragged"), s.window("behind")["focused"]
        s.button("release")
        say(over == "over 1 dropped 0" and not front and not s.window("behind")["focused"], f"a drag begun in that press starts at once and leaves the window behind: {over}")
        s.close()

        # What takes the keyboard or the window.
        # (With no card nothing takes the keyboard of a session that goes behind and does not lock.)
        for what, off, on, then in (("the lock", {"cmd": "lock"}, {"cmd": "unlock"}, ["gone", "leave"]),
                                    ("another session in front", {"cmd": "test_lock", "event": "away"}, {"cmd": "test_lock", "event": "front"}, [])):
            s = scene()
            s.click()
            s.ask(**off)
            words, ms = s.words(), s.waited()
            time.sleep(LONG / 1000)
            s.ask(**on)
            time.sleep(0.2)
            later = s.words()
            say(words == told + then and ms < LONG / 2 and later.count("release") == 1, f"{what}: the app has the release first, {ms} ms after the copy, and once: {words}, later {later[len(words):]}")
            s.close()
        for what, goes in (("closed", lambda s: s.behind("close")), ("whose app ends", lambda s: s.behind.p.kill())):
            s = scene()
            s.click()
            goes(s)
            hc.wait_for(lambda: not s.window("behind"), 3)
            file = os.path.join(rt, f"front-{count[0]}")
            x, y = s.at("front")
            s.ask(cmd="test_motion", x=x, y=y)
            s.front(f"log {file} all")
            time.sleep(LONG / 1000)
            s.click()
            s.front("log-stop")
            with open(file) as f:
                buttons = [e["state"] for e in map(json.loads, f) if e["k"] == "button"]
            say(buttons == ["press", "release"] and comp.poll() is None, f"a window {what} meanwhile leaves no release to the next one: {buttons}")
            s.close()

        # Who waits for nothing.
        def another_window(s):
            s.behind("d open other 100 80 cccc33")
            s.behind("frame 300")

        for what, files, more, want in (
            ("an app of no known toolkit", (), {}, as_ever),
            ("GTK 4", ("libgtk-4.so.1",), {}, as_ever),
            ("Qt", ("libQt6Widgets.so.6",), {}, as_ever),
            ("Chromium", ("libgtk-3.so.0", "chrome_100_percent.pak"), {}, as_ever),
            ("Firefox", ("libgtk-3.so.0", "libxul.so"), {}, as_ever),
            ("GTK 3 with its own copy", GTK3, {"copier": "behind"}, as_ever),
            ("GTK 3 with nothing copied", GTK3, {"copier": None}, as_ever[:3] + ["no copy"]),
            ("GTK 3 with another window of its own in front", GTK3, {"between": another_window}, ["press", "release", "gone", "here"]),
        ):
            s = scene(files, **more)
            s.click()
            words = s.words()
            say(words == want, f"{what} has the release at once: {words}")
            s.close()
    finally:
        hc.stop(comp, log)
