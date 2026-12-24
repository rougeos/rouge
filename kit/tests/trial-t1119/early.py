"""T1119's trial, never to land. What a request that is closed at once becomes, with the real front end: an app that asks
and closes N times, after the answer or without waiting for it, and then goes from the bus.
    early.py LOG N"""
import json, os, subprocess, sys, time
import gi
gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

log, number = sys.argv[1], int(sys.argv[2])
DESKTOP, PATH = "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"
CHILD = """
import sys
import gi
gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib
number, waits = int(sys.argv[1]), sys.argv[2] == "after"
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
ask = lambda path, interface, method, arguments, done=None: bus.call("org.freedesktop.portal.Desktop", path, interface, method, arguments, None, 0, 20000, None, done)
left, loop = [number], GLib.MainLoop()
def over(source, result):
    try:
        source.call_finish(result); said["closed"] += 1
    except GLib.Error as error:
        said["errors"][error.message[:90]] = said["errors"].get(error.message[:90], 0) + 1
    left[0] -= 1
    left[0] or loop.quit()
said = {"closed": 0, "errors": {}}
me = bus.get_unique_name()[1:].replace(".", "_")
for i in range(number):
    path = f"/org/freedesktop/portal/desktop/request/{me}/early{i}"
    arguments = GLib.Variant("(sua{sv})", ("", 8, {"handle_token": GLib.Variant("s", f"early{i}")}))
    close = lambda *_, path=path: ask(path, "org.freedesktop.portal.Request", "Close", None, over)
    if waits:
        ask("/org/freedesktop/portal/desktop", "org.freedesktop.portal.Inhibit", "Inhibit", arguments, close)
    else:
        ask("/org/freedesktop/portal/desktop", "org.freedesktop.portal.Inhibit", "Inhibit", arguments)
        close()
GLib.timeout_add(20000, loop.quit)
loop.run()
bus.close_sync(None)
print(said)
"""


def lines():
    return [json.loads(line) for line in open(log)]


for how in ("after", "at once"):
    place = len(lines())
    print(f"\n{number} requests, each closed {'after its answer' if how == 'after' else 'at once, before its answer'}:")
    print("  the app:", subprocess.run([sys.executable, "-c", CHILD, str(number), how], capture_output=True, text=True, timeout=60).stdout.strip())
    time.sleep(2)
    heard = [one for one in lines()[place:] if one.get("way") == "portal"]
    held, ended, early = set(), set(), set()
    for one in heard:
        if one["what"] == "hold":
            held.add(one["id"])
            one["id"] in ended and early.add(one["id"])
        else:
            ended.add(one["id"])
    left = [one for one in held if one not in ended or one in early]
    print(f"  the backend: {len(held)} asked, {len(ended)} closed, {len(early)} of them closed before they were asked, {len(held - ended)} never closed.")
    print(f"  the app has gone, and a backend that only follows the front end still holds {len(left)}.")
