#!/usr/bin/env python3
"""What NetworkManager and the Wi-Fi program say when a join fails, inside the
test machine; run by integrity.py's NW0 (T898).

    network-answers-guest.py CASE...    (all: every case)

As root, on a machine without a radio of its own, with network-radios.py beside
this file. It prints what happened and judges nothing: the network service's
reasons are written from it. Each step is a time in seconds since the case's
action, who spoke, and what.
"""
import json
import os
import subprocess
import sys
import threading
import time
import uuid

RADIOS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "network-radios.py")
NM, NM_PATH = "org.freedesktop.NetworkManager", "/org/freedesktop/NetworkManager"
WIFI, ACTIVE = f"{NM}.Device.Wireless", f"{NM}.Connection.Active"
SUPPLICANT = "fi.w1.wpa_supplicant1"
RIGHT, WRONG = "correct horse battery staple", "incorrect horse battery staple"
ONE, TWO = "rouge-test-one", "rouge-test-two"
# What the Wi-Fi program tells of a join; the rest of its properties are the
# list of base stations and the signal.
TOLD = ("State", "DisconnectReason", "AuthStatusCode", "AssocStatusCode", "CurrentAuthMode")
QUIET = {"ScanDone", "BSSAdded", "BSSRemoved", "NetworkAdded", "NetworkRemoved", "NetworkSelected"}


def sh(argv, timeout=60):
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=timeout)
    return r.returncode, r.stdout.strip()


def radios(*args):
    rc, out = sh([sys.executable, "-I", RADIOS, *map(str, args)])
    if rc != 0:
        raise RuntimeError(f"radios {args}: {out}")
    return out


def words(kind, value):
    """A value as busctl takes it. A variant is (its type, its value)."""
    if kind == "ay":
        return [str(len(value)), *map(str, value)]
    if kind == "aay":
        return [str(len(value)), *(w for v in value for w in words("ay", v))]
    if kind == "a{sv}":
        return [str(len(value)), *(w for k, (t, v) in value.items() for w in [k, t, *words(t, v)])]
    if kind == "a{sa{sv}}":
        return [str(len(value)), *(w for k, v in value.items() for w in [k, *words("a{sv}", v)])]
    return [str(value).lower() if kind == "b" else str(value)]


def call(path, interface, method, kinds=(), *values):
    rc, out = sh(["busctl", "--json=short", "call", NM, path, interface, method,
                  *(["".join(kinds)] if kinds else []), *(w for k, v in zip(kinds, values) for w in words(k, v))])
    if rc != 0:
        raise RuntimeError(f"{method}: {out}")
    return json.loads(out)["data"] if out else []


def get(path, interface, name):
    rc, out = sh(["busctl", "--json=short", "get-property", NM, path, interface, name])
    return json.loads(out)["data"] if rc == 0 else None


class Bus:
    """Every message of the two programs, each with the time it was read."""

    def __init__(self):
        self.heard, self.new = [], threading.Condition()
        self.process = subprocess.Popen(
            ["busctl", "--json=short", "monitor", f"--match=type='signal',sender='{NM}'",
             f"--match=type='signal',sender='{SUPPLICANT}'"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, errors="replace")
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.process.stdout:
            now = time.monotonic()
            if line.startswith("{"):
                with self.new:
                    self.heard.append((now, json.loads(line)))
                    self.new.notify_all()

    def wait(self, since, test, seconds):
        """The first message after `since` that `test` says yes to."""
        end, at = time.monotonic() + seconds, 0
        while True:
            with self.new:
                if len(self.heard) == at:
                    self.new.wait(max(0, end - time.monotonic()))
                heard, at = self.heard[at:], len(self.heard)
            # Not under the lock: a test may ask the service something.
            for t, m in heard:
                if t >= since and test(m):
                    return t, m
            if time.monotonic() >= end:
                return None

    def steps(self, since):
        """What was said about joining since then, one line each."""
        out = []
        with self.new:
            heard = [(t, m) for t, m in self.heard if t >= since]
        for t, m in heard:
            interface, member, data = m["interface"], m["member"], m["payload"]["data"]
            last = m["path"].rsplit("/", 1)[-1]
            if member == "StateChanged" and interface == f"{NM}.Device" and m["path"] == DEVICE:
                said = f"device {data[1]} to {data[0]}, reason {data[2]}"
            elif member == "StateChanged" and interface == ACTIVE:
                said = f"attempt {last}: state {data[0]}, reason {data[1]}"
            elif interface.startswith(SUPPLICANT) and member not in QUIET and member != "PropertiesChanged":
                said = f"wifi program: {member} {json.dumps(data)[:200]}"
            elif member == "PropertiesChanged" and (interface.startswith(SUPPLICANT) or str(data[0]).startswith(SUPPLICANT)):
                changed = data[1] if isinstance(data[0], str) else data[0]
                told = [f"{k}={v['data']}" for k, v in changed.items() if k in TOLD]
                if not told:
                    continue
                said = f"wifi program: {' '.join(told)}"
            else:
                continue
            # The Wi-Fi program sends a change in an old form and a new one.
            if not out or not out[-1].endswith(f" {said}"):
                out.append(f"  {t - since:7.3f} {said}")
        return out


def profile(name, key=None, password=None):
    settings = {
        "connection": {"id": ("s", name), "uuid": ("s", str(uuid.uuid4())), "type": ("s", "802-11-wireless"),
                       "autoconnect": ("b", True)},
        "802-11-wireless": {"ssid": ("ay", name.encode()), "mode": ("s", "infrastructure")},
    }
    if key:
        settings["802-11-wireless-security"] = {"key-mgmt": ("s", key), "psk": ("s", password)}
    return settings


def kinds(name):
    """The kinds of security under which this name is seen."""
    out = []
    for path in get(DEVICE, WIFI, "AccessPoints") or []:
        if bytes(get(path, f"{NM}.AccessPoint", "Ssid") or b"") == name.encode():
            flags = get(path, f"{NM}.AccessPoint", "RsnFlags") or 0
            # 0x100: a password as in WPA2; 0x400: as in WPA3.
            out.append({0: "open", 0x100: "wpa2", 0x400: "wpa3", 0x500: "both"}.get(flags & 0x500))
    return out


def seen(name, kind=None, seconds=60):
    """Looks around until the name is there with this kind of security alone,
    or with none is gone."""
    start = time.monotonic()
    while time.monotonic() - start < seconds:
        if kinds(name) == ([kind] if kind else []):
            return time.monotonic() - start
        try:
            call(DEVICE, WIFI, "RequestScan", ("a{sv}",), {})
        except RuntimeError:
            pass  # asked too soon after the last one
        time.sleep(1)
    print(f"  after {seconds} s {name} is seen as {kinds(name)}, not {kind}")
    return None


def joined():
    """The name of the network the computer is joined to, or nothing."""
    path = get(DEVICE, f"{NM}.Device", "ActiveConnection")
    if not path or path == "/" or get(path, ACTIVE, "State") != 2:
        return None
    return get(path, ACTIVE, "Id")


def ended(path):
    """A test for: this attempt has succeeded (2) or is over (4)."""
    return lambda m: (m["path"] == path and m["interface"] == ACTIVE and m["member"] == "StateChanged"
                      and m["payload"]["data"][0] in (2, 4))


def up_again(name):
    """A test for: the computer is joined to `name`."""
    return lambda m: (m["interface"] == ACTIVE and m["member"] == "StateChanged" and m["payload"]["data"][0] == 2
                      and get(m["path"], ACTIVE, "Id") == name)


def attempt(title, name, key=None, password=None, seconds=90, meanwhile=None):
    """One join as the service will make it: tried in memory, saved once it is
    joined, taken away when it failed. The saved network's path, or nothing.
    `meanwhile` is done three seconds after it began."""
    print(f"\n== {title}")
    start = time.monotonic()
    try:
        connection, path, _ = call(NM_PATH, NM, "AddAndActivateConnection2", ("a{sa{sv}}", "o", "o", "a{sv}"),
                                   profile(name, key, password), DEVICE, "/", {"persist": ("s", "memory")})
    except RuntimeError as e:
        print(f"  RESULT not begun: {e}")
        return None
    if meanwhile:
        time.sleep(3)
        meanwhile()
    end = BUS.wait(start, ended(path), seconds)
    if end is None:
        print(f"  NO END within {seconds} s")
    state = end[1]["payload"]["data"] if end else None
    good = state is not None and state[0] == 2
    if good:
        # 1: to the disk, with the settings it has.
        call(connection, f"{NM}.Settings.Connection", "Update2", ("a{sa{sv}}", "u", "a{sv}"), {}, 1, {})
    else:
        call(connection, f"{NM}.Settings.Connection", "Delete")
    gone = time.monotonic() - start
    if not good:
        time.sleep(3)  # what is said after the end counts too
    print("\n".join(BUS.steps(start)))
    print(f"  RESULT {'joined' if good else 'failed'} after {end[0] - start if end else seconds:.1f} s, attempt's end {state}, "
          f"{'saved' if good else 'removed'} by {gone:.1f} s, now joined to {joined()}")
    return connection if good else None


def forget_all():
    for path in call("/org/freedesktop/NetworkManager/Settings", f"{NM}.Settings", "ListConnections")[0]:
        kind = call(path, f"{NM}.Settings.Connection", "GetSettings")[0]["connection"]["type"]["data"]
        if kind == "802-11-wireless":
            call(path, f"{NM}.Settings.Connection", "Delete")
    time.sleep(2)


def watch(title, seconds, start):
    """What the computer does by itself for so long."""
    time.sleep(seconds)
    print("\n".join(BUS.steps(start)))
    print(f"  RESULT {title}: {seconds} s later joined to {joined()}, device state {get(DEVICE, NM + '.Device', 'State')}, "
          f"joins by itself {get(DEVICE, NM + '.Device', 'Autoconnect')}")


def station(n, name, kind, *more):
    radios("station", n, name, kind, *([] if kind == "open" else [RIGHT]), *more)
    return seen(name, kind)


def passwords():
    for kind, key in (("wpa2", "wpa-psk"), ("wpa3", "sae"), ("both", "wpa-psk")):
        forget_all()
        station(1, ONE, kind)
        attempt(f"{kind}: a wrong password", ONE, key, WRONG)
        attempt(f"{kind}: the right one, straight after it", ONE, key, RIGHT)
    forget_all()
    # A profile that also takes WPA2, on a network with WPA3 alone.
    station(1, ONE, "wpa3")
    attempt("wpa3 with the key kind of WPA2 and WPA3: a wrong password", ONE, "wpa-psk", WRONG)


def switch(on):
    sh(["busctl", "set-property", NM, NM_PATH, NM, "WirelessEnabled", "b", str(on).lower()])
    end = time.monotonic() + 15
    # 30: there, and joined to nothing.
    while on and (get(DEVICE, f"{NM}.Device", "State") or 0) < 30 and time.monotonic() < end:
        time.sleep(0.1)


def refusing():
    """Whether "it does not let this computer in" looks different from a wrong
    password; and a join that is cut."""
    for kind, key in (("wpa2", "wpa-psk"), ("wpa3", "sae")):
        forget_all()
        station(1, ONE, kind, "full")
        attempt(f"{kind}: the right password, and the base station lets nobody in", ONE, key, RIGHT)
    forget_all()
    station(1, ONE, "wpa2", "no-addresses")
    attempt("the base station goes away before an address is given", ONE, "wpa-psk", RIGHT, meanwhile=lambda: radios("stop", 1))
    station(1, ONE, "wpa2", "no-addresses")
    attempt("Wi-Fi is turned off before an address is given", ONE, "wpa-psk", RIGHT, meanwhile=lambda: switch(False))
    switch(True)


def stronger():
    """A saved network of WPA2 and WPA3 goes on with WPA3 alone."""
    forget_all()
    station(1, ONE, "both")
    saved = attempt("a network with WPA2 and WPA3, saved", ONE, "wpa-psk", RIGHT)
    print("\n== now it has WPA3 alone")
    start = time.monotonic()
    radios("station", 1, ONE, "wpa3", RIGHT)
    watch("WPA3 alone", 45, start)
    if joined() is None:
        start = time.monotonic()
        try:
            call(NM_PATH, NM, "ActivateConnection", ("o", "o", "o"), saved, DEVICE, "/")
            watch("asked for", 10, start)
        except RuntimeError as e:
            print(f"  RESULT not begun: {e}")


def looking():
    """How soon after one look around the next is taken, and how its end shows."""
    forget_all()
    station(1, ONE, "wpa2")
    for title, options in (("everything", {}), ("everything, at once again", {}), ("one name", {"ssids": ("aay", [TWO.encode()])})):
        before, start = get(DEVICE, WIFI, "LastScan"), time.monotonic()
        try:
            call(DEVICE, WIFI, "RequestScan", ("a{sv}",), options)
            said = "taken"
        except RuntimeError as e:
            said = f"not taken: {e}"
        while get(DEVICE, WIFI, "LastScan") == before and time.monotonic() - start < 20:
            time.sleep(0.05)
        print(f"  RESULT looking for {title}: {said}; over after {time.monotonic() - start:.1f} s, it is "
              f"{'the same' if get(DEVICE, WIFI, 'LastScan') == before else 'another'} look")


def others():
    forget_all()
    station(1, ONE, "open")
    attempt("open", ONE)
    forget_all()
    attempt("a name that nobody answers to", "rouge-test-nobody", "wpa-psk", RIGHT)
    station(1, ONE, "wpa2", "no-addresses")
    attempt("wpa2, the right password, and no address given", ONE, "wpa-psk", RIGHT)


def changed():
    """A saved network gets another password: what the computer says when it
    tries by itself with the one it keeps."""
    for kind, key in (("wpa2", "wpa-psk"), ("wpa3", "sae")):
        forget_all()
        station(1, ONE, kind)
        attempt(f"{kind}: a network that is saved", ONE, key, RIGHT)
        print(f"\n== {kind}: its password changes")
        start = time.monotonic()
        radios("station", 1, ONE, kind, WRONG)
        watch("the kept password no longer holds", 60, start)


def leaving():
    forget_all()
    station(1, ONE, "wpa2")
    attempt("a network to leave", ONE, "wpa-psk", RIGHT)

    print("\n== leaving it, by ending what is active; nothing else is saved")
    start = time.monotonic()
    call(NM_PATH, NM, "DeactivateConnection", ("o",), get(DEVICE, f"{NM}.Device", "ActiveConnection"))
    watch("left", 40, start)

    print("\n== its base station goes and comes back")
    start = time.monotonic()
    radios("stop", 1)
    away = seen(ONE, None, 90)
    again = station(1, ONE, "wpa2")
    print(f"  gone from the list after {away} s, back after {again} s")
    watch("after it came back", 30, start)

    print("\n== Wi-Fi off and on")
    start = time.monotonic()
    switch(False)
    time.sleep(3)
    switch(True)
    # The switch is every radio's: the base station's too.
    radios("station", 1, ONE, "wpa2", RIGHT)
    watch("after off and on", 30, start)

    station(2, TWO, "wpa2")
    attempt("a second network, saved too", TWO, "wpa-psk", RIGHT)
    print("\n== leaving the second, with the first one saved and in range")
    start = time.monotonic()
    call(NM_PATH, NM, "DeactivateConnection", ("o",), get(DEVICE, f"{NM}.Device", "ActiveConnection"))
    watch("left the second", 30, start)

    if joined() is None:
        attempt("the second again", TWO, "wpa-psk", RIGHT)
    print("\n== leaving by the device's own call")
    start = time.monotonic()
    call(DEVICE, f"{NM}.Device", "Disconnect")
    watch("left by the device", 30, start)


def back():
    forget_all()
    station(1, ONE, "wpa2")
    attempt("the network the computer is on", ONE, "wpa-psk", RIGHT)
    for title, kind, name, key in (("a wrong password at another, wpa2", "wpa2", TWO, "wpa-psk"),
                                   ("a wrong password at another, wpa3", "wpa3", TWO, "sae"),
                                   ("a name that nobody answers to", None, "rouge-test-nobody", "wpa-psk")):
        if kind:
            station(2, TWO, kind)
        start = time.monotonic()
        attempt(title, name, key, WRONG)
        home = BUS.wait(start, up_again(ONE), 60)
        left = BUS.wait(start, lambda m: m["interface"] == f"{NM}.Device" and m["path"] == DEVICE
                        and m["member"] == "StateChanged" and m["payload"]["data"][1] == 100, 0)
        print(f"  RESULT left the old network at {left[0] - start if left else -1:.1f} s, "
              f"back on it at {home[0] - start if home else -1:.1f} s")


CASES = {"passwords": passwords, "others": others, "refusing": refusing, "changed": changed, "stronger": stronger,
         "leaving": leaving, "back": back, "looking": looking}

if __name__ == "__main__":
    asked = list(CASES) if sys.argv[1:] == ["all"] else sys.argv[1:]
    if not asked or any(c not in CASES for c in asked):
        sys.exit(__doc__)
    print(sh(["NetworkManager", "--version"])[1], "|", sh(["wpa_supplicant", "-v"])[1].splitlines()[0])
    BUS = Bus()
    CARD, DEVICE, until = radios("up", 2), None, time.monotonic() + 30
    while time.monotonic() < until and (not DEVICE or get(DEVICE, f"{NM}.Device", "State") < 30):
        time.sleep(0.25)
        if not DEVICE:
            DEVICE = next((p for p in get(NM_PATH, NM, "AllDevices") or [] if get(p, f"{NM}.Device", "Interface") == CARD), None)
    print(f"{CARD}, device state {get(DEVICE, NM + '.Device', 'State')}, the Wi-Fi program can: "
          + sh(["busctl", "--json=short", "get-property", SUPPLICANT, "/fi/w1/wpa_supplicant1", SUPPLICANT, "Capabilities"])[1])
    failed = 0
    for c in asked:
        switch(True)  # a case before this one may have broken off
        try:
            CASES[c]()
        except Exception as e:  # the other cases still answer their question
            failed = 1
            print(f"  CASE {c} BROKE OFF: {type(e).__name__}: {e}")
    sys.exit(failed)
