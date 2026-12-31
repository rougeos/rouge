"""A file dialog for a request that names no window (T2844), as it happens today: the asking app, in
Flatpak's sandbox, has a window with the keyboard; another program, as Files does, then shows a modal
dialog with no parent. SEEN lines say where it lands."""
import json
import os
import socket
import time

SECONDS = (6, 6)

APP = "org.example.Mail"
LIFE = 1.5


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-dialog-no-parent")
    os.mkdir(rt, 0o700)
    name = "wayland-dialog-no-parent"
    folder, sock = os.path.join(rt, "shell.d"), os.path.join(rt, "strip.sock")
    os.mkdir(folder)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe_path = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "strip.shell"), "w") as f:
        f.write(f"command = {probe_path} --connect {sock}\norder = 10\nfeed = yes\n")
    comp, ctl, asked, log = hc.start(renderer, target, rt, name,
                                     {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": str(int(LIFE * 1000))},
                                     ("--shell-folders", folder))
    plain = {k: v for k, v in asked.items() if k != "PROBE_CONTROL"}
    probes = []
    strip = hc.ShellProbe(listener)
    box = hc.Sandbox(rt, "box", os.path.join(rt, name), engine="org.flatpak", app=APP, instance="1")

    def windows():
        return [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def client(env):
        p = hc.Probe(target, env)
        probes.append(p)
        return p

    def opened(p, words):
        before = {w["id"] for w in windows()}
        p(words)
        new = hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before), None), 5)
        assert new is not None, words
        return new

    def click(i):
        w = next(w for w in windows() if w["id"] == i)
        hc.ask(ctl, {"cmd": "test_click", "x": w["x"] + 8, "y": w["y"] + w["height"] - 8})

    def feed():
        said = [x for x in map(json.loads, json.loads(strip("feed")).get("lines") or []) if "focus" in x]
        return said[-1] if said else None

    try:
        for what, wait, is_new_files in (("a press in the asker a moment ago, Files running", 0, False),
                                         ("a press in the asker a moment ago, Files started for this request", 0, True),
                                         ("no press in the asker for longer than a press counts", LIFE + 0.5, False)):
            app = client(dict(asked, WAYLAND_DISPLAY=box.path))
            a = opened(app, "toplevel 500 350 aa3355")
            files = None if is_new_files else client(plain)
            time.sleep(0.3)
            click(a)
            time.sleep(wait)
            if files is None:
                files = client(plain)
            d = opened(files, f"d open ask 300 200 aa5533 modal")
            time.sleep(0.5)
            ws = windows()
            w = next(w for w in ws if w["id"] == d)
            said = feed() or {}
            print(f"SEEN {renderer}: {what}: bottom to top {['asker' if x['id'] == a else 'dialog' if x['id'] == d else x['id'] for x in ws]}; "
                  f"keyboard: {['asker' if x['id'] == a else 'dialog' if x['id'] == d else x['id'] for x in ws if x['focused']]}; "
                  f"dialog marked: {w['attention']}; feed's attention: {said.get('attention')}; parent: {w['dialog']['parent']}", flush=True)
            hc.check(True, f"{renderer}: seen: {what} (T2844)")
            for p in (app, files):
                p.close()
                probes.remove(p)
            hc.wait_for(lambda: not windows(), 3)
    finally:
        for p in probes:
            p.close()
        strip.close()
        box.close()
        hc.stop(comp, log)
