"""How often the computer woke, for the piece that has the bar (T1866; feed.rs, `wakes`): what shows the
time of day looks again then. The check plays the login service, whose word it is, and reads two pieces'
lines: the bar's, whose file has an `area`, and another's, which is not told.

It draws nothing of its own to tell, so with gles it returns at once."""
import json
import os
import socket
import threading
import time

SECONDS = (1, 0)  # pixman and gles


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-wakes")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T1866)")
    tools = os.path.join(rt, "bin")
    os.mkdir(tools, 0o700)
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    # With a service manager there is a login service to hear.
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))
    threading.Thread(target=lambda: [None for _ in iter(lambda: note.recv(4096), b"")], daemon=True).start()
    bus = hc.LoginBus(os.path.join(rt, "bus"))
    env = {"DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/bus", "NOTIFY_SOCKET": note.getsockname(), "ROUGE_IDLE_AFTER_FILE": os.path.join(rt, "idle-after"),
           "PATH": tools + ":" + os.environ.get("PATH", "")}
    path = os.path.join(rt, "bar")
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as listener:
        listener.bind(path)
        listener.listen(1)
        bar_file = f"command = {probe} --connect {path}\nfeed = yes\narea = org.rouge.Shell.column\n"
        with hc.lock_with(renderer, target, rt, "wayland-wakes", "vexqjypzwkbm", env, pieces={"bar": bar_file}) as c:
            bar = hc.ShellProbe(listener)
            lines = lambda: [json.loads(l) for l in json.loads(bar("feed"))["lines"]]
            counts = lambda: [l["wakes"] for l in lines() if "wakes" in l]
            try:
                assert hc.wait_for(lambda: bus.sleep_lines and counts(), 5), f"no word with the login service, or with the bar: {bus.sleep_lines}, {counts()}"
                time.sleep(0.3)
                say(set(counts()) == {0} and "wakes" not in c.menu("feed"),
                    f"the piece that has the bar is told that there was no wake yet, and no other piece is told anything: {counts()}")

                bus.sleeps(True)
                hc.wait_for(lambda: lines()[-1]["locked"], 5)
                asleep = lines()[-1]
                bus.sleeps(False)
                hc.wait_for(lambda: counts()[-1] == 1, 2, 0.02)
                now = lines()[-1]
                say(asleep["locked"] and asleep["wakes"] == 0 and now["locked"] and now["wakes"] == 1,
                    f"a sleep is no wake; at the wake it is told, while the screen is locked: {asleep['wakes']}, then {now['wakes']}, locked {now['locked']}")

                for is_so in (True, False, True, False):
                    bus.sleeps(is_so)
                hc.wait_for(lambda: counts()[-1] == 3, 2, 0.02)
                say(counts()[-1] == 3 and counts() == sorted(counts()), f"two in a row are both counted: {counts()}")
                say("wakes" not in c.menu("feed"), "the other piece has heard nothing of it")
            finally:
                bar.close()
