#!/usr/bin/env python3
"""The limits for each app on the session bus, seen through the proxy that
Flatpak started for an app (T2619; os/docs/apps.md). Run as the signed-in
person with org.rouge.Test and org.rouge.Test.Ask.None installed.

Each of two apps is started and waits. Connections are made to the socket of
its own proxy, as its programs' would be. The first takes each thing until it
is refused; the second takes a little, while the first holds all it got.
Prints JSON.
"""
import glob
import importlib.util
import json
import os
import socket
import struct
import subprocess
import time

spec = importlib.util.spec_from_file_location(
    "bus_limits", os.path.join(os.path.dirname(os.path.realpath(__file__)), "bus-limits-guest.py"))
bus = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bus)

APP, SECOND = "org.rouge.Test", "org.rouge.Test.Ask.None"

class Through(bus.Connection):
    """A connection through the proxy at `path`."""

    def __init__(self, path):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(30)
        self.s.connect(path)
        self.s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
        assert self.s.recv(200).startswith(b"OK")
        self.s.sendall(b"BEGIN\r\n")
        self.got, self.serial = bytearray(), 0
        _, _, body = self.answer(self.send(*bus.BUS, "Hello"))
        self.name = body[4:-1].decode()

    def error(self, member, body=b"", signature=""):
        return self.answer(self.send(*bus.BUS, member, body, signature))[1]


def sockets():
    return set(glob.glob(os.environ["XDG_RUNTIME_DIR"] + "/.dbus-proxy/session-bus-proxy-*"))


def start(app):
    """The app, waiting, and the socket of its proxy."""
    before = sockets()
    run = subprocess.Popen(["flatpak", "run", "--command=bash", app, "-c", "echo up; read x"],
                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    assert run.stdout.readline() == "up\n", app
    (path,) = sockets() - before
    return run, path


def rule(n):
    return bus.string(f"type='signal',interface='com.rougeos.test.I{n}'")


def name(n):
    return bus.pad(bus.string(n), 4) + struct.pack("<I", 0)


def connections(path):
    held = []
    while len(held) < 200:
        try:
            held.append(Through(path))
        except (OSError, AssertionError):
            break
    return held


def first_refused(ask):
    for n in range(bus.TRIED):
        error = ask(n)
        if error:
            return {"taken": n, "error": error}
    return {"taken": bus.TRIED, "error": ""}


def pid():
    return bus.shown("-P", "MainPID")


def desktop():
    return subprocess.run(["busctl", "--user", "--timeout=30", "call", "org.freedesktop.portal.Desktop",
                           "/org/freedesktop/portal/desktop", "org.freedesktop.DBus.Peer", "Ping"],
                          capture_output=True).returncode == 0


def main():
    res = {"pid": pid()}
    app, path = start(APP)
    held = connections(path)
    res["connections"] = len(held)
    one, silent = held[0], held[1]
    assert silent.error("RequestName", name(f"{APP}.Silent"), "su") == ""
    # Over two connections: the bus refuses one of them at 2048 by itself, the
    # few rules counted in that the proxy sets on each.
    res["match_rules"] = first_refused(lambda n: held[0 if n < 1024 else 2].error("AddMatch", rule(n), "s"))
    res["names"] = first_refused(lambda n: one.error("RequestName", name(f"{APP}.N{n}"), "su"))

    def call():
        one.send(f"{APP}.Silent", "/x", "com.rougeos.test.Silent", "Ask")

    for _ in range(1023):
        call()
    res["calls_below"] = one.error("GetId")
    call()
    res["calls_at"] = one.error("GetId")

    # Meanwhile.
    second, other = start(SECOND)
    two = Through(other)
    res["second"] = [two.error("GetId"), two.error("AddMatch", rule(0), "s"),
                     two.error("RequestName", name(f"{SECOND}.N"), "su")]
    res["desktop"] = desktop()
    res["new_connection"] = bus.Connection().answers()
    res["pid_after"] = pid()
    res["still_refused"] = one.error("GetId")
    # The service that never answered goes: the bus answers all those calls,
    # and the app can call again.
    silent.s.close()
    time.sleep(1)
    res["calls_after"] = Through(path).error("GetId")
    res["rules_after"] = one.error("RemoveMatch", rule(0), "s") or one.error("AddMatch", rule(0), "s")
    for run in (app, second):
        run.stdin.close()
        run.wait(timeout=30)
    print(json.dumps(res))


main()
