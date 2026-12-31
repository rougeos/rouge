"""T2883: which apps closed their last window themselves, or as they were asked to, told to the piece
whose file says `apps = yes` (closed.rs): a crash after that is no fault that the person hears of, and
a program that is killed with its window open is none of them."""
import json
import os
import signal
import socket
import time

SECONDS = (15, 15)

APPS = tuple("org.example." + n for n in ("Killed", "Closes", "Asked", "Hides"))


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2883)")
    rt = os.path.join(work, f"{renderer}-app-closed")
    folder, entries = (os.path.join(rt, d) for d in ("shell.d", "entries"))
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    for app in APPS:
        open(os.path.join(entries, app + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-app-closed", {}, ("--shell-folders", folder))
    plain = {k: v for k, v in cenv.items() if k != "PROBE_CONTROL"}
    probes, bar = [], None
    ask = lambda **req: hc.told_to(ctl, req)

    def now():
        r = bar("feed")
        return json.loads(json.loads(r)["lines"][-1]) if r.startswith("{") else {}

    def windows(id):
        return next((a["windows"] for a in now().get("apps", []) if a["id"] == id), None)

    def closed():
        return now().get("closed", [])

    def comes(read, want, timeout=5):
        hc.wait_for(lambda: read() == want, timeout)
        return read() == want

    def app(id):
        group = f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{id}.service"
        ask(cmd="test_units", entries=entries, group=group)
        p = hc.Probe(target, plain)
        probes.append(p)
        p(f"toplevel 300 200 3355aa app={id}")
        assert comes(lambda: windows(id), 1), f"{id} did not show: {now()}"
        return p

    def kill(p, id):
        p.p.send_signal(signal.SIGKILL)
        p.p.wait()
        assert comes(lambda: windows(id), None), f"{id} did not go: {now()}"

    def ask_to_close(id):
        w = next(w for w in ask(cmd="windows")["windows"] if w["app_id"] == id)
        ask(cmd="close", id=w["id"])

    try:
        bar = hc.ShellProbe(listener)
        hc.wait_for(lambda: "apps" in now(), 5)
        killed, closes, asked, hides = APPS

        p = app(killed)
        kill(p, killed)
        time.sleep(0.3)
        say(closed() == [], f"one that is killed with its window open has closed nothing: {closed()}")

        p = app(closes)
        p("close")
        ok = comes(closed, [closes])
        say(ok and windows(closes) == 0, f"one that takes its window away has closed, while it goes on: {closed()}, {windows(closes)}")
        kill(p, closes)
        say(closed() == [closes], f"and still once it has gone: {closed()}")
        p = app(closes)
        ok = comes(closed, [])
        kill(p, closes)
        time.sleep(0.3)
        say(ok and closed() == [], f"a window of its that shows takes that back, and killed then it has closed nothing: {closed()}")

        p = app(asked)
        ask_to_close(asked)
        time.sleep(0.3)
        say(closed() == [], f"one that is asked to close and keeps its window has not: {closed()}")
        kill(p, asked)
        ok = comes(closed, [asked], 2)
        say(ok, f"one that goes as it was asked has: {closed()}")

        p = app(hides)
        p("unmap")
        ok = comes(closed, [asked, hides])
        say(ok, f"one that hides its window has closed it: {closed()}")
    finally:
        for pr in probes:
            pr.close()
        hc.stop(comp, log)
