#!/usr/bin/env python3
"""Guest side of BH1 (task T1537): UPower's battery history and its folders
in the machine area. Runs as root.

The battery is a virtual HID mouse of this script's own, made through
/dev/uhid: the kernel registers a power supply for its battery strength, and
UPower keeps a history for it as for any battery. It has no charge limit;
that part needs a real battery.

    battery-history-guest.py device   be the mouse, at the level /run/bh1-level
                                      holds, until killed
    battery-history-guest.py before   write history, have it saved, kill
                                      UPower, fill its folder
    battery-history-guest.py after    after a restart: what is left
    battery-history-guest.py noarea   with no machine area

Each step prints lines `name=value`.
"""
import glob
import json
import os
import select
import struct
import subprocess
import sys
import time

LEVEL = "/run/bh1-level"
AREA = "/var/lib/rouge/area"
HISTORY = f"{AREA}/services/upower"
STATE = f"{AREA}/services/upower-state"
BUS = ["busctl", "--system", "--json=short"]
NAME = "org.freedesktop.UPower"

# A mouse (three buttons, X, Y) with a battery strength of 0 to 100, report 1.
DESCRIPTOR = bytes.fromhex(
    "05010902a101 8501 0901a100 0509190129031500250195037501 8102 950175058103"
    "0501093009311581257f750895028106 c0"
    "05060920 150026 6400 750895018102 c0".replace(" ", ""))


def device():
    """The HID device: UHID_CREATE2, then answer the kernel's questions for
    the report and send one whenever the level changes."""
    fd = os.open("/dev/uhid", os.O_RDWR)
    create = struct.pack("<I128s64s64sHHIIII", 11, b"BH1 mouse", b"", b"bh1", len(DESCRIPTOR), 3, 0x1234, 0x5678, 0, 0)
    os.write(fd, create + DESCRIPTOR)
    sent = None
    while True:
        level = int(open(LEVEL).read())
        report = bytes([1, 0, 0, 0, level])
        if select.select([fd], [], [], 0.2)[0]:
            event = os.read(fd, 8192)
            kind = struct.unpack_from("<I", event)[0]
            if kind == 9:  # UHID_GET_REPORT
                ident = struct.unpack_from("<I", event, 4)[0]
                os.write(fd, struct.pack("<IIHH", 10, ident, 0, len(report)) + report)
            elif kind == 13:  # UHID_SET_REPORT
                os.write(fd, struct.pack("<IIH", 14, struct.unpack_from("<I", event, 4)[0], 0))
        elif level != sent:
            os.write(fd, struct.pack("<IH", 12, len(report)) + report)
            sent = level


def sh(*cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, timeout=60, **kw)


def until(get, seconds=20):
    end = time.time() + seconds
    while True:
        value = get()
        if value or time.time() > end:
            return value
        time.sleep(0.5)


def prop(path, name):
    r = sh(*BUS, "get-property", NAME, path, f"{NAME}.Device", name)
    return json.loads(r.stdout)["data"] if r.returncode == 0 else None


def mouse():
    r = sh(*BUS, "call", NAME, "/org/freedesktop/UPower", NAME, "EnumerateDevices")
    paths = json.loads(r.stdout)["data"][0] if r.returncode == 0 else []
    return next((p for p in paths if prop(p, "Serial") == "bh1"), None)


def history():
    """The levels of the history, oldest first, as nobody reads them; the
    `unknown` lines UPower adds at its start are left out."""
    path = mouse()
    if not path:
        return []
    r = sh(*BUS, "call", NAME, path, f"{NAME}.Device", "GetHistory", "suu", "charge", "0", "10000",
           user=65534, group=65534, extra_groups=[])
    if r.returncode != 0:
        return []
    # In the order UPower gives them, the oldest first; state 0 is `unknown`.
    return [round(value) for _, value, state in json.loads(r.stdout)["data"][0] if state]


def level(n):
    with open(LEVEL, "w") as f:
        f.write(str(n))
    return bool(until(lambda: history()[-1:] == [n]))


def start(n):
    with open(LEVEL, "w") as f:
        f.write(str(n))
    sh("modprobe", "uhid")
    sh("systemd-run", "--collect", "--unit=bh1-mouse", sys.executable, "-I", os.path.abspath(__file__), "device")
    return bool(until(lambda: history()[-1:] == [n], 40))


def main_pid():
    return sh("systemctl", "show", "-P", "MainPID", "upower.service").stdout.strip()


def saved():
    """Every file of the history folder UPower sees."""
    text = ""
    for path in glob.glob(f"{HISTORY}/history-charge-*"):
        with open(path) as f:
            text += f.read()
    return text


def say(name, value):
    print(f"{name}={value}", flush=True)


def facts():
    say("area", "open" if os.path.ismount(AREA) else "closed")
    say("service", sh("systemctl", "is-active", "upower.service").stdout.strip())
    say("levels", " ".join(map(str, history())))


def in_upower(*cmd):
    """A command in UPower's mount namespace."""
    return sh("nsenter", "-t", main_pid(), "-m", *cmd).returncode


def before():
    say("device", "yes" if start(50) else "no")
    # Under 10% and discharging, UPower saves after 5 s, not 10 minutes.
    say("low", "yes" if level(9) and level(8) else "no")
    say("saved", "yes" if until(lambda: "\t8.000\t" in saved()) else "no")
    say("folders", " ".join(oct(os.stat(p).st_mode & 0o7777)[2:] + ":" + str(os.stat(p).st_uid)
                            for p in (HISTORY, STATE) if os.path.isdir(p)))
    say("state_written", "yes" if in_upower("touch", "/var/lib/upower/state/bh1") == 0 else "no")
    old = main_pid()
    sh("systemctl", "kill", "--signal=KILL", "upower.service")
    say("restarted", "yes" if until(lambda: main_pid() not in ("0", old) and 8 in history(), 40) else "no")
    say("after_kill", " ".join(map(str, history())))
    # A full folder: saves fail, and the battery is still shown.
    pid = main_pid()
    filled = ""
    try:
        with open(f"{HISTORY}/bh1-fill", "wb", buffering=0) as f:
            for _ in range(2048):
                f.write(os.urandom(4096))
                os.fsync(f.fileno())
    except OSError as e:
        filled = str(e.errno)
    say("filled", filled)
    held = saved()
    say("full_shown", "yes" if level(7) and prop(mouse(), "Percentage") == 7 else "no")
    time.sleep(7)
    say("full_saved", "no" if saved() == held else "yes")
    say("full_same_process", "yes" if main_pid() == pid else "no")
    if os.path.exists(f"{HISTORY}/bh1-fill"):
        os.unlink(f"{HISTORY}/bh1-fill")
    os.sync()
    facts()


def after():
    say("device", "yes" if start(60) else "no")
    say("state_kept", "yes" if in_upower("test", "-e", "/var/lib/upower/state/bh1") == 0 else "no")
    facts()


def noarea():
    say("device", "yes" if start(70) else "no")
    say("state_written", "yes" if in_upower("touch", "/var/lib/upower/state/bh1") == 0 else "no")
    say("history_saved", "yes" if level(9) and level(8) and until(
        lambda: in_upower("grep", "-rqs", "8.000", "/var/lib/upower/history") == 0) else "no")
    # UPower's alone: another service may keep its folder in memory there (StateDirectory=).
    say("in_place", " ".join(glob.glob(f"{AREA}/services/upower*")) or "nothing")
    facts()


if __name__ == "__main__":
    {"device": device, "before": before, "after": after, "noarea": noarea}[sys.argv[1]]()
