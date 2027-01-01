#!/usr/bin/env python3
"""G33's guest side (tasks T2150, T2157): what a sign-in reads of a person's.
Run as root in the TEST image. It makes an account, puts a harmless file in
each folder that is not to be read before the person's service manager starts,
starts it, and prints as one line of JSON which of the checks hold, with the
manager's unit folders and the image's generators, which G33 holds to a list."""
import glob
import json
import os
import subprocess
import time

USER, PASSWORD = "noa", "Sign-in-33"
HOME = f"/home/{USER}"
CONFIG, DATA = f"{HOME}/config/xdg/config", f"{HOME}/config/xdg/data"
EXPORTS = f"{HOME}/config/flatpak/exports/share"
RAN = f"{HOME}/files/g33"  # what a file that was read leaves behind
APP_TMP = f"{HOME}/apps/org.rouge.Test.G33/tmp"
SOUND = ["pipewire.service", "pipewire-pulse.service", "wireplumber.service"]


def run(*cmd, env=None, timeout=60):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)
    return p.returncode, (p.stdout + p.stderr).strip()


def person(script, timeout=60):
    """A command of the person's, with their session bus."""
    runtime = f"/run/user/{UID}"
    return run("setpriv", f"--reuid={UID}", f"--regid={GID}", "--init-groups", "env", "-i", "PATH=/usr/bin",
               f"HOME={HOME}", f"XDG_RUNTIME_DIR={runtime}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={runtime}/bus",
               "sh", "-c", script, timeout=timeout)


def put(path, text):
    """A file of the person's, written by them."""
    p = subprocess.run(["setpriv", f"--reuid={UID}", f"--regid={GID}", "--init-groups", "sh", "-c",
                        'mkdir -p "${1%/*}" && cat > "$1"', "sh", path], input=text, text=True)
    assert p.returncode == 0, path


def touch(name):
    return f"/usr/bin/touch {RAN}/{name}"


def service(folder, name, marker):
    put(f"{folder}/dbus-1/services/{name}.service",
        f"[D-BUS Service]\nName={name}\nExec=/bin/sh -c \"echo $XDG_DATA_HOME > {RAN}/{marker}\"\n")


env = dict(os.environ, NEWPASSWORD=PASSWORD, PASSWORD=PASSWORD)
rc, out = run("rouge-accounts", "create", USER, "--size", "1G", env=env, timeout=120)
assert rc == 0, "the account was not made"
rc, out = run("rouge-accounts", "signin", USER, env=env, timeout=120)
assert rc == 0, "the account was not signed in"
UID, GID = run("id", "-u", USER)[1], run("id", "-g", USER)[1]

# Before the person's service manager starts: its start is the sign-in.
put(f"{RAN}/.here", "")
put(f"{APP_TMP}/left", "")
put(f"{CONFIG}/containers/systemd/g33-config.container", "[Container]\nImage=localhost/none\n")
for name, folder in (("config", CONFIG), ("data", DATA), ("exports", EXPORTS)):
    put(f"{folder}/user-tmpfiles.d/g33-{name}.conf", f"f {RAN}/tmpfiles-{name} 0644\n")
service(DATA, "org.rouge.Test.G33Data", "bus-data")
service(EXPORTS, "org.rouge.Test.G33Exports", "bus-exports")
# A name of the image's: the image's file is the one that must be taken.
service(DATA, "org.a11y.Bus", "bus-data-image-name")
service(EXPORTS, "org.a11y.Bus", "bus-exports-image-name")
for daemon in ("pipewire", "pipewire-pulse"):
    put(f"{CONFIG}/pipewire/{daemon}.conf.d/g33.conf",
        f"context.exec = [ {{ path = \"/usr/bin/touch\" args = \"{RAN}/{daemon}\" }} ]\n")
# A part that WirePlumber must have and cannot find: it would not start.
put(f"{CONFIG}/wireplumber/wireplumber.conf.d/g33.conf",
    "wireplumber.components = [ { name = g33-not-there.lua, type = script/lua, provides = custom.g33 } ]\n"
    "wireplumber.profiles = { main = { custom.g33 = required } }\n")
put(f"{DATA}/wireplumber/scripts/monitors/alsa.lua", "this is not Lua\n")

run("systemctl", "start", f"user@{UID}.service", timeout=120)
person("systemctl --user is-system-running --wait", timeout=120)
person("systemctl --user start " + " ".join(SOUND), timeout=60)
# The runtime folder is there only now: the generators read it again here.
put(f"/run/user/{UID}/containers/systemd/g33-runtime.container", "[Container]\nImage=localhost/none\n")
person("systemctl --user daemon-reload")
bus = "busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus"
names = person(f"{bus} ListActivatableNames")[1]
for name in ("org.rouge.Test.G33Exports", "org.a11y.Bus"):
    person(f"busctl --user --expect-reply=no call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus "
           f"StartServiceByName su {name} 0")
for _ in range(100):
    if os.path.exists(f"{RAN}/bus-exports") and person("systemctl --user is-active at-spi-dbus-bus.service")[0] == 0:
        break
    time.sleep(0.2)
time.sleep(3)  # what a sound server runs at its start, and what a wrong rule would run late


def ran(name):
    return os.path.exists(f"{RAN}/{name}")


units = {u: person(f"systemctl --user show -P LoadState {u}")[1] for u in ("g33-config.service", "g33-runtime.service")}
sound = {u: person(f"systemctl --user is-active {u}")[1] for u in SOUND}
answers = "Server Name" in person("timeout 20 pactl info")[1]  # active is not enough: it may never listen
unit_path = person("systemctl --user show -P UnitPath")[1].split()
generators = sorted(f for d in ("/run", "/etc", "/usr/local/lib", "/usr/lib")
                    for kind in ("user-generators", "user-environment-generators")
                    for f in glob.glob(f"{d}/systemd/{kind}/*"))
image_bus_runs = person("systemctl --user is-active at-spi-dbus-bus.service")[0] == 0
journal = run("journalctl", "-b", "-o", "cat", "--no-pager", f"_UID={UID}")[1]
own = person(f"busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager "
             f"SetUserLinger ubb {UID} true false")
lingers = run("loginctl", "show-user", USER, "-P", "Linger")[1]
by_root = run("loginctl", "enable-linger", USER)[0] == 0 and run("loginctl", "show-user", USER, "-P", "Linger")[1] == "yes"
run("loginctl", "disable-linger", USER)
read_exports = ran("bus-exports") and open(f"{RAN}/bus-exports").read().strip() == DATA

checks = {
    "a person's container files make no unit": set(units.values()) == {"not-found"},
    "a person's temporary-file rules are not read": not any(ran(f"tmpfiles-{n}") for n in ("config", "data", "exports")),
    "the image's temporary-file rules still run": not os.path.exists(f"{APP_TMP}/left") and os.path.isdir(f"{HOME}/config/desktop"),
    "the bus reads no service file of the data folder": "org.rouge.Test.G33Data" not in names and not ran("bus-data")
                                                        and not ran("bus-data-image-name"),
    "the bus reads Flatpak's exports, and what it starts has the data folder": "org.rouge.Test.G33Exports" in names and read_exports,
    "the image's service file wins over an export's": not ran("bus-exports-image-name") and image_bus_runs,
    "a person cannot turn lingering on": own[0] != 0 and lingers == "no",
    "root can": by_root,
    "the sound server runs and answers": set(sound.values()) == {"active"} and answers,
    "it reads no settings file of the person's": not ran("pipewire") and not ran("pipewire-pulse")
                                                 and "g33-not-there" not in journal and "Failed to compile" not in journal,
}
said = {"left": sorted(os.listdir(RAN))}
said["units"] = units
said["names"] = names[-900:]
said["linger"] = own[1][-200:]
said["sound"] = sound
print(json.dumps({"checks": checks, "uid": UID, "unit_path": unit_path, "generators": generators, "said": said}))
