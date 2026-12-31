#!/usr/bin/env python3
"""The limits of a person's session bus, seen from a signed-in person's program (T2443).

One connection asks for more match rules, names and pending replies than the bus
gives one connection, while others go on. Prints JSON: how many of each were
taken before the first refusal and its error, what other connections got, and
the running bus's process, settings file and unit limits.
The number of connections is not tried: it would take thousands.
"""
import json
import os
import socket
import struct
import subprocess
import xml.etree.ElementTree as ET

BUS = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
TRIED = 5000  # more than any of the limits tried, so that "never refused" ends


def pad(b, n):
    return b + bytes(-len(b) % n)


def string(value):
    return struct.pack("<I", len(value)) + value.encode() + b"\0"


class Connection:
    def __init__(self):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(30)
        self.s.connect(os.environ["XDG_RUNTIME_DIR"] + "/bus")
        self.s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
        assert self.s.recv(200).startswith(b"OK")
        self.s.sendall(b"BEGIN\r\n")
        self.got, self.serial = bytearray(), 0
        _, _, body = self.answer(self.send(*BUS, "Hello"))
        self.name = body[4:-1].decode()

    def send(self, dest, path, interface, member, body=b"", signature=""):
        self.serial += 1
        fields = b""
        named = [(1, "o", path), (6, "s", dest), (2, "s", interface), (3, "s", member)]
        for code, kind, value in named + ([(8, "g", signature)] if signature else []):
            fields = pad(fields, 8) + bytes([code, 1]) + kind.encode() + b"\0"
            fields += bytes([len(value)]) + value.encode() + b"\0" if kind == "g" else string(value)
        head = struct.pack("<cBBBIII", b"l", 1, 0, 1, len(body), self.serial, len(fields))
        self.s.sendall(pad(head + fields, 8) + body)
        return self.serial

    def read(self):
        """The next message: (the serial it answers or 0, its error's name or "", body)."""
        while True:
            if len(self.got) >= 16:
                size, _, length = struct.unpack_from("<III", self.got, 4)
                start = (16 + length + 7) // 8 * 8
                if len(self.got) >= start + size:
                    break
            more = self.s.recv(65536)
            if not more:
                raise ConnectionResetError("the bus closed the connection")
            self.got += more
        at, answers, error = 16, 0, ""
        while at < 16 + length:
            at = (at + 7) // 8 * 8
            code, kind = self.got[at], chr(self.got[at + 2])
            at += 4
            if kind == "g":
                at += self.got[at] + 2
                continue
            at = (at + 3) // 4 * 4
            value = struct.unpack_from("<I", self.got, at)[0]
            at += 4
            if kind == "u":
                answers = value if code == 5 else answers
            else:
                error = self.got[at:at + value].decode() if code == 4 else error
                at += value + 1
        body = bytes(self.got[start:start + size])
        del self.got[:start + size]
        return answers, error, body

    def answer(self, serial):
        while True:
            got = self.read()
            if got[0] == serial:
                return got

    def answers(self):
        return self.answer(self.send(*BUS, "GetId"))[1] == ""


def until_refused(ask):
    for n in range(TRIED):
        error = ask(n)
        if error:
            return {"taken": n, "error": error}
    return {"taken": TRIED, "error": ""}


def replies(greedy):
    """Calls to a connection of our own that never answers: all stay waiting."""
    mute = Connection()
    first = greedy.serial + 1
    for _ in range(TRIED):
        greedy.send(mute.name, "/x", "com.rougeos.test.Mute", "Ask")
        if greedy.serial - first < 100:
            continue
        # Read what has been refused so far, so that nothing piles up.
        greedy.s.setblocking(False)
        try:
            more = greedy.s.recv(65536)
            greedy.got += more
        except BlockingIOError:
            more = b""
        greedy.s.settimeout(30)
        if more:
            break
    greedy.s.settimeout(3)
    refused = []
    try:
        while True:
            answers, error, _ = greedy.read()
            if error:
                refused.append((answers, error))
    except TimeoutError:
        pass
    greedy.s.settimeout(30)
    if not refused:
        return {"taken": TRIED, "error": ""}
    return {"taken": min(refused)[0] - first, "error": min(refused)[1]}


def shown(*args):
    return subprocess.run(["systemctl", "--user", "show", "dbus.service", *args],
                          capture_output=True, text=True).stdout.strip()


def main():
    res = {"pid": shown("-P", "MainPID"), "memory_high": shown("-P", "MemoryHigh"), "tasks_max": shown("-P", "TasksMax")}
    with open(f"/proc/{res['pid']}/cmdline", "rb") as f:
        argv = f.read().decode().split("\0")
    config = next((a.split("=", 1)[1] for a in argv if a.startswith("--config-file=")), None)
    res["config"] = config
    if config:
        res["limits"] = {e.get("name"): int(e.text) for e in ET.parse(config).getroot().iter("limit")}
    other, greedy = Connection(), Connection()

    def match(n):
        rule = string(f"type='signal',interface='com.rougeos.test.I{n}'")
        return greedy.answer(greedy.send(*BUS, "AddMatch", rule, "s"))[1]

    def name(n):
        asked = pad(string(f"com.rougeos.test.Greedy{n}"), 4) + struct.pack("<I", 0)
        return greedy.answer(greedy.send(*BUS, "RequestName", asked, "su"))[1]

    res["match_rules"] = until_refused(match)
    res["names"] = until_refused(name)
    res["replies"] = replies(greedy)
    res["other_answers"] = other.answers()
    res["new_answers"] = Connection().answers()
    res["pid_after"] = shown("-P", "MainPID")
    print(json.dumps(res))


if __name__ == "__main__":
    main()
