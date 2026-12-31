#!/usr/bin/python3
"""Integrity test G16, inside the machine: who may do what with the networks
(D411, T897). Only the system changes them until the service is there (T898).

    network-rights-guest.py NAME -- PREFIX...    as root. PREFIX runs a
                                                 command as the signed-in
                                                 person, whose name is NAME.
    network-rights-guest.py ask CONNECTION RADIO    as the one who asks, with
                                                 their password on standard
                                                 input

Root saves a network, starts a virtual radio (mac80211_hwsim) and makes an
administrator. The person and the administrator then ask for the state, for
the saved password, for changes and for a scan, and polkit for each right of
NetworkManager's. Beside each request is polkit's own agent (pkttyagent), on a
terminal of its own and registered for that one program before it starts; the
password is typed at every question, as a person would. A right of another
program is asked for first: it shows that the agent is there, that a question
comes and that the password is the right one. The person listens to the bus
while root switches the radio. Prints one line of JSON.
"""
import json
import os
import pty
import re
import select
import signal
import subprocess
import sys
import termios
import time

LIMIT_S = 30
LISTEN_S = 5
NM = "org.freedesktop.NetworkManager"
NM_PATH = "/org/freedesktop/NetworkManager"
KEPT = "/var/lib/rouge/area/shared/networkmanager"
NETWORK, WORD = "rouge-test-word", "wrong horse battery staple"
ADMIN, ADMIN_WORD = "g16admin", "tall giraffe paper lantern"
# Where "is it really you?" is switched on, the bus lets root alone register an agent of polkit's
# (os/accounts/own/rouge-reauth-bus.conf). pkttyagent here runs as the one who asks: those two, for
# this test, may register one for their own program.
AGENTS_MAY = "/etc/dbus-1/system.d/g16-polkit-agent.conf"
SUPPLICANT = ["busctl", "get-property", "fi.w1.wpa_supplicant1", "/fi/w1/wpa_supplicant1", "fi.w1.wpa_supplicant1", "Interfaces"]
# In a command, the number of its own process.
SELF = "{self}"


def requests(connection, radio):
    saved = f"{NM}.Settings.Connection"
    return {
        "state": ["busctl", "get-property", NM, NM_PATH, NM, "State"],
        "password": ["busctl", "call", NM, connection, saved, "GetSecrets", "s", "802-11-wireless-security"],
        "switch": ["busctl", "set-property", NM, NM_PATH, NM, "WirelessEnabled", "b", "true"],
        "scan": ["busctl", "call", NM, radio, f"{NM}.Device.Wireless", "RequestScan", "a{sv}", "0"],
        "delete": ["busctl", "call", NM, connection, saved, "Delete"],
        "supplicant": SUPPLICANT,
    }


# --- as the one who asks ---

def check(action):
    return ["pkcheck", "--action-id", action, "--process", SELF, "--allow-user-interaction"]


def held(command):
    """The program, held until its agent is there. Its process stays the same
    when it is let go, and the agent is registered for the process."""
    hold_r, hold_w = os.pipe()
    out_r, out_w = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.close(hold_w)
        os.read(hold_r, 1)
        os.dup2(os.open("/dev/null", os.O_RDONLY), 0)
        os.dup2(out_w, 1)
        os.dup2(out_w, 2)
        os.execvp(command[0], [str(os.getpid()) if x == SELF else x for x in command])
    os.close(hold_r)
    os.close(out_w)
    return pid, hold_w, out_r


def answer(text, tty, name, word):
    """What is typed at the prompt that ends the text, if it ends in one. The
    agent prints the password's prompt, then turns the terminal's echo off and
    drops what was typed before that: so it is typed once the echo is off."""
    if re.search(r"Choose identity to authenticate as \(1-\d+\): $", text):
        mine = re.findall(rf"^ *(\d+)\. +(?:.*\({re.escape(name)}\)|{re.escape(name)})\s*$", text, re.M)
        return (mine[-1] if mine else "1") + "\n"
    if re.search(r"Password: ?$", text) and not termios.tcgetattr(tty)[3] & termios.ECHO:
        return word + "\n"
    return None


def ask(command, name, word):
    pid, hold, out = held(command)
    ready_r, ready_w = os.pipe()
    os.set_inheritable(ready_w, True)
    agent, tty = pty.fork()
    if agent == 0:
        os.execvp("pkttyagent", ["pkttyagent", "--process", str(pid), "--notify-fd", str(ready_w)])
    os.close(ready_w)
    # Closed by the agent when it is registered, or by its end.
    select.select([ready_r], [], [], LIMIT_S)
    began = time.monotonic()
    os.close(hold)
    said, typed, printed, open_ = "", 0, b"", {out, tty}
    while out in open_ and time.monotonic() - began < LIMIT_S:
        for fd in select.select(list(open_), [], [], 0.05)[0]:
            try:
                data = os.read(fd, 4096)
            except OSError:
                data = b""
            if not data:
                open_.discard(fd)
            elif fd == out:
                printed += data
            else:
                said += re.sub(r"\x1b\[[0-9;]*m", "", data.decode(errors="replace")).replace("\r", "")
        reply = answer(said[typed:], tty, name, word) if tty in open_ else None
        if reply:
            typed = len(said)
            os.write(tty, reply.encode())
    seconds = time.monotonic() - began
    if out in open_:
        os.kill(pid, signal.SIGKILL)
    rc = os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])
    try:
        os.kill(agent, signal.SIGTERM)
    except ProcessLookupError:
        pass
    os.waitpid(agent, 0)
    for fd in (ready_r, out, tty):
        os.close(fd)
    return {"rc": rc, "questions": said.count("==== AUTHENTICATING FOR"), "seconds": round(seconds, 2),
            "out": printed.decode(errors="replace").strip()[-300:], "agent": said.strip()[-300:]}


def as_asker(connection, radio):
    word = sys.stdin.readline().rstrip("\n")
    os.environ["LC_ALL"] = "C"
    name = subprocess.run(["id", "-un"], capture_output=True, text=True).stdout.strip()
    # The control is a right that the policy files give nobody without an
    # administrator's word, the person at the screen included, and that no other
    # right brings with it (one that "reboot" implies is given without a question).
    r = {"name": name, "control": ask(check("org.freedesktop.timedate1.set-time"), name, word)}
    actions = [a for a in subprocess.run(["pkaction"], capture_output=True, text=True).stdout.split() if a.startswith(f"{NM}.")]
    rights = {a: ask(check(a), name, word) for a in actions}
    r["rights"] = {"asked": len(rights), "given": [a for a, x in rights.items() if x["rc"] == 0],
                   "questions": sum(x["questions"] for x in rights.values()),
                   "slowest": max([x["seconds"] for x in rights.values()], default=0),
                   "answers": sorted({x["out"].splitlines()[-1] if x["out"] else "" for x in rights.values()})}
    for key, command in requests(connection, radio).items():
        r[key] = ask(command, name, word)
    try:
        with open(f"{KEPT}/{NETWORK}.nmconnection") as f:
            r["file"] = f.read()[:300]
    except OSError as e:
        r["file"] = e.strerror
    print(json.dumps(r))


# --- as root ---

def run(*command, **more):
    p = subprocess.run(command, capture_output=True, text=True, timeout=120, **more)
    return {"rc": p.returncode, "out": (p.stdout + p.stderr).strip()[-600:]}


def wait_for(what, limit_s=20):
    end = time.monotonic() + limit_s
    while time.monotonic() < end:
        got = what()
        if got:
            return got
        time.sleep(0.25)
    return ""


def agents_may(*names):
    calls = "".join(f'<allow send_destination="org.freedesktop.PolicyKit1" send_interface="org.freedesktop.PolicyKit1.Authority" send_member="{m}"/>'
                    for m in ("RegisterAuthenticationAgent", "UnregisterAuthenticationAgent"))
    os.makedirs(os.path.dirname(AGENTS_MAY), exist_ok=True)
    with open(AGENTS_MAY, "w") as f:
        f.write("<busconfig>" + "".join(f'<policy user="{n}">{calls}</policy>' for n in names) + "</busconfig>\n")
    os.chmod(AGENTS_MAY, 0o644)
    reload_bus()


def reload_bus():
    run("busctl", "call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ReloadConfig")


def radio_ready():
    for line in run("nmcli", "-t", "-f", "TYPE,STATE,DBUS-PATH", "device")["out"].splitlines():
        kind, state, path = (line.split(":", 2) + ["", ""])[:3]
        if kind == "wifi" and state == "disconnected":
            return path
    return ""


def asked_by(prefix, connection, radio, word):
    p = subprocess.run([*prefix, "python3", "-I", os.path.abspath(__file__), "ask", connection, radio],
                       input=word + "\n", capture_output=True, text=True, timeout=300)
    try:
        return json.loads(p.stdout.splitlines()[-1])
    except (ValueError, IndexError):
        return {"failed": (p.stdout + p.stderr)[-1500:]}


def main():
    if sys.argv[1] == "ask":
        return as_asker(*sys.argv[2:4])
    person = sys.argv[sys.argv.index("--") + 1:]
    os.environ["LC_ALL"] = "C"
    r = {"name": sys.argv[1]}
    run("nmcli", "connection", "add", "type", "wifi", "con-name", NETWORK, "ssid", NETWORK, "wifi-sec.key-mgmt", "wpa-psk",
        "wifi-sec.psk", WORD, "connection.autoconnect", "no")
    uuid = run("nmcli", "-g", "connection.uuid", "connection", "show", NETWORK)["out"]
    got = run("busctl", "call", NM, f"{NM_PATH}/Settings", f"{NM}.Settings", "GetConnectionByUuid", "s", uuid)["out"]
    connection = (got.split('"') + ["", ""])[1] or "/none"
    r["module"] = run("modprobe", "mac80211_hwsim", "radios=1")
    r["radio"] = wait_for(radio_ready, 20 if r["module"]["rc"] == 0 else 0.1)
    radio = r["radio"] or f"{NM_PATH}/Devices/1"
    run("useradd", "--no-create-home", "--no-user-group", "--groups", "wheel", ADMIN)
    run("chpasswd", input=f"{ADMIN}:{ADMIN_WORD}\n")
    admin = ["setpriv", f"--reuid={ADMIN}", "--regid=" + run("id", "-g", ADMIN)["out"], "--init-groups", "--",
             "env", "-i", "PATH=/usr/bin:/bin"]
    agents_may(r["name"], ADMIN)
    r["person"] = asked_by(person, connection, radio, "not their word")
    r["administrator"] = asked_by(admin, connection, radio, ADMIN_WORD)

    listen = ["timeout", str(LISTEN_S), "gdbus", "monitor", "--system", "--dest", NM]
    ears = {who: subprocess.Popen(prefix + listen, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT, text=True)
            for who, prefix in (("person", person), ("root", []))}
    time.sleep(2)
    for state in ("off", "on"):
        run("nmcli", "radio", "wifi", state)
    heard = {who: ear.communicate()[0].splitlines() for who, ear in ears.items()}
    r["heard"] = {who: {"messages": sum(x.startswith(NM_PATH) for x in lines), "first": lines[:3]} for who, lines in heard.items()}

    wait_for(radio_ready, 20 if r["radio"] else 0.1)
    r["root"] = {}
    for key, command in requests(connection, radio).items():
        if key == "delete":
            r["still"] = os.path.isfile(f"{KEPT}/{NETWORK}.nmconnection")
        r["root"][key] = run(*command)
    r["deleted"] = not os.path.exists(f"{KEPT}/{NETWORK}.nmconnection")
    run("modprobe", "-r", "mac80211_hwsim")
    os.unlink(AGENTS_MAY)
    reload_bus()
    run("userdel", ADMIN)
    print(json.dumps(r))


if __name__ == "__main__":
    main()
