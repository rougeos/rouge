#!/usr/bin/env python3
"""rouge-power (T601, com.rougeos.Power), inside the test machine; run by
integrity.py's G17.

    power-guest.py USER

As root, while USER's graphical session is active (with rouge-compositor
running). Prints one line of JSON: {"checks": {name: bool}, "seen": {...}}.

Checks on the booted image what the BuildStream sandbox cannot run:
1. rouge-power is started by rouge-compositor from
   /usr/share/rouge/shell.d/rouge-power.shell and stays up with no backlight.
2. Its Varlink socket is 0600 inside a 0700 folder owned by USER.
3. USER (unsandboxed, inside their user manager) gets a valid GetState reply.
4. Another account (nobody) is refused by permissions and root (bypassing
   filesystem mode) is refused by rouge-peer with com.rougeos.Power.NotAllowed.
5. A spoofed login1 PropertiesChanged signal from another system-bus connection
   changes nothing.
6. A second start of rouge-power as USER exits non-zero on its own without
   touching the running socket or PID.
"""
import json
import os
import pwd
import re
import socket
import stat
import subprocess
import sys
import time
import traceback

USER = pwd.getpwnam(sys.argv[1])
SHELL_FILE = "/usr/share/rouge/shell.d/rouge-power.shell"
BIN = "/usr/libexec/rouge-power/rouge-power"
COMP = "/usr/libexec/rouge-compositor"
RUN_DIR = f"/run/user/{USER.pw_uid}"
SOCK_DIR = f"{RUN_DIR}/rouge-power"
SOCK = f"{SOCK_DIR}/power"
AS_USER = [
    "setpriv", f"--reuid={USER.pw_uid}", f"--regid={USER.pw_gid}", "--init-groups", "--",
    "env", "-i", "PATH=/usr/bin:/bin", f"HOME={USER.pw_dir}",
    f"XDG_RUNTIME_DIR={RUN_DIR}",
    f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN_DIR}/bus",
]
THEIRS = [*AS_USER, "systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--"]
NOBODY = ["setpriv", "--reuid=65534", "--regid=65534", "--clear-groups", "--"]
CHECKS, SEEN = {}, {}
STATE = {"pid": None, "sock_ino": None, "baseline": None}

VARLINK_HELPER = r"""
import socket, sys
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.settimeout(5.0)
try:
    s.connect(sys.argv[1])
except PermissionError as e:
    print("EACCES:" + str(e))
    sys.exit(13)
try:
    s.sendall(sys.argv[2].encode("utf-8") + b"\0")
except (BrokenPipeError, ConnectionResetError):
    pass
buf = bytearray()
while True:
    chunk = s.recv(4096)
    if not chunk:
        break
    buf.extend(chunk)
    if b"\0" in chunk:
        break
s.close()
sys.stdout.buffer.write(bytes(buf))
"""


def run(argv, timeout=30):
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=timeout)
    return r.returncode, r.stdout.strip()


def varlink_call(who, req_obj):
    payload = json.dumps(req_obj, separators=(",", ":"))
    argv = [*who, "python3", "-I", "-c", VARLINK_HELPER, SOCK, payload]
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=20)
    raw = r.stdout
    err = r.stderr.decode("utf-8", "replace").strip()
    if r.returncode != 0:
        return r.returncode, raw.decode("utf-8", "replace").strip(), err, None
    if not raw.endswith(b"\0"):
        return r.returncode, raw.decode("utf-8", "replace").strip(), err, None
    try:
        parsed = json.loads(raw[:-1].decode("utf-8"))
    except ValueError:
        parsed = None
    return r.returncode, raw[:-1].decode("utf-8", "replace"), err, parsed


def ppid_of(pid):
    with open(f"/proc/{pid}/status", encoding="utf-8") as f:
        for line in f:
            if line.startswith("PPid:"):
                return int(line.split()[1])
    return None


def find_pid(pattern):
    rc, out = run(["pgrep", "-u", str(USER.pw_uid), "-f", pattern])
    if rc != 0 or not out:
        return None
    return int(out.splitlines()[0])


def started_by_compositor():
    st = os.lstat(SHELL_FILE)
    shell_ok = stat.S_ISREG(st.st_mode) and st.st_uid == 0 and stat.S_IMODE(st.st_mode) == 0o644
    comp_pid = find_pid(f"^{COMP}")
    power_pid = None
    end = time.monotonic() + 10.0
    while time.monotonic() < end:
        power_pid = find_pid(f"^{BIN}")
        if power_pid and os.path.exists(SOCK):
            break
        time.sleep(0.25)
    parent_pid = ppid_of(power_pid) if power_pid else None
    backlights = sorted(os.listdir("/sys/class/backlight")) if os.path.isdir("/sys/class/backlight") else []
    STATE["pid"] = power_pid
    SEEN["compositor start"] = {
        "shell_file_ok": shell_ok,
        "compositor_pid": comp_pid,
        "power_pid": power_pid,
        "power_ppid": parent_pid,
        "backlights": backlights,
    }
    CHECKS["started by the compositor from shell.d and stays up with no backlight"] = (
        shell_ok and comp_pid is not None and power_pid is not None
        and parent_pid == comp_pid and backlights == []
    )


def socket_permissions():
    ds = os.lstat(SOCK_DIR)
    ss = os.lstat(SOCK)
    STATE["sock_ino"] = ss.st_ino
    dir_mode = oct(stat.S_IMODE(ds.st_mode))
    sock_mode = oct(stat.S_IMODE(ss.st_mode))
    SEEN["socket permissions"] = {
        "dir_uid": ds.st_uid, "dir_mode": dir_mode, "dir_is_dir": stat.S_ISDIR(ds.st_mode),
        "sock_uid": ss.st_uid, "sock_mode": sock_mode, "sock_is_sock": stat.S_ISSOCK(ss.st_mode),
        "sock_ino": ss.st_ino,
    }
    CHECKS["socket is 0600 inside a 0700 folder owned by the user"] = (
        stat.S_ISDIR(ds.st_mode) and ds.st_uid == USER.pw_uid and stat.S_IMODE(ds.st_mode) == 0o700
        and stat.S_ISSOCK(ss.st_mode) and ss.st_uid == USER.pw_uid and stat.S_IMODE(ss.st_mode) == 0o600
    )


def person_get_state():
    rc, raw, err, parsed = varlink_call(THEIRS, {"method": "com.rougeos.Power.GetState", "parameters": {}})
    params = (parsed or {}).get("parameters") or {}
    STATE["baseline"] = params
    SEEN["person GetState"] = {"rc": rc, "err": err, "parsed": parsed}
    CHECKS["the signed-in user gets GetState"] = (
        rc == 0 and isinstance(parsed, dict) and "error" not in parsed
        and (params.get("display") or {}).get("available") is False
        and (params.get("keyboard") or {}).get("available") is False
        and params.get("auto_brightness_capable") is False
        and (params.get("prefs") or {}).get("auto_brightness") is True
    )


def other_account_refused():
    nb_rc, nb_out, nb_err, nb_parsed = varlink_call(NOBODY, {"method": "com.rougeos.Power.GetState", "parameters": {}})
    rt_rc, rt_out, rt_err, rt_parsed = varlink_call([], {"method": "com.rougeos.Power.GetState", "parameters": {}})
    SEEN["other account refused"] = {
        "nobody": [nb_rc, nb_out, nb_err],
        "root_peer_check": [rt_rc, rt_out, rt_err, rt_parsed],
    }
    CHECKS["another account is refused, and root bypassing permissions is refused as NotAllowed"] = (
        nb_rc == 13 and nb_out.startswith("EACCES:") and nb_parsed is None
        and rt_rc == 0 and isinstance(rt_parsed, dict)
        and rt_parsed.get("error") == "com.rougeos.Power.NotAllowed"
        and "parameters" not in rt_parsed
    )


def false_login1_signal_ignored():
    _, session = run(["loginctl", "show-user", USER.pw_name, "-P", "Display"])
    session_path = None
    if session:
        rc_gp, out_gp = run([
            "gdbus", "call", "--system",
            "--dest", "org.freedesktop.login1",
            "--object-path", "/org/freedesktop/login1",
            "--method", "org.freedesktop.login1.Manager.GetSession",
            session,
        ])
        m = re.search(r"objectpath '([^']+)'", out_gp) if rc_gp == 0 else None
        if m:
            session_path = m.group(1)
    rc1, out1 = run([
        "gdbus", "emit", "--system",
        "--object-path", "/org/freedesktop/login1",
        "--signal", "org.freedesktop.DBus.Properties.PropertiesChanged",
        "org.freedesktop.login1.Manager", "{'LidClosed': <true>}", "@as []",
    ])
    rc2, out2 = (0, "")
    if session_path:
        rc2, out2 = run([
            "gdbus", "emit", "--system",
            "--object-path", session_path,
            "--signal", "org.freedesktop.DBus.Properties.PropertiesChanged",
            "org.freedesktop.login1.Session", "{'Active': <false>}", "@as []",
        ])
    time.sleep(0.5)
    pid_after = find_pid(f"^{BIN}")
    rc_st, _, err_st, parsed_after = varlink_call(THEIRS, {"method": "com.rougeos.Power.GetState", "parameters": {}})
    params_after = (parsed_after or {}).get("parameters")
    SEEN["false login1 signal"] = {
        "emit_mgr": [rc1, out1],
        "emit_session": [session, session_path, rc2, out2],
        "pid_after": pid_after,
        "state_unchanged": params_after == STATE["baseline"],
        "get_state_err": err_st,
    }
    CHECKS["a false login1 signal from another bus connection changes nothing"] = (
        rc1 == 0 and session_path is not None and rc2 == 0 and pid_after == STATE["pid"]
        and rc_st == 0 and params_after is not None and params_after == STATE["baseline"]
    )


def second_instance_exits():
    t0 = time.monotonic()
    rc, out = run([*THEIRS, "env", f"XDG_RUNTIME_DIR={RUN_DIR}", BIN], timeout=12)
    took = round(time.monotonic() - t0, 2)
    pid_after = find_pid(f"^{BIN}")
    ino_after = os.lstat(SOCK).st_ino if os.path.exists(SOCK) else None
    rc_st, _, err_st, parsed_after = varlink_call(THEIRS, {"method": "com.rougeos.Power.GetState", "parameters": {}})
    SEEN["second instance"] = {
        "rc": rc, "took": took, "out": out[-400:],
        "pid_same": pid_after == STATE["pid"],
        "ino_same": ino_after == STATE["sock_ino"],
        "get_state_ok": rc_st == 0 and isinstance(parsed_after, dict) and "parameters" in parsed_after,
        "get_state_err": err_st,
    }
    CHECKS["a second start exits non-zero by itself without touching the running socket"] = (
        rc != 0 and took < 8.0 and pid_after == STATE["pid"]
        and ino_after == STATE["sock_ino"]
        and rc_st == 0 and isinstance(parsed_after, dict) and "parameters" in parsed_after
    )


def main():
    for part in (started_by_compositor, socket_permissions, person_get_state,
                 other_account_refused, false_login1_signal_ignored, second_instance_exits):
        try:
            part()
        except Exception:
            CHECKS[f"{part.__name__} ran to its end"] = False
            SEEN[f"{part.__name__} stopped"] = traceback.format_exc()[-1500:]
    print(json.dumps({"checks": CHECKS, "seen": SEEN}))


main()
