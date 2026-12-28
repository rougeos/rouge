"""Which apps are offered text input, and that nobody waits long for it (T1922, piece 1c; src/toolkit.rs,
`comes`): by the files that the app's process has as it connects, and only for a person who has added a
typing method."""
import os
import threading
import time

SECONDS = (3, 3)  # pixman and gles on a hosted runner, as the check prints them

GDK3 = "libgdk-3.so.0.2404.1"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-text-offer")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: text offer: {what}")

    def offered(cenv, *files):
        """Whether an app that has these files is offered it, and how long it took to get a first answer."""
        for f in files:
            with open(os.path.join(rt, f), "wb") as out:
                out.write(b"x" * 4096)
        t = time.monotonic()
        p = hc.Probe(target, dict(cenv, **({"PROBE_MAPS": ":".join(os.path.join(rt, f) for f in files)} if files else {})))
        r = p("t new 1")
        took = time.monotonic() - t
        p.close()
        return {"inputs 1": True, "not offered": False}.get(r, r), took

    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-offer", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    try:
        r = [offered(cenv, f)[0] for f in (GDK3, "libgtk-4.so.1")]
        say(r == [False, False], f"nobody has added a method: a GTK 3 app is not offered it, nor a GTK 4 one, which would lose its accents: {r}")
        hc.ask(ctl, {"cmd": "test_typing", "added": True})
        for files, want in (((GDK3,), True), (("libQt6WaylandClient.so.6",), True), ((GDK3, "libxul.so"), True), (("chrome_100_percent.pak",), True),
                            (("kit_node_host.node",), True), ((), False), (("libgtk-4.so.1",), True), ((GDK3, "libSDL3.so.0"), False),
                            ((GDK3, "libdecor-0.so.0"), False), (("chrome_100_percent.pak", "libcef.so"), False)):
            r = offered(cenv, *files)[0]
            say(r is want, f"an app with {files or 'none of the files'} is {'' if want else 'not '}offered it: {r}")
        hc.ask(ctl, {"cmd": "test_typing", "added": False})
        r = offered(cenv, GDK3)[0]
        say(r is False, f"the method is removed, and the next app is not offered it: {r}")
    finally:
        hc.stop(comp, log)

    # Each read a second longer, as one that its process holds up.
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-offer-slow", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_TOOLKIT_MS": "1000"})
    try:
        plain = offered(cenv, GDK3)[1]
        hc.ask(ctl, {"cmd": "test_typing", "added": True})
        got, slowest = [], 0
        app = threading.Thread(target=lambda: got.append(offered(cenv, GDK3)))
        app.start()
        while app.is_alive():
            t = time.monotonic()
            hc.ask(ctl, {"cmd": "test_typing"})
            slowest = max(slowest, time.monotonic() - t)
        r, took = got[0]
        say(r is False and 0.1 <= took < plain + 0.3, f"an app whose files can't be read in time is let in without it, after {took * 1000:.0f} ms ({plain * 1000:.0f} with no method added)")
        say(slowest < 0.08, f"and nobody waits for it: the compositor answered within {slowest * 1000:.0f} ms meanwhile")
        time.sleep(1.1)  # the read ends now, for nobody
        say(comp.poll() is None and offered(cenv)[0] is False, "its late answer does nothing")
    finally:
        hc.stop(comp, log)
