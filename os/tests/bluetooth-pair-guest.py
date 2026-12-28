#!/usr/bin/env python3
"""The guest's part of integrity test BS5 (task T2252): which of the questions
of a pairing two virtual controllers can ask. Run as root, after btvirt:

    python3 -I bluetooth-pair-guest.py

The first controller pairs, with an agent that has the capability of the
service's (KeyboardDisplay); the other side has an agent of its own. The last
line printed is the answer, as JSON."""
import ctypes
import json
import os
import pty
import re
import select
import signal
import socket
import struct
import subprocess
import time

# (name, the other side's controller, how the two find each other, its agent's
# capability, what the test does at each question)
CASES = [
    ("compare", 1, "le", "DisplayYesNo", "yes"),
    ("type-on-device", 1, "le", "KeyboardOnly", "yes"),
    ("type-here", 1, "le", "DisplayOnly", "yes"),
    ("only-a-yes", 1, "le", "NoInputNoOutput", "yes"),
    ("refused", 1, "le", "DisplayYesNo", "no"),
    ("compare-unanswered", 1, "le", "DisplayYesNo", "nothing"),
    ("type-on-device-unanswered", 1, "le", "KeyboardOnly", "nothing"),
    ("old-code", 2, "bredr", "KeyboardDisplay", "yes"),
    ("classic-compare", 1, "bredr", "DisplayYesNo", "yes"),
    ("classic-type-on-device", 1, "bredr", "KeyboardOnly", "yes"),
]
CODE = "4711"
ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]|[\x01\x02\r]")
ASKS = {"compare": re.compile(r"Confirm passkey (\d{6})"), "shows-number": re.compile(r"\[agent\] Passkey: (\d{6})"),
        "shows-code": re.compile(r"\[agent\] PIN code: (\S+)"), "wants-number": re.compile(r"Enter passkey \("),
        "wants-code": re.compile(r"Enter PIN code:"), "wants-yes": re.compile(r"Accept pairing|Authorize service")}
END = re.compile(r"Pairing successful|Failed to pair: *(\S+)")


def busctl(*args):
    return subprocess.run(["busctl", "--system", "--timeout=5", *args], capture_output=True, text=True, timeout=20)


def objects():
    r = busctl("--json=short", "call", "org.bluez", "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects")
    return json.loads(r.stdout)["data"][0] if r.returncode == 0 else {}


def adapter(n, prop, kind=None, value=None):
    path = f"/org/bluez/hci{n}"
    if kind:
        return busctl("set-property", "org.bluez", path, "org.bluez.Adapter1", prop, kind, value).returncode
    out = busctl("get-property", "org.bluez", path, "org.bluez.Adapter1", prop).stdout.strip()
    return out.split(" ", 1)[1].strip('"') if " " in out else ""


class Management:
    """The kernel's Bluetooth management socket: what BlueZ has no property for."""

    def __init__(self):
        self.libc = ctypes.CDLL(None, use_errno=True)
        self.s = socket.socket(socket.AF_BLUETOOTH, socket.SOCK_RAW, socket.BTPROTO_HCI)
        if self.libc.bind(self.s.fileno(), struct.pack("<HHH", socket.AF_BLUETOOTH, 0xffff, 3), 6):
            raise OSError(ctypes.get_errno(), "bind")

    def __call__(self, index, code, value):
        self.s.send(struct.pack("<HHHB", code, index, 1, value))
        end = time.time() + 5
        while time.time() < end and select.select([self.s], [], [], 1)[0]:
            data = self.s.recv(1024)
            event, at = struct.unpack_from("<HH", data)
            if at == index and event in (1, 2) and struct.unpack_from("<H", data, 6)[0] == code:
                return data[8]
        return None


class Agent:
    """A bluetoothctl with an agent, on a terminal of its own."""

    def __init__(self, capability):
        pid, self.fd = pty.fork()
        if pid == 0:
            os.execvpe("bluetoothctl", ["bluetoothctl", "--agent", capability], {"PATH": "/usr/bin", "TERM": "dumb"})
        self.pid, self.text, self.at = pid, "", 0

    def send(self, line, pause=1.0):
        os.write(self.fd, (line + "\n").encode())
        end = time.time() + pause
        while time.time() < end:
            read([self], 0.2)

    def stop(self):
        os.kill(self.pid, signal.SIGKILL)
        os.waitpid(self.pid, 0)
        os.close(self.fd)


def read(agents, seconds):
    for fd in select.select([a.fd for a in agents], [], [], seconds)[0]:
        a = next(a for a in agents if a.fd == fd)
        try:
            a.text += ANSI.sub("", os.read(fd, 4096).decode(errors="replace"))
        except OSError:
            time.sleep(seconds)


def wait(seconds, what):
    end = time.time() + seconds
    while True:
        value = what()
        if value or time.time() > end:
            return value
        time.sleep(0.5)


def forget():
    for path, interfaces in objects().items():
        if "org.bluez.Device1" in interfaces:
            busctl("call", "org.bluez", path.rsplit("/", 1)[0], "org.bluez.Adapter1", "RemoveDevice", "o", path)


def fresh():
    """Three new controllers and a new bluetoothd for each case: what one case
    changes in a controller, a later one must not meet."""
    def sh(*args):
        return subprocess.run(list(args), capture_output=True, text=True, timeout=60).returncode

    sh("systemctl", "stop", "rouge-test-btvirt.service")
    sh("systemctl", "reset-failed", "rouge-test-btvirt.service", "bluetooth.service")
    sh("systemctl", "restart", "bluetooth.service")
    sh("systemd-run", "--quiet", "--collect", "--unit=rouge-test-btvirt", "/usr/libexec/rouge-test/btvirt", "-l3")
    if not wait(45, lambda: all(adapter(n, "Powered") == "true" for n in range(3))):
        raise OSError("no three controllers")
    for n in range(3):
        adapter(n, "Alias", "s", f"device-{n}")


def settings(mgmt, other, which):
    """The other controller: Low Energy alone and advertising (hci1), or
    classic as it starts (hci1), or classic of the old kind, without Secure
    Simple Pairing (hci2)."""
    if which == "bredr" and other == 1:
        return []
    adapter(other, "Powered", "b", "false")
    time.sleep(1)
    said = [mgmt(other, 0x002a, 0) if which == "le" else mgmt(other, 0x000b, 0)]  # BR/EDR off, or SSP off
    adapter(other, "Powered", "b", "true")
    time.sleep(1)
    if which == "le":
        said += [mgmt(other, 0x0007, 1), mgmt(other, 0x0029, 1)]  # connectable, advertising
    return said


def case(mgmt, name, other, which, capability, does):
    out = {"asked": [], "end": None}
    fresh()
    out["set"] = settings(mgmt, other, which)
    adapter(0, "Pairable", "b", "true")
    adapter(other, "Pairable", "b", "true")
    if which == "bredr":
        adapter(other, "Discoverable", "b", "true")
    address = adapter(other, "Address")
    path = f"/org/bluez/hci0/dev_{address.replace(':', '_')}"
    near, far = Agent("KeyboardDisplay"), Agent(capability)
    try:
        far.send("default-agent")
        near.send(f"select {adapter(0, 'Address')}")
        near.send(f"scan {which}")
        out["found"] = bool(wait(30, lambda: path in objects()))
        if not out["found"]:
            out["near"] = [p for p in objects() if p.startswith("/org/bluez/hci0/")]
            return out
        near.text, far.text = "", ""
        start = time.time()
        os.write(near.fd, f"pair {address}\n".encode())
        number, answered = None, set()
        while time.time() - start < 100:
            read([near, far], 0.3)
            for side, agent in (("computer", near), ("device", far)):
                for kind, pattern in ASKS.items():
                    for m in pattern.finditer(agent.text):
                        # A prompt is drawn again after each line printed: once.
                        key = (side, kind, m.group(0))
                        if key in answered:
                            continue
                        answered.add(key)
                        value = m.group(1) if m.groups() else None
                        out["asked"].append([side, kind, value, round(time.time() - start, 1)])
                        if kind.startswith("shows"):
                            number = value
                        elif does != "nothing":
                            said = {"compare": does, "wants-yes": "yes", "wants-code": CODE}.get(kind)
                            if kind == "wants-number":
                                wait(5, lambda: read([near, far], 0.3) or number_of(near, far))
                                said = number_of(near, far) or "000000"
                            if does == "no" and kind == "compare" and side == "device":
                                said = "yes"
                            os.write(agent.fd, f"{said}\n".encode())
            ended = END.search(near.text)
            if ended:
                out["end"] = "paired" if ended.group(1) is None else ended.group(1)
                break
        out["seconds"] = round(time.time() - start, 1)
        out["paired"] = busctl("get-property", "org.bluez", path, "org.bluez.Device1", "Paired").stdout.strip()
        out["kept"] = path in objects()
        out["said"] = {"computer": near.text[-600:], "device": far.text[-600:]}
    finally:
        near.stop()
        far.stop()
        forget()
    return out


def number_of(near, far):
    for agent in (near, far):
        m = ASKS["shows-number"].search(agent.text)
        if m:
            return m.group(1)
    return None


def main():
    mgmt = Management()
    results = {}
    for name, other, which, capability, does in CASES:
        try:
            r = case(mgmt, name, other, which, capability, does)
        except (OSError, subprocess.SubprocessError, ValueError) as e:
            r = {"error": f"{type(e).__name__}: {e}"}
        said = r.pop("said", None)
        print(f"{name}: {json.dumps(r)}", flush=True)
        if said and r.get("end") != "paired":
            print(f"  computer: {said['computer']!r}\n  device: {said['device']!r}", flush=True)
        results[name] = r
    print(json.dumps({"cases": results}))


if __name__ == "__main__":
    main()
