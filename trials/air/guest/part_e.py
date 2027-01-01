"""E. Settings against what the system says: battery, Wi-Fi, Bluetooth, sound outputs, the
environments. Nothing is joined, paired, played or changed. No name of a network or a device is
printed."""
import glob
import json
import os
import re
import time

import environments as envs
from front import run as command
from report import check, fact, say, skip
from session import App, until

APP = "com.rougeos.Settings"


def read(path):
    try:
        with open(path) as f:
            return f.read().strip()
    except OSError:
        return None


def to_page(app, wanted):
    """Presses each area of the sidebar until the page that holds WANTED is there."""
    if any(i.startswith(wanted) for i in app.ids()):
        return True
    for area in [i for i in app.ids() if i.startswith("settings-area-")]:
        app.press(area, seconds=5)
        if until(lambda: any(i.startswith(wanted) for i in app.ids()), 2):
            time.sleep(1.5)
            return True
    return False


def under(app, ident):
    """Every word below the node IDENT."""
    node = app.ids().get(ident)
    out = []

    def walk(n):
        for k in ("label", "value"):
            if isinstance(n.get(k), str) and n[k]:
                out.append(n[k])
        for c in n.get("children") or []:
            walk(c)
    if node:
        walk(node)
    return out


def battery(box, app):
    cells = [p for p in glob.glob("/sys/class/power_supply/*") if read(f"{p}/type") == "Battery" and read(f"{p}/scope") != "Device"]
    if not cells:
        skip("E.battery: the page agrees with the system", "this computer has no battery")
        return
    charge = int(read(f"{cells[0]}/capacity") or -1)
    if not check("E.battery: Settings has the battery's rows", to_page(app, "settings-battery")):
        box.desk.shot("E-no-battery")
        return
    words = " ".join(x for i in app.ids() if i.startswith("settings-battery") for x in under(app, i)) + " " + " ".join(app.texts())
    shown = [int(x) for x in re.findall(r"(\d+)\s*%", words)]
    if not check("E.battery: the charge shown is the system's, within 3 points", any(abs(x - charge) <= 3 for x in shown),
                 {"system": charge, "shown": shown[:6], "status": read(f"{cells[0]}/status")}):
        box.desk.shot("E-battery")
    fact("E.battery: rows", {i: under(app, i)[:4] for i in app.ids() if i.startswith("settings-battery")})


def wifi(box, app):
    radios = [p.split("/")[-2] for p in glob.glob("/sys/class/net/*/wireless")]
    if not radios:
        skip("E.wifi: the page agrees with the system", "this computer has no Wi-Fi device")
        return
    if not check("E.wifi: Settings has the Wi-Fi page", to_page(app, "settings-wifi")):
        box.desk.shot("E-no-wifi")
        return
    time.sleep(3)
    ids = app.ids()
    has = lambda row: any(i == row or i.startswith(row + "-") for i in ids)
    up = any(read(f"/sys/class/net/{r}/operstate") == "up" for r in radios)
    if not check("E.wifi: the page says connected exactly where the system is", has("settings-wifi-connected") == up,
                 {"system connected": up, "rows": sorted(i for i in ids if i.startswith("settings-wifi") and not re.search(r"\d$", i))}):
        box.desk.shot("E-wifi")
    fact("E.wifi: nearby networks listed", len({m.group(1) for i in app.ids() if (m := re.match(r"settings-wifi-network-(\d+)(-|$)", i))}))


def bluetooth(box, app):
    if not glob.glob("/sys/class/bluetooth/hci*"):
        skip("E.bluetooth: the page agrees with the system", "this computer has no Bluetooth adapter")
        return
    if not check("E.bluetooth: Settings has the Bluetooth page", to_page(app, "settings-bluetooth")):
        box.desk.shot("E-no-bluetooth")
        return
    time.sleep(3)
    ids = app.ids()
    said = command("busctl", "get-property", "org.bluez", "/org/bluez/hci0", "org.bluez.Adapter1", "Powered").stdout.strip()
    switch = ids.get("settings-bluetooth-power") or {}
    on = any(s in (switch.get("states") or []) for s in ("checked", "toggled", "on", "pressed"))
    if not check("E.bluetooth: the switch stands as the adapter does", said in ("b true", "b false") and on == (said == "b true"),
                 {"system": said, "switch states": switch.get("states")}):
        box.desk.shot("E-bluetooth")
    paired = 0
    tree = command("busctl", "tree", "--list", "org.bluez").stdout.split()
    for path in (p for p in tree if re.search(r"/dev_[0-9A-F_]+$", p)):
        paired += command("busctl", "get-property", "org.bluez", path, "org.bluez.Device1", "Paired").stdout.strip() == "b true"
    listed = len({m.group(1) for i in ids if (m := re.match(r"settings-bluetooth-device-(\d+)(-|$)", i))})
    check("E.bluetooth: as many paired devices as the system has", listed == paired, {"system": paired, "listed": listed})


def sinks(person):
    """The system's outputs, {node name: the name a person reads}, and which is the current one."""
    rc, out = person.in_manager("pw-dump")
    try:
        got = json.loads(out)
    except ValueError:
        return None, None
    outputs, current = {}, None
    for o in got:
        props = (o.get("info") or {}).get("props") or {}
        if props.get("media.class") == "Audio/Sink":
            outputs[props.get("node.name")] = props.get("node.description") or props.get("node.nick") or props.get("node.name")
        if (o.get("props") or {}).get("metadata.name") == "default":
            for entry in o.get("metadata") or []:
                if entry.get("key") == "default.audio.sink":
                    current = (entry.get("value") or {}).get("name")
    return outputs, current


def sound(box, app):
    outputs, current = sinks(box.person)
    if outputs is None:
        skip("E.sound: the page names the current output", "pw-dump gave nothing")
        return
    if not outputs:
        skip("E.sound: the page names the current output", "this computer has no sound output")
        return
    if current not in outputs:
        skip("E.sound: the page names the current output", "the system names no current output")
        return
    screens = [p.split("/")[-2] for p in glob.glob("/sys/class/drm/card*-*/status") if read(p) == "connected"]
    if not check("E.sound: Settings has the Sound page", to_page(app, "settings-sound")):
        box.desk.shot("E-no-sound")
        return
    time.sleep(2)
    words = " ".join(x for i in app.ids() if i.startswith(("settings-sound", "settings-output")) for x in under(app, i))
    words += " " + " ".join(app.texts())
    if not check("E.sound: the page names the system's current output", outputs[current] in words, {"screens connected": len(screens)}):
        box.desk.shot("E-sound")
    fact("E.sound: other outputs of the system, not on the page until T2899", len(outputs) - 1)


def environment(box, app):
    ids = envs.records(box.person)
    if not ids:
        skip("E.environments: listed as the account has them (T2726)", "no environment: part b makes one")
        return
    if not check("E.environments: Settings has the Environments page", to_page(app, "settings-environments")):
        box.desk.shot("E-no-environments")
        return
    listed = [i for i in ids if f"settings-environments-{i}" in app.ids()]
    check("E.environments: each environment of the account is listed", listed == ids, {"account": len(ids), "listed": len(listed)})
    if listed:
        app.press(f"settings-environments-{listed[0]}")
        time.sleep(3)
        seen = sorted(i for i in app.ids() if "-apps" in i)
        check("E.environments: its page has the section of linked editors (T2726)", seen, seen)
        app.press("settings-back")
        back = until(lambda: f"settings-environments-{listed[0]}" in app.ids() and not any("-apps" in i for i in app.ids()), 8, 0.5)
        if not check("E.back: T3013, one press on Back goes back to the list", back):
            box.desk.shot("E-back")
    skip("E.environments: an editor is linked and runs there", "it needs a large download; not in this batch")


def run(box):
    app = App(box.desk, APP, "settings")
    try:
        if not check("E.settings: opens", app.start() is not None):
            return
        time.sleep(2)
        for name, fn in (("E.battery", battery), ("E.wifi", wifi), ("E.bluetooth", bluetooth), ("E.sound", sound), ("E.environments", environment)):
            box.step(name, lambda: fn(box, app))
    finally:
        app.quit_hard()
