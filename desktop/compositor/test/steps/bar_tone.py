"""Whether the bar of an app that says nothing is dark: read from the first rows of its picture
(top_edge.rs, T1534). Light, dark, a change while it runs; an app that stays light though the
setting is dark, and one that is light only at the top; one that draws there without a pause; one
that opens white, as a browser may, and turns dark; an app that says what it is, and one with its
own header, neither of them read; and a card that does not answer."""
import json
import os
import threading
import time

SECONDS = (30, 34)  # pixman and gles on a hosted runner, as the check prints them
LIGHT, NIGHT = "efefef", "2a2e32"
REST, APART = 0.15, 1.0


def step(hc, renderer, target, work):
    name = renderer
    rt = os.path.join(work, f"{renderer}-bar-tone")
    folder = os.path.join(rt, "desktop")
    os.makedirs(folder, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"{renderer}-bar-tone", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": folder})
    probes = []

    def windows():
        return hc.ask(ctl, {"cmd": "windows"})["windows"]

    def byid(i):
        return next(w for w in windows() if w["id"] == i)

    def top(i):
        return byid(i)["top"]

    def new(*lines):
        pr = hc.Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in windows()}
        for line in lines:
            pr(line)
        wid = hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before and w["mapped"]), None), 5)
        return pr, wid

    def gone(pr):
        pr.close()
        probes.remove(pr)

    def bar(i):
        """Whether the bar drawn over that window is dark; None: it is neither tone. (Past the buttons,
        and the title is empty.)"""
        w = byid(i)
        got = hc.pixel(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2], w["x"] + 200, w["y"] - hc.FRAME_BAR // 2)
        return next((dark for dark in (False, True) if hc.close(got, hc.bar_ground(dark=dark), 3)), None)

    def becomes(i, dark, timeout=5):
        return bool(hc.wait_for(lambda: bar(i) is dark, timeout, 0.05))

    def prefers(scheme):
        """The person's setting written, and seen to be followed: by the bar of a window that is seen
        through there, which tells nothing."""
        new_file = os.path.join(folder, "appearance.new")
        with open(new_file, "w") as f:
            json.dump({"colorScheme": scheme}, f)
        os.rename(new_file, os.path.join(folder, "appearance.json"))
        pr, i = new("toplevel 300 200 10000000 server")
        ok = hc.wait_for(lambda: byid(i)["frame"] and bar_shape(i) is (scheme == "dark"), 5, 0.05)
        tone = top(i)["tone"]
        gone(pr)
        return bool(ok), tone

    def bar_shape(i):
        return byid(i)["shape"]["dark"]

    try:
        # Light and dark, each from its first picture.
        light, l = new(f"toplevel 300 200 {LIGHT} server")
        ok = becomes(l, False)
        said = top(l)
        hc.check(ok and said["tone"] == "light" and said["reads"] == 1, f"{name}: a light app that says nothing has the light bar, after one read: {said} (light)")
        hc.check(set(said) == {"tone", "reads", "asking_us", "took_us"}, f"{name}: the tone is all that is told of its picture, with the time: {sorted(said)} (told)")
        gone(light)
        app, a = new(f"toplevel 300 200 {NIGHT} server")
        ok = becomes(a, True)
        said = top(a)
        hc.check(ok and said["tone"] == "dark" and said["reads"] == 1, f"{name}: a dark one has the dark bar, after one read: {said} (dark)")
        print(f"MEASURE {name}: one read of the first rows holds the loop for {said['asking_us']} us, and its answer is there after {said['took_us']} us (T1534)", flush=True)

        # A change while it runs, and back. Two changes are a second apart.
        app(f"repaint xrgb ff{LIGHT}")
        ok, t0 = becomes(a, False), time.monotonic()
        hc.check(ok and top(a)["tone"] == "light", f"{name}: it turns light while it runs, and its bar with it: {top(a)} (change)")
        app(f"repaint xrgb ff{NIGHT}")
        ok, between = becomes(a, True), time.monotonic() - t0
        hc.check(ok, f"{name}: and dark again: {top(a)} (change)")
        # (When the first was seen is up to a look later than when it was.)
        hc.check(between > APART - 0.4, f"{name}: the two changes are apart: {between:.2f} s (apart)")

        # Under the rows it may draw what it likes: nothing is read.
        time.sleep(APART + 2 * REST)
        n = top(a)["reads"]
        for k in range(6):
            app(f"bands 40 {NIGHT} {(LIGHT, NIGHT)[k % 2]} 40 160")
            time.sleep(REST + 0.05)
        hc.check(top(a)["reads"] == n and bar(a) is True, f"{name}: drawing below its first rows reads nothing: {top(a)['reads'] - n} reads in six pictures (below)")

        # Without a pause: the rows are light and dark in turn. The bar stays, and nothing is read.
        done = []
        going = threading.Thread(target=lambda: done.append(app(f"bands-for 2500 40 {LIGHT} {NIGHT} {LIGHT}", timeout=30)))
        going.start()
        seen, reads = set(), []
        while going.is_alive():
            seen.add(bar(a))
            reads.append(top(a)["reads"])
            time.sleep(0.05)
        going.join()
        # (A picture that comes late, on a slow machine, is a rest.)
        hc.check(done and done[0].startswith("done") and seen == {True} and len(reads) > 3 and max(reads[:-1]) <= n + 1,
                 f"{name}: while it draws there without a pause ({done}) the bar stays dark: {seen}, {max(reads) - n} reads in {len(reads)} looks (no pause)")
        app(f"repaint xrgb ff{LIGHT}")
        hc.check(becomes(a, False), f"{name}: at rest after it, the bar is what the rows are: {top(a)} (no pause)")
        gone(app)

        # As a browser may open: white, and dark a moment later.
        app, a = new("toplevel 300 200 ffffff server")
        time.sleep(0.05)
        app(f"repaint xrgb ff{NIGHT}")
        ok = becomes(a, True)
        still = {bar(a) for _ in range(5)}
        hc.check(ok and still == {True}, f"{name}: one that opens white and turns dark has the dark bar soon after, and keeps it: {top(a)}, {still} (opens white)")
        gone(app)

        # Light at the top alone: further down is content.
        app, a = new(f"toplevel 300 200 {LIGHT} server", f"bands 24 {LIGHT} {NIGHT} 0 200")
        time.sleep(2 * REST + 0.3)
        hc.check(becomes(a, False) and top(a)["tone"] == "light", f"{name}: light at the top and dark below it: a light bar: {top(a)} (top)")

        # The setting is dark. This one stays light, as apps of older toolkits do.
        ok, tone = prefers("dark")
        hc.check(ok and tone == "unknown", f"{name}: one that tells nothing has the bar of the person's setting, dark: {tone} (setting)")
        hc.check(becomes(a, False), f"{name}: an app that stays light in dark keeps its light bar: {top(a)} (setting)")
        # (Alone: a bar shows what is behind it.)
        gone(app)
        light, l = new(f"toplevel 300 200 {LIGHT} server")
        hc.check(becomes(l, False) and top(l)["tone"] == "light", f"{name}: and one that opens light in dark has it too: {top(l)} (setting)")
        gone(light)
        ok, tone = prefers("light")
        hc.check(ok and tone == "unknown", f"{name}: the setting light again, that bar is light: {tone} (setting)")

        # What an app says is what counts, and it is not read.
        app, a = new(f"toplevel 300 200 {LIGHT} nobuffer server", "shape appearance 1", "buffer 300 200")
        ok = becomes(a, True)
        app(f"repaint xrgb ff{LIGHT}")
        time.sleep(2 * REST)
        hc.check(ok and bar(a) is True and top(a) is None, f"{name}: a light window that says it is dark has the dark bar, and is never read: {top(a)} (says)")
        app("shape destroy")
        app("shape commit")
        hc.check(becomes(a, False) and top(a)["tone"] == "light", f"{name}: once it says nothing any more, its picture tells: {top(a)} (says)")
        gone(app)

        # Taken away and shown again, it is a new window: known from its first picture.
        app, a = new(f"toplevel 300 200 {NIGHT} server", f"repaint xrgb ff{LIGHT}")
        ok = becomes(a, False)
        app("unmap")
        app("remap")
        hc.wait_for(lambda: byid(a)["mapped"], 5)
        hc.check(ok and becomes(a, True) and top(a)["reads"] == 1, f"{name}: hidden and shown again in another tone, it is read anew: {top(a)} (again)")
        gone(app)

        # Its own header.
        app, a = new(f"toplevel 300 200 {NIGHT}")
        app(f"repaint xrgb ff{LIGHT}")
        time.sleep(2 * REST)
        w = byid(a)
        hc.check(not w["decorated"] and w["top"] is None, f"{name}: an app with its own header is never read: {w['top']} (own header)")
        gone(app)

        # A card that does not answer: the bar has the setting's tone, nothing waits, and it is asked
        # again. (The processor has the pixels at once.)
        if renderer == "gles":
            hc.ask(ctl, {"cmd": "test_top_held", "on": True})
            app, a = new(f"toplevel 300 200 {NIGHT} server")
            seen, slowest, t0 = set(), 0, time.monotonic()
            while time.monotonic() - t0 < 1.0:
                t1 = time.monotonic()
                app("frame 500")
                slowest = max(slowest, time.monotonic() - t1)
                seen.add((bar(a), top(a)["tone"]))
            hc.check(seen == {(False, "unknown")} and slowest < 0.4, f"{name}: while the card has no answer the bar is the setting's, and its frames go on: {seen}, the longest {slowest * 1000:.0f} ms (no answer)")
            n = hc.wait_for(lambda: top(a)["reads"] > 1 and top(a)["reads"], 5)
            hc.ask(ctl, {"cmd": "test_top_held", "on": False})
            hc.check(n and becomes(a, True), f"{name}: it is asked again, and the bar is dark once there is one: {n} asked, then {top(a)} (no answer)")
    finally:
        for pr in list(probes):
            pr.close()
        hc.stop(comp, log)
