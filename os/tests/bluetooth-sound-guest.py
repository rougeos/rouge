#!/usr/bin/env python3
"""The guest's part of integrity test BT4 (task T2246): what a signed-in
person's programs may ask of BlueZ on the system bus. Run as root:

    python3 -I bluetooth-sound-guest.py PART UID

PART is endpoints, play, look, number, seen, allowed or refused. The last line
printed is the part's answer, as JSON."""
import json
import math
import os
import pwd
import re
import select
import struct
import subprocess
import sys
import time
import wave

MONITOR = "/run/bt4/monitor.json"
UID = int(sys.argv[2])
PERSON = pwd.getpwuid(UID)
AS_PERSON = ["setpriv", f"--reuid={UID}", f"--regid={PERSON.pw_gid}", "--init-groups", "--", "env", "-i",
             "PATH=/usr/bin:/bin", f"HOME={PERSON.pw_dir}", f"XDG_RUNTIME_DIR=/run/user/{UID}",
             f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{UID}/bus"]
AUDIO_SOURCE, AUDIO_SINK = "0000110a-0000-1000-8000-00805f9b34fb", "0000110b-0000-1000-8000-00805f9b34fb"


def run(args, timeout=30, person=False):
    try:
        r = subprocess.run((AS_PERSON if person else []) + args, capture_output=True, text=True, timeout=timeout)
        return r.returncode, (r.stdout + r.stderr).strip()
    except subprocess.TimeoutExpired:
        return 124, "timed out"


def busctl(*args, person=False, timeout=5):
    return run(["busctl", "--system", f"--timeout={timeout}", *args], timeout=timeout + 10, person=person)


def get(path, interface, prop):
    rc, out = busctl("get-property", "org.bluez", path, interface, prop)
    return out.split(" ", 1)[1].strip('"') if rc == 0 and " " in out else ""


def objects():
    rc, out = busctl("--json=short", "call", "org.bluez", "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects")
    return json.loads(out)["data"][0] if rc == 0 else {}


def address(n):
    return get(f"/org/bluez/hci{n}", "org.bluez.Adapter1", "Address")


def device(n, other):
    return f"/org/bluez/hci{n}/dev_{address(other).replace(':', '_')}"


def wait(seconds, what):
    end = time.time() + seconds
    while True:
        value = what()
        if value or time.time() > end:
            return value
        time.sleep(0.5)


def transport():
    """The computer's transport to the headphones: hci0's, its own end a source."""
    for path, interfaces in objects().items():
        t = interfaces.get("org.bluez.MediaTransport1")
        if t and path.startswith(device(0, 1) + "/") and t["UUID"]["data"].lower() == AUDIO_SOURCE:
            return path, {k: v["data"] for k, v in t.items()}
    return "", {}


def endpoints():
    """Whether the person's sound server has made itself known to the adapters."""
    def both():
        uuids = [busctl("get-property", "org.bluez", f"/org/bluez/hci{n}", "org.bluez.Adapter1", "UUIDs")[1]
                 for n in (0, 1)]
        return all(AUDIO_SOURCE in u and AUDIO_SINK in u for u in uuids)

    registered = bool(wait(45, both))
    units = run(["systemctl", "--user", "is-active", "pipewire.service", "wireplumber.service", "mpris-proxy.service"],
                person=True)[1].split()
    return {"registered": registered, "units": units}


def tone(path, seconds):
    with wave.open(path, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(48000)
        w.writeframes(b"".join(struct.pack("<hh", s, s) for s in
                               (int(3000 * math.sin(i * 2 * math.pi * 440 / 48000)) for i in range(48000 * seconds))))
    os.chmod(path, 0o644)


def play():
    """The system connects the headphones; the person's session plays to them
    and sets their volume."""
    out = {}
    for n, other in ((0, 1), (1, 0)):
        busctl("set-property", "org.bluez", device(n, other), "org.bluez.Device1", "Trusted", "b", "true")
    busctl("call", "org.bluez", device(0, 1), "org.bluez.Device1", "Disconnect", timeout=20)
    time.sleep(2)
    rc, said = busctl("call", "org.bluez", device(0, 1), "org.bluez.Device1", "Connect", timeout=30)
    out["connect"] = [rc, said[:200]]
    name = "bluez_output." + address(1).replace(":", "_")

    def sink():
        for line in run(["pactl", "list", "short", "sinks"], person=True)[1].splitlines():
            if name in line:
                return line.split()[1]
        return ""

    out["sink"] = wait(30, sink)
    if not out["sink"]:
        out["sinks"] = run(["pactl", "list", "short", "sinks"], person=True)[1][:600]
        out["objects"] = sorted(p for p in objects() if "/dev_" in p)
        return out
    tone("/run/bt4/tone.wav", 20)
    player = subprocess.Popen(AS_PERSON + ["pw-play", "--target", out["sink"], "/run/bt4/tone.wav"],
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    out["stream"] = wait(15, lambda: transport()[1].get("State") == "active")
    out["before"] = transport()[1].get("Volume")
    steps = []
    for percent in ("30%", "70%"):
        rc, said = run(["pactl", "set-sink-volume", out["sink"], percent], person=True)
        time.sleep(2)
        steps.append([rc, run(["pactl", "get-sink-volume", out["sink"]], person=True)[1].split("\n")[0][:80],
                      transport()[1].get("Volume")])
    out["volume"] = steps
    out["playing"] = player.poll() is None
    try:
        out["player"] = player.communicate(timeout=30)[0].decode(errors="replace")[:300]
        out["player_rc"] = player.returncode
    except subprocess.TimeoutExpired:
        player.kill()
        out["player_rc"] = "did not end"
    return out


def number():
    """For Kit's T2224: the computer pairs with the third controller, an agent
    with a display and yes/no on each side."""
    def agent():
        return subprocess.Popen(["stdbuf", "-oL", "bluetoothctl", "--agent", "DisplayYesNo"],
                                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def say(p, line):
        p.stdin.write((line + "\n").encode())
        p.stdin.flush()

    here, there, c = address(0), address(2), device(0, 2)
    other, mine = agent(), agent()
    said = {other: "", mine: ""}
    numbers = {}

    def read(seconds, done):
        end = time.time() + seconds
        while time.time() < end and not done():
            for f in select.select([p.stdout for p in said], [], [], 0.5)[0]:
                p = other if f is other.stdout else mine
                said[p] += re.sub(r"\x1b\[[0-9;]*[A-Za-z]|[\x01\x02\r]", "", os.read(f.fileno(), 4096).decode(errors="replace"))
                m = re.search(r"Confirm passkey (\d+)", said[p])
                if m and p not in numbers:
                    numbers[p] = m.group(1)
                    say(p, "yes")
        return done()

    time.sleep(1)
    say(other, "default-agent")
    read(5, lambda: "successful" in said[other])
    say(mine, f"select {here}")
    say(mine, "scan on")
    read(30, lambda: bool(get(c, "org.bluez.Device1", "Address")))
    say(mine, f"pair {there}")
    read(30, lambda: get(c, "org.bluez.Device1", "Paired") == "true")
    out = {"computer": numbers.get(mine), "device": numbers.get(other), "paired": get(c, "org.bluez.Device1", "Paired")}
    if not (out["computer"] and out["computer"] == out["device"]):
        out["said"] = [said[mine][-500:], said[other][-500:]]
    for p in said:
        p.kill()
    return out


def seen():
    """What the person's programs asked BlueZ, from the bus's monitor, and what
    of it the bus refused. Read while those programs run."""
    owner = busctl("call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                   "GetNameOwner", "s", "org.bluez")[1].split('"')[1]
    who, calls, asked, refused = {}, {}, set(), []

    def program(name):
        if name not in who:
            rc, out = busctl("call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                             "GetConnectionUnixProcessID", "s", name)
            try:
                pid = out.split()[1]
                with open(f"/proc/{pid}/status") as f:
                    uid = int(re.search(r"^Uid:\s+(\d+)", f.read(), re.M).group(1))
                with open(f"/proc/{pid}/comm") as f:
                    who[name] = f.read().strip() if uid == UID else ""
            except (IndexError, OSError, ValueError):
                who[name] = ""
        return who[name]

    with open(MONITOR, errors="replace") as f:
        for line in f:
            try:
                m = json.loads(line)
            except ValueError:
                continue
            if m.get("type") == "method_call" and m.get("destination") in ("org.bluez", owner):
                if program(m.get("sender", "")):
                    what = f"{m.get('interface')}.{m.get('member')}"
                    path = re.sub(r"dev_[0-9A-F_]{17}", "dev_*", m.get("path", ""))
                    calls[(m.get("sender"), m.get("cookie"))] = f"{who[m['sender']]}: {what}"
                    asked.add(f"{who[m['sender']]}: {what} {path}")
            elif m.get("type") == "error" and "AccessDenied" in line:
                call = calls.get((m.get("destination"), m.get("reply_cookie")))
                if call:
                    refused.append(call)
    return {"asked": sorted(asked), "refused": refused}


def look():
    """Two more facts, yes or no, printed and not judged."""
    repo = "/run/bt4/repo-dir"
    run(["bash", "/run/bt4/flatpak-repo.sh", repo, "wayland"], timeout=600)
    unit = ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--"]
    app = "com.rougeos.test.Sound"
    run(unit + ["sh", "-c", f"flatpak remote-add --user --gpg-import={repo}/key.gpg rouge-test file://{repo}/repo && "
                f"flatpak install --user -y --noninteractive rouge-test {app}"], timeout=600, person=True)
    rc, said = run(unit + ["flatpak", "run", "--command=bash", app, "-c",
                           "pactl list sinks; pactl list sources; pactl list cards"], timeout=90, person=True)
    there = address(1)
    return {"ran": rc == 0, "listed": "bluez_output." in said,
            "look-a": there in said or there.replace(":", "_") in said, "look-b": "device-1" in said}


NONE = "/com/rougeos/test/none"


def probe(path, interface, method, *args):
    rc, out = busctl("call", "org.bluez", path, interface, method, *args, person=True)
    return out.split("\n")[0]


def refusal(said):
    return "Rejected send message" in said or "Access denied" in said


def allowed():
    """Each call that the sound server and mpris-proxy make, as the person: the
    bus passes it on, whatever BlueZ then says."""
    hci, dev = "/org/bluez/hci0", device(0, 1)
    media = transport()[0] or dev + "/fd0"
    calls = [
        ("/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects"),
        (hci, "org.freedesktop.DBus.Properties", "Get", "ss", "org.bluez.Adapter1", "Address"),
        (hci, "org.freedesktop.DBus.Properties", "GetAll", "s", "org.bluez.Adapter1"),
        (hci, "org.bluez.Media1", "RegisterApplication", "oa{sv}", NONE, "0"),
        (hci, "org.bluez.Media1", "RegisterPlayer", "oa{sv}", NONE, "0"),
        (hci, "org.bluez.Media1", "UnregisterPlayer", "o", NONE),
        ("/org/bluez", "org.bluez.ProfileManager1", "RegisterProfile", "osa{sv}", NONE,
         "00000000-0000-0000-0000-00000000abcd", "0"),
        ("/org/bluez", "org.bluez.ProfileManager1", "UnregisterProfile", "o", NONE),
        (hci, "org.bluez.BatteryProviderManager1", "RegisterBatteryProvider", "o", NONE),
        (dev, "org.bluez.Device1", "ConnectProfile", "s", AUDIO_SINK),
        (dev + "/sep1", "org.bluez.MediaEndpoint1", "SetConfiguration", "oa{sv}", NONE, "0"),
        (dev + "/sep1", "org.bluez.MediaEndpoint1", "Reconfigure", "a{sv}", "0"),
        (dev + "/sep1", "org.bluez.MediaEndpoint1", "ClearConfiguration", "o", NONE),
        (media, "org.bluez.MediaTransport1", "Acquire"),
        (media, "org.bluez.MediaTransport1", "Release"),
        (media, "org.freedesktop.DBus.Properties", "Set", "ssv", "org.bluez.MediaTransport1", "Volume", "q", "64"),
        (hci, "org.bluez.GattManager1", "RegisterApplication", "oa{sv}", NONE, "0"),
        (dev + "/service1/char1", "org.bluez.GattCharacteristic1", "ReadValue", "a{sv}", "0"),
        (dev + "/service1/char1", "org.bluez.GattCharacteristic1", "AcquireWrite", "a{sv}", "0"),
        (dev + "/service1/char1", "org.bluez.GattCharacteristic1", "AcquireNotify", "a{sv}", "0"),
        (dev + "/service1/char1/desc1", "org.bluez.GattDescriptor1", "ReadValue", "a{sv}", "0"),
        (dev + "/player0", "org.bluez.MediaPlayer1", "Play"),
        (dev + "/player0", "org.bluez.MediaPlayer1", "Pause"),
        (dev + "/player0", "org.bluez.MediaPlayer1", "Stop"),
        (dev + "/player0", "org.bluez.MediaPlayer1", "Next"),
        (dev + "/player0", "org.bluez.MediaPlayer1", "Previous"),
        (dev + "/player0", "org.bluez.MediaFolder1", "ChangeFolder", "o", NONE),
        (dev + "/player0", "org.bluez.MediaFolder1", "ListItems", "a{sv}", "0"),
        (dev + "/player0/item1", "org.bluez.MediaItem1", "Play"),
    ]
    answers = {f"{c[1]}.{c[2]}": probe(*c) for c in calls}
    return {"count": len(answers), "refused": {k: v[:200] for k, v in answers.items() if refusal(v)}}


def refused():
    """What is the system's, asked by the person: one line each, with what was
    answered."""
    hci, dev, other = "/org/bluez/hci0", device(0, 1), device(0, 2)
    setting = ("org.freedesktop.DBus.Properties", "Set", "ssv", "org.bluez.Adapter1")
    calls = [
        ("agent", "/org/bluez", "org.bluez.AgentManager1", "RegisterAgent", "os", NONE, "NoInputNoOutput"),
        ("default agent", "/org/bluez", "org.bluez.AgentManager1", "RequestDefaultAgent", "o", NONE),
        ("pair", dev, "org.bluez.Device1", "Pair"),
        ("cancel pairing", dev, "org.bluez.Device1", "CancelPairing"),
        ("connect", dev, "org.bluez.Device1", "Connect"),
        ("disconnect a profile", dev, "org.bluez.Device1", "DisconnectProfile", "s", AUDIO_SINK),
        ("disconnect", dev, "org.bluez.Device1", "Disconnect"),
        ("search filter", hci, "org.bluez.Adapter1", "SetDiscoveryFilter", "a{sv}", "0"),
        ("start a search", hci, "org.bluez.Adapter1", "StartDiscovery"),
        ("stop a search", hci, "org.bluez.Adapter1", "StopDiscovery"),
        ("advertise", hci, "org.bluez.LEAdvertisingManager1", "RegisterAdvertisement", "oa{sv}", NONE, "0"),
        ("watch advertisements", hci, "org.bluez.AdvertisementMonitorManager1", "RegisterMonitor", "o", NONE),
        ("can be found", hci, *setting, "Discoverable", "b", "true"),
        ("can be paired", hci, *setting, "Pairable", "b", "true"),
        ("adapter's name", hci, *setting, "Alias", "s", "another name"),
        ("forget a device", hci, "org.bluez.Adapter1", "RemoveDevice", "o", other),
        ("radio", hci, *setting, "Powered", "b", "false"),
    ]
    lines = {}
    for name, *call in calls:
        said = probe(*call)
        lines[name] = [refusal(said), said[:160]]
    return {"calls": lines, "powered": get(hci, "org.bluez.Adapter1", "Powered"),
            "paired": get(dev, "org.bluez.Device1", "Paired")}


if __name__ == "__main__":
    part = {"endpoints": endpoints, "play": play, "number": number, "seen": seen, "allowed": allowed,
            "refused": refused, "look": look}[sys.argv[1]]
    print(json.dumps(part()))
