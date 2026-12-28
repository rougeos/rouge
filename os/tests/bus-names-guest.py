#!/usr/bin/env python3
"""The names that programs of the image own on a session's bus, and whether an
app with such a name for its id would own it too (os/docs/flatpak-ceiling.md,
"The app's own names"). Runs as the signed-in person, in the session.

Our Flatpak knows a name of the image's by its service file, or by the list in
its patch 0003 (ceiling_reserved_names). A program that owns a name with neither
is what this finds. An id kept for the image's own apps needs neither.

Prints JSON: "owned" (each name and its program), "free" (those an app would
own, of these and of LATER: none is expected) and "control" (an id of nobody's,
which its app owns).
"""
import ctypes
import json
import os
import subprocess
import sys

glib, flatpak = ctypes.CDLL("libglib-2.0.so.0"), ctypes.CDLL("libflatpak.so.0")
glib.g_key_file_new.restype = glib.g_key_file_to_data.restype = ctypes.c_void_p
glib.g_key_file_load_from_data.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_size_t, ctypes.c_int, ctypes.c_void_p]
glib.g_key_file_to_data.argtypes = [ctypes.c_void_p] * 3
flatpak.flatpak_get_permissions_with.argtypes = [ctypes.c_char_p] + [ctypes.c_void_p] * 5
# The desktop will answer these; nothing in the image owns them yet.
LATER = ["org.freedesktop.Notifications", "org.freedesktop.secrets"]


def app_owns(name):
    """Whether an app with this id owns the name here: it asks, and is not refused."""
    asks, refused = glib.g_key_file_new(), ctypes.c_void_p()
    text = f"[Application]\nname={name}\n\n[Session Bus Policy]\n{name}=own\n".encode()
    if not glib.g_key_file_load_from_data(asks, text, len(text), 0, None) or \
            not flatpak.flatpak_get_permissions_with(name.encode(), asks, None, None, ctypes.byref(refused), None):
        sys.exit(f"Flatpak gave no answer for {name}")
    said = ctypes.string_at(glib.g_key_file_to_data(refused, None, None)).decode()
    return f"{name}=own" not in said.splitlines()


def read(path, link=False):
    try:
        return os.readlink(path) if link else open(path).read()
    except OSError as e:
        return f"not read: {e.strerror}"


with open("/usr/share/rouge/flatpak/reserved-ids") as f:
    kept = [n for n in f.read().split("\n")[1:] if n and not n.startswith("#")]
owned = {}
for entry in json.loads(subprocess.run(["busctl", "--user", "--json=short", "list"], check=True, capture_output=True, text=True).stdout):
    name, pid = entry["name"], entry.get("pid")
    if name.startswith(":") or not pid or any(name == k or name.startswith(k + ".") for k in kept):
        continue
    if "/app-flatpak-" not in read(f"/proc/{pid}/cgroup"):
        owned[name] = read(f"/proc/{pid}/exe", link=True)
print(json.dumps({"owned": owned, "free": sorted(n for n in {*owned, *LATER} if app_owns(n)), "control": app_owns("org.example.Nobody")}))
