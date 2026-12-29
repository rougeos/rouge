"""Which apps are offered text input, and that nobody waits long for it (T1922, piece 1c; src/toolkit.rs,
`comes`): by the files that the app's process has as it connects, and only for a person who has added a
typing method."""
import os
import threading
import time

SECONDS = (5, 5)  # pixman and gles on a hosted runner, as the check prints them

GDK3 = "libgdk-3.so.0.2404.1"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-text-offer")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: text offer: {what}")

    def comes(cenv, *files):
        """An app that has these files; whether it is offered it, and how long it took to get a first answer."""
        for f in files:
            with open(os.path.join(rt, f), "wb") as out:
                out.write(b"x" * 4096)
        t = time.monotonic()
        p = hc.Probe(target, dict(cenv, **({"PROBE_MAPS": ":".join(os.path.join(rt, f) for f in files)} if files else {})))
        r = asks(p)
        return p, r, time.monotonic() - t

    def asks(p):
        r = p("t new 1")
        return {"not offered": False}.get(r, r.startswith("inputs ") or r)

    def offered(cenv, *files):
        p, r, _ = comes(cenv, *files)
        p.close()
        return r

    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-offer", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    try:
        r = [offered(cenv, f) for f in (GDK3, "libgtk-4.so.1")]
        say(r == [False, False], f"nobody has added a method: a GTK 3 app is not offered it, nor a GTK 4 one, which would lose its accents: {r}")
        hc.ask(ctl, {"cmd": "test_typing", "added": True})
        for files, want in (((GDK3,), True), (("libQt6WaylandClient.so.6",), True), ((GDK3, "libxul.so"), True), (("chrome_100_percent.pak",), True),
                            (("kit_node_host.node",), True), ((), False), (("libgtk-4.so.1",), True), ((GDK3, "libSDL3.so.0"), False),
                            ((GDK3, "libdecor-0.so.0"), False), (("chrome_100_percent.pak", "libcef.so"), False)):
            r = offered(cenv, *files)
            say(r is want, f"an app with {files or 'none of the files'} is {'' if want else 'not '}offered it: {r}")
        hc.ask(ctl, {"cmd": "test_typing", "added": False})
        r = offered(cenv, GDK3)
        say(r is False, f"the method is removed, and the next app is not offered it: {r}")
        hc.ask(ctl, {"cmd": "test_typing", "added": True, "without_sequences": True})
        r = [offered(cenv, f) for f in (GDK3, "libgtk-4.so.1")]
        say(r == [False, False], f"where the system has no sequences of dead keys nobody is: {r}")
    finally:
        hc.stop(comp, log)

    # Each read longer, as on a busy computer.
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-offer-busy", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_TOOLKIT_MS": "600"})
    try:
        hc.ask(ctl, {"cmd": "test_typing", "added": True})
        p, r, took = comes(cenv, GDK3)
        p.close()
        say(r is True and took >= 0.6, f"an app whose files take 600 ms to read is offered it all the same, after {took * 1000:.0f} ms: {r}")
    finally:
        hc.stop(comp, log)

    # And longer than is waited for, as one that its process holds up.
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-offer-slow", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_TOOLKIT_MS": "1800"})
    try:
        p, _, plain = comes(cenv, GDK3)
        p.close()
        hc.ask(ctl, {"cmd": "test_typing", "added": True})
        got, asked, slowest = [], 0, 0
        app = threading.Thread(target=lambda: got.append(comes(cenv, GDK3)))
        app.start()
        while app.is_alive():
            t = time.monotonic()
            hc.ask(ctl, {"cmd": "test_typing"})
            asked, slowest = asked + 1, max(slowest, time.monotonic() - t)
        p, r, took = got[0]
        say(r is False and 1 <= took < plain + 1.2, f"an app whose files can't be read in time is let in without it, after {took * 1000:.0f} ms ({plain * 1000:.0f} with no method added)")
        say(asked >= 10 and slowest < 0.08, f"and nobody waits for it: the compositor answered {asked} times meanwhile, within {slowest * 1000:.0f} ms")
        time.sleep(1)  # the read ends now, for nobody
        r = asks(p)
        say(comp.poll() is None and r is False, f"its late answer does nothing: it is not offered it then either: {r}")
        p.close()
    finally:
        hc.stop(comp, log)
