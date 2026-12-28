#!/usr/bin/env python3
"""Integrity G32 (task T2057): what the portal's front end set for a connection that it made for an app
stands, and nothing widens it later (os/files/sound/50-rouge-portal.conf and its script).

Run as root in the TEST image, beside a signed-in person's sound servers, which it starts again:

    portal-connection-guest.py USER       prints one line of JSON: the checks, and what was seen

The image's front end offers no screen and no camera to an app yet, so its connections are stood in for:
two of pw-cli's, held open on a socket of this test's whose connections the server calls the portal's,
with the front end's own words on them and then the rights that it sets (xdg-desktop-portal 1.22.2,
screen-cast.c and camera.c). They are not in a sandbox: what is judged is the connection and its words.
What each one's program knows of is asked of that program. The sources are made up and give no picture.
"""
import json
import os
import pwd
import re
import shutil
import subprocess
import sys
import time

APP = "com.rougeos.test.G32"
RULE = ("/usr/share/wireplumber/wireplumber.conf.d/50-rouge-portal.conf",
        "/usr/share/wireplumber/scripts/client/rouge-portal-connections.lua")
SERVERS = ("pipewire.service", "pipewire-pulse.service", "wireplumber.service")
R, RWX = 0o400, 0o700
WORK = "/run/g32"
SETTINGS = f"{WORK}/pipewire"  # the image's settings for the server, with one file more
me = pwd.getpwnam(sys.argv[1])
RUN = f"/run/user/{me.pw_uid}"
AS = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
      f"HOME={me.pw_dir}", f"XDG_RUNTIME_DIR={RUN}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN}/bus"]
checks, seen = {}, {}


def own(*cmd):
    p = subprocess.run(AS + list(cmd), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=30)
    return (p.stdout + p.stderr).strip()


def server(*cmd):
    return own("pw-cli", "-r", f"{RUN}/pipewire-0-manager", "--", *cmd)


def until(what, seconds):
    end = time.monotonic() + seconds
    while not (got := what()) and time.monotonic() < end:
        time.sleep(0.1)
    return got


def servers_again():
    own("systemctl", "--user", "stop", *SERVERS)
    own("systemctl", "--user", "reset-failed", *SERVERS)
    own("systemctl", "--user", "start", *SERVERS)


def objects(text):
    """pw-cli's list as {id: (type, name)}."""
    found = {}
    for part in re.split(r"(?=\bid \d+, type )", text)[1:]:
        head = re.match(r"id (\d+), type PipeWire:Interface:(\w+)", part)
        name = re.search(r'\b(?:node|factory|core)\.name = "([^"]*)"', part)
        found[int(head[1])] = (head[2], name[1] if name else "")
    return found


def number(kind, name):
    return next((i for i, o in objects(server("ls", kind)).items() if o == (kind, name)), None)


def source(name, **words):
    more = " ".join(f"{k}={v}" for k, v in words.items())
    server("create-node", "spa-node-factory", f"{{ factory.name=support.node.driver node.name={name} "
           f"media.class=Video/Source object.linger=true {more} }}")
    return until(lambda: number("Node", name), 5)


class Connection:
    """One that the front end would have made, for a picture (roles "") or for the cameras."""

    def __init__(self, name, roles):
        self.out, self.asked = f"{WORK}/{name}.out", 0
        # The image's settings for a client, and the front end's words on the connection.
        words = f"{WORK}/{name}/pipewire/client.conf.d/90-g32.conf"
        os.makedirs(os.path.dirname(words), exist_ok=True)
        with open(words, "w") as f:
            f.write(f'context.properties = {{ pipewire.access.portal.app_id = "{APP}" '
                    f'pipewire.access.portal.media_roles = "{roles}" }}\n')
        with open(self.out, "w") as f:
            self.p = subprocess.Popen(AS + [f"XDG_CONFIG_HOME={WORK}/{name}", "pw-cli", "-r", f"{RUN}/pipewire-0-g32"],
                                      stdin=subprocess.PIPE, stdout=f, stderr=subprocess.STDOUT)
        self.id = until(lambda: next((i for i, text in clients() if f'pipewire.sec.pid = "{self.p.pid}"' in text), None), 5)

    def front_end(self, *nodes):
        """The rights that the front end sets, and none for all else."""
        for thing, right in ((0, RWX), (number("Factory", "client-node"), R), *((n, RWX) for n in nodes), (-1, 0)):
            server("permissions", str(self.id), str(thing), str(right))

    def told(self):
        """What its program knows of: its own list, between two words that pw-cli says it does not know."""
        self.asked += 1
        words = f"g32-from-{self.asked}", f"g32-to-{self.asked}"
        try:
            self.p.stdin.write(f"{words[0]}\nls\n{words[1]}\n".encode())
            self.p.stdin.flush()
        except BrokenPipeError:
            return [f"its program ended ({self.p.wait()})"]

        def answer():
            with open(self.out) as f:
                text = f.read()
            return text.split(words[0], 1)[1].split(words[1], 1)[0] if words[1] in text else None
        text = until(answer, 5)
        # The core is every connection's.
        return ["no answer"] if text is None else sorted({name or kind for kind, name in objects(text).values() if kind != "Core"})

    def end(self):
        self.p.kill()
        self.p.wait()


def clients():
    return [(int(re.match(r"id (\d+)", part)[1]), part)
            for part in re.split(r"(?=\bid \d+, type )", server("ls", "Client"))[1:]]


def rule_said():
    """How often the session manager that runs now said that it left such a connection as it is."""
    pid = own("systemctl", "--user", "show", "-P", "MainPID", "wireplumber.service")
    p = subprocess.run(["journalctl", f"_PID={pid}", "-b", "-o", "cat", "--no-pager"], capture_output=True, text=True)
    return p.stdout.count("kept to its own")


def camera(word):
    own("gdbus", "call", "--session", "--dest", "org.freedesktop.impl.portal.PermissionStore",
        "--object-path", "/org/freedesktop/impl/portal/PermissionStore",
        "--method", "org.freedesktop.impl.portal.PermissionStore.SetPermission",
        "devices", "true", "camera", APP, f"['{word}']")


def judge():
    checks["the rule's two files are root's"] = all(
        os.path.isfile(f) and os.stat(f).st_uid == 0 and os.stat(f).st_mode & 0o777 == 0o644 for f in RULE)
    one = source("g32-one")
    cam = source("g32-camera", **{"media.role": "Camera"})
    picture, cameras = Connection("picture", ""), Connection("cameras", "Camera")
    try:
        words = server("info", str(picture.id)) + server("info", str(cameras.id))
        checks["the two connections have the front end's words"] = (
            None not in (one, cam) and words.count('pipewire.access = "portal"') == 2
            and words.count(f'pipewire.access.portal.app_id = "{APP}"') == 2 and 'media_roles = "Camera"' in words)
        checks["the session manager runs with the rule"] = bool(until(lambda: rule_said() >= 2, 5))
        picture.front_end(one)
        cameras.front_end()
        lists = seen["what each was told of"] = {}

        def look(when):
            lists[when] = (picture.told(), cameras.told())
            return lists[when]
        given = ["client-node", "g32-one"]
        until(lambda: picture.told() == given and cameras.told() == given[:1], 5)
        checks["each is told of what it was given"] = look("at first") == (given, given[:1])
        two = source("g32-two")
        time.sleep(1)
        checks["a second source changes neither"] = two is not None and look("a second source") == (given, given[:1])
        own("systemctl", "--user", "restart", "wireplumber.service")
        again = bool(until(lambda: rule_said() >= 2, 10))
        time.sleep(1)
        checks["the session manager started again changes neither"] = look("started again") == (given, given[:1]) and again
        camera("yes")
        until(lambda: "g32-camera" in cameras.told(), 5)
        time.sleep(0.5)
        checks["the person's yes gives the cameras to theirs alone"] = (
            look("yes") == (given, ["client-node", "g32-camera"]))
        camera("no")
        until(lambda: "g32-camera" not in cameras.told(), 5)
        checks["and their no takes them back"] = look("no") == (given, given[:1])
    finally:
        picture.end()
        cameras.end()


def main():
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    # The server reads no settings file of the person's (T2157): it gets a copy of the image's folder, named by a
    # drop-in for its unit that is gone with this test.
    shutil.rmtree(SETTINGS, ignore_errors=True)
    shutil.copytree("/usr/share/pipewire", SETTINGS)
    os.makedirs(f"{SETTINGS}/pipewire.conf.d", exist_ok=True)
    # A socket more, whose connections the server calls the portal's. The others as the image has them.
    with open(f"{SETTINGS}/pipewire.conf.d/90-g32.conf", "w") as f:
        f.write('module.protocol-native.args = { sockets = [ { name = "pipewire-0" } { name = "pipewire-0-manager" } '
                '{ name = "pipewire-0-g32" } ] }\n'
                'module.access.args = { access.socket = { pipewire-0 = "default" pipewire-0-manager = "unrestricted" '
                'pipewire-0-g32 = "portal" } }\n')
    dropin = f"{RUN}/systemd/user/pipewire.service.d/90-g32.conf"
    own("mkdir", "-p", os.path.dirname(dropin))
    with open(dropin, "w") as f:
        f.write(f"[Service]\nEnvironment=PIPEWIRE_CONFIG_DIR={SETTINGS}\n")
    own("systemctl", "--user", "daemon-reload")
    try:
        own("systemctl", "--user", "set-environment", "WIREPLUMBER_DEBUG=2,s-client:3")
        servers_again()
        until(lambda: number("Factory", "client-node") and any('"WirePlumber"' in t for _, t in clients()), 10)
        judge()
    except Exception as e:  # noqa: BLE001
        checks["harness"] = False
        seen["failed"] = f"{type(e).__name__}: {e}"
    finally:
        os.unlink(dropin)
        own("systemctl", "--user", "daemon-reload")
        own("systemctl", "--user", "unset-environment", "WIREPLUMBER_DEBUG")
        own("gdbus", "call", "--session", "--dest", "org.freedesktop.impl.portal.PermissionStore",
            "--object-path", "/org/freedesktop/impl/portal/PermissionStore",
            "--method", "org.freedesktop.impl.portal.PermissionStore.DeletePermission", "devices", "camera", APP)
        servers_again()
        up = own("systemctl", "--user", "is-active", *SERVERS).split()
        checks["the sound servers run as the image has them again"] = (
            up == ["active"] * 3 and not os.path.exists(f"{RUN}/pipewire-0-g32"))
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    main()
