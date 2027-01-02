#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-only
"""Generic VM test for rouge-dictation (T2621).

Run as root by os/tests/accounts.py, part DT, on the TEST image, which
carries services/dictation/dictation.bst with no maker profiles installed.

    dictation-guest.py run ANN BOB
        Runs DT1 (identity, hardening, generic no-profile status), DT2 (caller
        refusal matrix: active seat0 person vs background signed-in person,
        non-root system unit, and real Flatpak sandbox), and DT3 (audio
        descriptors that never end + worker SIGKILL cleanup + follow-up status).
    dictation-guest.py session NAME
        Helper started inside NAME's seat0 session to issue Varlink calls as
        an unsandboxed process of that signed-in person.
    dictation-guest.py call-getstatus
        One Varlink GetStatus() call as the current user; prints JSON.

Prints one JSON object on its last line:
    {"results": [[id, passed, evidence], ...], "carry": {}}
"""
import array
import glob
import json
import os
import pwd
import re
import shlex
import shutil
import socket
import stat
import struct
import subprocess
import sys
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402
from guest_lib import Verdicts, _owner  # noqa: E402

ME = os.path.abspath(__file__)
RUN = "/run/dt"
SOCKET = "/run/rouge-dictation/socket"
UNIT = "rouge-dictation.service"
SOCK_UNIT = "rouge-dictation.socket"
USER = "rouge-dictation"
UID = 863
ACCEL_GROUP = "rouge-accel"
ACCEL_GID = 846
IFACE = "com.rougeos.Dictation"
NA = f"{IFACE}.NotAllowed"
MODELS_ROOT = "/var/lib/rouge/models/dictation"
FLATPAK_APP = "org.rouge.Test.Ask.None"
NOLOGIN = (
    "",
    "-",
    "/usr/bin/nologin",
    "/usr/sbin/nologin",
    "/sbin/nologin",
    "/bin/false",
    "/usr/bin/false",
)
VT_FOR = {"bob": 8, "ann": 9}


def run_cmd(argv, timeout=60):
    """Run argv without a shell; returns (rc, stdout, stderr)."""
    try:
        r = subprocess.run(argv, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return 124, "", f"{argv}: did not end in {timeout} s"
    except OSError as e:
        return 127, "", f"{argv}: {e}"
    return r.returncode, r.stdout.strip(), r.stderr.strip()


def sh(cmd, timeout=60):
    try:
        r = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return 124, "", f"{cmd}: did not end in {timeout} s"
    return r.returncode, r.stdout.strip(), r.stderr.strip()


def until(pred, seconds=20.0, every=0.05):
    end = time.monotonic() + seconds
    while True:
        val = pred()
        if val:
            return val
        if time.monotonic() >= end:
            return val
        time.sleep(every)


def varlink_call(method, parameters=None, fds=(), timeout=25.0, path=SOCKET):
    """Send one Varlink request with optional SCM_RIGHTS FDs and read reply."""
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_SNDTIMEO, struct.pack("ll", 15, 0))
    s.settimeout(timeout)
    try:
        s.connect(path)
        payload = json.dumps(
            {"method": f"{IFACE}.{method}", "parameters": parameters or {}}
        ).encode("utf-8") + b"\0"
        if fds:
            anc = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", list(fds)))]
            try:
                s.sendmsg([payload], anc)
            except BrokenPipeError:
                pass
        else:
            try:
                s.sendall(payload)
            except BrokenPipeError:
                pass
        buf = b""
        while b"\0" not in buf:
            chunk = s.recv(4096)
            if not chunk:
                break
            buf += chunk
        if b"\0" not in buf:
            return {"closed": True, "raw": buf.decode("utf-8", "replace")}
        head, _ = buf.split(b"\0", 1)
        return json.loads(head.decode("utf-8"))
    except Exception as e:  # noqa: BLE001
        return {"exception": f"{type(e).__name__}: {e}"}
    finally:
        s.close()


def service_pids():
    return sorted(
        int(p)
        for p in os.listdir("/proc")
        if p.isdigit() and os.path.exists(f"/proc/{p}") and _owner(p) == UID
    )


def main_pid():
    rc, out, _ = run_cmd(["systemctl", "show", "-P", "MainPID", UNIT])
    return int(out) if rc == 0 and out.isdigit() else -1


def read_seat_field(what, relpath):
    try:
        with open(f"/run/systemd/{relpath}", encoding="utf-8") as f:
            m = re.search(rf"^{what}=(.*)$", f.read(), re.M)
            return m.group(1) if m else ""
    except OSError:
        return ""


def switch_seat_front(name):
    vt = VT_FOR[name]
    rc, out, err = run_cmd(["chvt", str(vt)], timeout=15)
    if rc != 0:
        raise RuntimeError(f"chvt {vt} for {name} failed: rc={rc} {out} {err}")
    uid_str = str(pwd.getpwnam(name).pw_uid)

    def active_ok():
        if read_seat_field("ACTIVE_UID", "seats/seat0") != uid_str:
            return False
        sess = read_seat_field("ACTIVE", "seats/seat0")
        return bool(sess) and read_seat_field("STATE", f"sessions/{sess}") == "active"

    if not until(active_ok, seconds=15.0):
        raise RuntimeError(
            f"{name} (uid={uid_str}) did not become active on seat0 "
            f"(ACTIVE_UID={read_seat_field('ACTIVE_UID', 'seats/seat0')!r}, "
            f"ACTIVE={read_seat_field('ACTIVE', 'seats/seat0')!r})"
        )


def start_session_helper(name):
    sock_path = f"{RUN}/{name}.sock"
    if os.path.exists(sock_path):
        os.unlink(sock_path)
    vt = VT_FOR[name]
    rc, out, err = run_cmd([
        "systemd-run", "-q", "--collect",
        f"--unit=dt-{name}",
        "-p", f"User={name}",
        "-p", "PAMName=rouge-signin",
        "-E", "XDG_SESSION_CLASS=user",
        "-E", "XDG_SESSION_TYPE=tty",
        "-E", "XDG_SEAT=seat0",
        "-E", f"XDG_VTNR={vt}",
        "/usr/bin/python3", "-I", ME, "session", name,
    ], timeout=30)
    if rc != 0:
        raise RuntimeError(f"systemd-run dt-{name} failed: rc={rc} {out} {err}")
    if not until(lambda: os.path.exists(sock_path), seconds=30.0):
        _, st, _ = run_cmd(["systemctl", "status", f"dt-{name}"], timeout=15)
        raise RuntimeError(f"session helper socket {sock_path} did not appear: {st[-400:]}")


def in_session(name, payload, timeout=30.0):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    try:
        s.connect(f"{RUN}/{name}.sock")
        s.sendall(json.dumps(payload).encode("utf-8") + b"\n")
        data = s.makefile("r", encoding="utf-8").readline()
        return json.loads(data) if data else {"closed": True}
    finally:
        s.close()


def run_session_server(name):
    sock_path = f"{RUN}/{name}.sock"
    if os.path.exists(sock_path):
        os.unlink(sock_path)
    srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    srv.bind(sock_path)
    os.chmod(sock_path, 0o600)
    srv.listen(16)
    while True:
        conn, _ = srv.accept()
        try:
            line = conn.makefile("r", encoding="utf-8").readline()
            if not line:
                continue
            req = json.loads(line)
            if req.get("op") == "getstatus":
                resp = varlink_call("GetStatus")
            elif req.get("op") == "quit":
                conn.sendall(b'{"ok":true}\n')
                conn.close()
                break
            else:
                resp = {"error": "unknown_op"}
            conn.sendall((json.dumps(resp) + "\n").encode("utf-8"))
        finally:
            conn.close()


def is_empty_generic_status(reply):
    params = reply.get("parameters") if isinstance(reply, dict) else None
    return (
        isinstance(params, dict)
        and "error" not in reply
        and params.get("available") is False
        and params.get("accelerator") == "none"
        and params.get("models") == []
    )


def check_dt1(V, ann):
    # /etc/passwd: UID/GID 863, no home, nologin shell.
    try:
        pw_lines = open("/etc/passwd", encoding="utf-8").read().splitlines()
        pw_hits = [l.split(":") for l in pw_lines if l.startswith(f"{USER}:")]
        pw_ok = (
            len(pw_hits) == 1
            and len(pw_hits[0]) >= 7
            and pw_hits[0][2] == str(UID)
            and pw_hits[0][3] == str(UID)
            and pw_hits[0][5] in ("", "/")
            and pw_hits[0][6] in NOLOGIN
        )
        V.note("DT1", "passwd", pw_ok, pw_hits[0] if pw_hits else "missing")
    except OSError as e:
        V.note("DT1", "passwd", False, e)

    # /etc/group: rouge-dictation GID 863 (no members, not in other groups)
    # and rouge-accel GID 846 with ZERO static members in /etc/group.
    try:
        gr_lines = open("/etc/group", encoding="utf-8").read().splitlines()
        gr_hits = [l.split(":") for l in gr_lines if l.startswith(f"{USER}:")]
        acc_hits = [l.split(":") for l in gr_lines if l.startswith(f"{ACCEL_GROUP}:")]
        member_of = []
        for l in gr_lines:
            f = l.split(":")
            if len(f) >= 4 and USER in [m for m in f[3].split(",") if m]:
                member_of.append(f[0])
        gr_ok = (
            len(gr_hits) == 1
            and len(gr_hits[0]) >= 4
            and gr_hits[0][2] == str(UID)
            and gr_hits[0][3] == ""
            and member_of == []
            and len(acc_hits) == 1
            and len(acc_hits[0]) >= 4
            and acc_hits[0][2] == str(ACCEL_GID)
            and acc_hits[0][3] == ""
        )
        V.note(
            "DT1",
            "group",
            gr_ok,
            f"user={gr_hits} accel={acc_hits} member_of={member_of}",
        )
    except OSError as e:
        V.note("DT1", "group", False, e)

    # Socket /run/rouge-dictation/socket exists, S_ISSOCK, mode 0666, socket unit active.
    try:
        st = os.lstat(SOCKET)
        sock_active = run_cmd(["systemctl", "show", "-P", "ActiveState", SOCK_UNIT])[1]
        sock_ok = (
            stat.S_ISSOCK(st.st_mode)
            and stat.S_IMODE(st.st_mode) == 0o666
            and sock_active == "active"
        )
        V.note(
            "DT1",
            "socket",
            sock_ok,
            f"mode={oct(stat.S_IMODE(st.st_mode))} issock={stat.S_ISSOCK(st.st_mode)} unit={sock_active}",
        )
    except OSError as e:
        V.note("DT1", "socket", False, e)

    # Systemd unit hardening properties.
    want_props = {
        "User": USER,
        "Group": USER,
        "SupplementaryGroups": ACCEL_GROUP,
        "NoNewPrivileges": "yes",
        "CapabilityBoundingSet": "",
        "AmbientCapabilities": "",
        "DevicePolicy": "closed",
        "PrivateNetwork": "yes",
        "ProtectSystem": "strict",
        "MemoryDenyWriteExecute": "yes",
        "LimitCORE": "0",
        "MemoryMax": str(2 * 1024 * 1024 * 1024),
        "TasksMax": "16",
        "Restart": "on-failure",
    }
    cmd = ["systemctl", "show", UNIT, "-p", "SystemCallFilter"]
    for k in want_props:
        cmd.extend(["-p", k])
    rc, out, err = run_cmd(cmd)
    got = {}
    if rc == 0:
        for line in out.splitlines():
            k, sep, v = line.partition("=")
            if sep:
                got[k] = v
    mismatches = {k: (got.get(k), v) for k, v in want_props.items() if got.get(k) != v}
    sc_words = set(got.get("SystemCallFilter", "").split())
    prlimit_ok = "prlimit64" in sc_words
    V.note(
        "DT1",
        "props",
        rc == 0 and not mismatches and prlimit_ok,
        f"rc={rc} mismatches={mismatches} prlimit64={prlimit_ok} {err}",
    )

    # systemd-analyze security exposure score <= 1.5 (SAFE).
    rc, sec, err = run_cmd(["systemd-analyze", "security", UNIT, "--no-pager"])
    m = re.search(r"exposure level for \S+: ([0-9.]+)", sec)
    score_line = (sec.splitlines() or [err])[-1]
    V.note("DT1", "score", rc == 0 and m is not None and float(m.group(1)) <= 1.5, score_line)

    # Generic TEST image carries no maker dictation profile.
    profiles = sorted(glob.glob("/usr/share/rouge/variants/*/dictation/**/*", recursive=True))
    V.note("DT1", "no-profile", profiles == [], f"profiles={profiles}")

    # GetStatus as root and as active seat0 person ann.
    r_root = varlink_call("GetStatus")
    V.note("DT1", "root-status", is_empty_generic_status(r_root), r_root)

    r_ann = in_session(ann, {"op": "getstatus"})
    V.note("DT1", "ann-status", is_empty_generic_status(r_ann), r_ann)


def check_dt2(V, ann, bob):
    # 1. Positive control: active seat0 person ann succeeds.
    r_ann = in_session(ann, {"op": "getstatus"})
    V.note("DT2", "ann-active", is_empty_generic_status(r_ann), r_ann)

    # 2. Second signed-in person bob (background session while ann is active on seat0) -> NotAllowed.
    r_bob = in_session(bob, {"op": "getstatus"})
    V.note("DT2", "bob-background", r_bob.get("error") == NA, r_bob)

    # 3. Non-root system unit (transient service as nobody) -> NotAllowed.
    rc, out, err = run_cmd([
        "systemd-run", "--wait", "-q", "-P",
        "--unit=dt2-sysunit",
        "-p", "User=nobody",
        "/usr/bin/python3", "-I", ME, "call-getstatus",
    ], timeout=30)
    try:
        r_sys = json.loads(out.splitlines()[-1]) if out else {"rc": rc, "err": err}
    except ValueError:
        r_sys = {"rc": rc, "out": out[-300:], "err": err[-300:]}
    V.note("DT2", "system-unit", rc == 0 and r_sys.get("error") == NA, r_sys)

    # 4. Real Flatpak app running as active user ann, granted access to /run/rouge-dictation.
    rc, out, err = sh(f"bash {RUN}/flatpak-repo.sh {RUN}/fr net", timeout=300)
    fpr = out.splitlines()[-1] if out else ""
    if not V.note(
        "DT2",
        "flatpak-repo",
        rc == 0 and re.match(r"^[0-9A-F]{40}$", fpr) is not None,
        f"rc={rc} {fpr} {err[-300:]}",
    ):
        return

    u_cmd = f"systemd-run -M {ann}@ --user --wait -q -P"
    # The install asks the system's own sources too, Flatport and Flathub, for what
    # the runtime may need. This machine has no network, and a name that no
    # server answers for takes minutes to give up on; these two answer at once.
    sh(f"cp -a /etc/hosts {RUN}/hosts && echo 127.0.0.1 dl.flathub.org dl.flatport.org >> /etc/hosts")
    rc, out, err = sh(
        f"{u_cmd} flatpak --user remote-delete --force dt 2>/dev/null || true; "
        f"{u_cmd} flatpak --user remote-add --gpg-import={RUN}/fr/key.gpg dt file://{RUN}/fr/repo && "
        f"{u_cmd} flatpak --user install -y --noninteractive dt {FLATPAK_APP}",
        timeout=300,
    )
    sh(f"cp -a {RUN}/hosts /etc/hosts")
    if not V.note("DT2", "flatpak-install", rc == 0, f"rc={rc} {out[-200:]} {err[-300:]}"):
        return

    grant = f"/var/lib/rouge/flatpak/grants/{FLATPAK_APP}"
    try:
        # Record ann's first-start answer in rouge-answers (T1733) so flatpak
        # run does not block waiting for a desktop dialog (exit 194).
        allow_script = (
            "import json, os, socket, subprocess, sys\n"
            "app = sys.argv[1]\n"
            "folder = f\"{os.environ['FLATPAK_USER_DIR']}/app/{app}\"\n"
            "build = os.path.realpath(f\"{folder}/current/active\")\n"
            "ino, birth = subprocess.run(['stat', '-c', '%i %.9W', folder], "
            "check=True, capture_output=True, text=True).stdout.split()\n"
            "req = {'method': 'com.rougeos.Answers.Save', 'parameters': {\n"
            "    'app': app, 'origin': 'first', 'answers': [],\n"
            "    'asked': {'installation': f\"{int(ino):x}-{int(birth.replace('.', '')):x}\", "
            "'commit': os.path.basename(build)}}}\n"
            "with socket.socket(socket.AF_UNIX) as s:\n"
            "    s.connect('/run/rouge-answers/answers')\n"
            "    s.sendall(json.dumps(req).encode() + b'\\0')\n"
            "    said = b''\n"
            "    while not said.endswith(b'\\0'):\n"
            "        more = s.recv(65536)\n"
            "        if not more:\n"
            "            break\n"
            "        said += more\n"
            "if b'\"error\"' in said or not said.endswith(b'\\0'):\n"
            "    sys.exit(f'Answers.Save failed: {said!r}')\n"
        )
        rc, out, err = run_cmd([
            "systemd-run", "-M", f"{ann}@", "--user", "--wait", "-q", "-P",
            "python3", "-I", "-c", allow_script, FLATPAK_APP,
        ], timeout=30)
        if not V.note("DT2", "flatpak-allow", rc == 0, f"rc={rc} {out[-200:]} {err[-200:]}"):
            return

        # By default the sandbox does not even see /run/rouge-dictation/socket.
        rc, out, err = sh(
            f"{u_cmd} flatpak run {FLATPAK_APP} -c '[ -e {SOCKET} ] && echo seen || echo hidden'",
            timeout=60,
        )
        V.note("DT2", "flatpak-default", rc == 0 and out == "hidden", f"rc={rc} out={out!r} err={err[-200:]!r}")

        # Grant the sandbox access to /run/rouge-dictation (under the Flatpak
        # ceiling) and make a real Varlink GetStatus() call from inside it.
        os.makedirs(os.path.dirname(grant), exist_ok=True)
        with open(grant, "w", encoding="utf-8") as f:
            f.write("rouge-flatpak-grant 1\nfilesystem /run/rouge-dictation\n")
        os.chmod(grant, 0o644)

        py_client = (
            "import json, socket\n"
            "s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)\n"
            "s.settimeout(10)\n"
            f"s.connect({SOCKET!r})\n"
            f"s.sendall((json.dumps({{'method': '{IFACE}.GetStatus', 'parameters': {{}}}}) + '\\0').encode())\n"
            "b = b''\n"
            "while b'\\0' not in b:\n"
            "    d = s.recv(4096)\n"
            "    if not d:\n"
            "        break\n"
            "    b += d\n"
            "print(b.split(b'\\0', 1)[0].decode())\n"
        )
        rc, out, err = run_cmd([
            "systemd-run", "-M", f"{ann}@", "--user", "--wait", "-q", "-P",
            "flatpak", "run", "--filesystem=/run/rouge-dictation", FLATPAK_APP,
            "-c", f"python3 -c {shlex.quote(py_client)}",
        ], timeout=60)
        try:
            r_fp = json.loads(out.splitlines()[-1]) if out else {"rc": rc, "err": err}
        except ValueError:
            r_fp = {"rc": rc, "out": out[-300:], "err": err[-300:]}
        V.note(
            "DT2",
            "flatpak-refused",
            rc == 0 and r_fp.get("error") == NA,
            f"rc={rc} reply={r_fp} err={err[-200:]!r}",
        )
    finally:
        if os.path.exists(grant):
            os.unlink(grant)
        rc_rm, _, err_rm = sh(
            f"{u_cmd} flatpak --user uninstall -y --noninteractive {FLATPAK_APP} && "
            f"{u_cmd} flatpak --user remote-delete --force dt",
            timeout=120,
        )
        V.note("DT2", "flatpak-removed", rc_rm == 0, f"rc={rc_rm} {err_rm[-200:]}")


def check_dt3(V, ann):
    """Exercise oversized regular file + never-ending pipe FDs through the real
    rouge-dictation daemon and 1-shot worker subprocess, verifying bounded
    refusal, SIGKILL cleanup on disconnect, zero leaked workers, and immediate
    follow-up GetStatus recovery."""
    probe_id = "dt3-probe"
    probe_dir = os.path.join(MODELS_ROOT, probe_id)
    root_existed = os.path.isdir(MODELS_ROOT)
    os.makedirs(probe_dir, mode=0o755, exist_ok=True)
    os.chmod(MODELS_ROOT, 0o755)
    os.chmod(probe_dir, 0o755)

    try:
        # Restart daemon so BindReadOnlyPaths=-/var/lib/rouge/models/dictation
        # exposes the probe directory to the real confined service.
        rc_rs, _, err_rs = run_cmd(["systemctl", "restart", UNIT], timeout=30)
        if rc_rs != 0:
            V.note("DT3", "oversized-reg", False, f"restart failed: rc={rc_rs} {err_rs}")
            return

        # Trigger daemon activation and record initial MainPID.
        _ = varlink_call("GetStatus")
        pid_before = main_pid()

        # 1. Oversized regular file FD (4000 bytes for sample_count=1600 -> expects 3200).
        big_path = f"{RUN}/dt3-big.pcm"
        with open(big_path, "wb") as f:
            f.write(b"\x00" * 4000)
        with open(big_path, "rb") as f:
            r_big = varlink_call(
                "Transcribe",
                {
                    "model_id": probe_id,
                    "language": "en",
                    "sample_rate": 16000,
                    "sample_count": 1600,
                },
                fds=(f.fileno(),),
                timeout=15.0,
            )
        V.note(
            "DT3",
            "oversized-reg",
            r_big.get("error") == f"{IFACE}.InvalidParameter"
            and r_big.get("parameters", {}).get("code") == "audio_oversized",
            r_big,
        )

        # 2. Endless writer pipe FD: continuously writes data without closing write end.
        r_fd, w_fd = os.pipe()
        stop_writer = threading.Event()

        def endless_writer():
            chunk = b"\x01\x00" * 2048
            try:
                while not stop_writer.is_set():
                    os.write(w_fd, chunk)
            except OSError:
                pass
            finally:
                try:
                    os.close(w_fd)
                except OSError:
                    pass

        wt = threading.Thread(target=endless_writer, daemon=True)
        wt.start()
        t0 = time.monotonic()
        try:
            r_endless = varlink_call(
                "Transcribe",
                {
                    "model_id": probe_id,
                    "language": "en",
                    "sample_rate": 16000,
                    "sample_count": 1600,
                },
                fds=(r_fd,),
                timeout=15.0,
            )
        finally:
            os.close(r_fd)
            stop_writer.set()
            wt.join(timeout=3.0)
        took_endless = time.monotonic() - t0
        V.note(
            "DT3",
            "endless-writer-pipe",
            r_endless.get("error") == f"{IFACE}.InvalidParameter"
            and r_endless.get("parameters", {}).get("code") == "audio_oversized"
            and took_endless < 5.0,
            f"took={took_endless:.2f}s reply={r_endless}",
        )

        # 3. Silent stalled pipe FD (0 bytes written, write end held open forever):
        # worker hits its 10s audio-read deadline and exits cleanly.
        r_fd2, w_fd2 = os.pipe()
        t0 = time.monotonic()
        try:
            r_silent = varlink_call(
                "Transcribe",
                {
                    "model_id": probe_id,
                    "language": "en",
                    "sample_rate": 16000,
                    "sample_count": 1600,
                },
                fds=(r_fd2,),
                timeout=25.0,
            )
        finally:
            os.close(r_fd2)
            os.close(w_fd2)
        took_silent = time.monotonic() - t0
        V.note(
            "DT3",
            "silent-stalled-pipe",
            r_silent.get("error") == f"{IFACE}.InvalidParameter"
            and r_silent.get("parameters", {}).get("code") == "audio_timeout"
            and 8.0 <= took_silent <= 20.0,
            f"took={took_silent:.2f}s reply={r_silent}",
        )

        # 4. Client disconnect while worker is stalled on a silent pipe FD:
        # daemon must SIGKILL and reap the worker promptly.
        r_fd3, w_fd3 = os.pipe()
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.settimeout(10.0)
        saw_worker = False
        reaped = False
        try:
            s.connect(SOCKET)
            payload = json.dumps({
                "method": f"{IFACE}.Transcribe",
                "parameters": {
                    "model_id": probe_id,
                    "language": "en",
                    "sample_rate": 16000,
                    "sample_count": 1600,
                },
            }).encode("utf-8") + b"\0"
            anc = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", [r_fd3]))]
            s.sendmsg([payload], anc)
            # Wait for the 1-shot worker subprocess to spawn (a second UID 863 PID).
            saw_worker = bool(until(lambda: len(service_pids()) >= 2, seconds=4.0, every=0.05))
            s.close()
            # Daemon must detect POLLHUP, SIGKILL, and reap the worker promptly.
            reaped = bool(until(lambda: service_pids() == [pid_before], seconds=4.0, every=0.05))
        finally:
            try:
                s.close()
            except OSError:
                pass
            os.close(r_fd3)
            os.close(w_fd3)
        V.note(
            "DT3",
            "disconnect-sigkill",
            saw_worker and reaped,
            f"saw_worker={saw_worker} reaped={reaped} pids={service_pids()}",
        )

        # 5. Zero leftover worker processes and daemon never crashed/restarted.
        pids_after = service_pids()
        pid_after = main_pid()
        n_restarts = run_cmd(["systemctl", "show", "-P", "NRestarts", UNIT])[1]
        V.note(
            "DT3",
            "worker-cleanup",
            pids_after == [pid_before] and pid_after == pid_before and n_restarts == "0",
            f"pid_before={pid_before} pid_after={pid_after} pids={pids_after} NRestarts={n_restarts}",
        )

        # 6. Immediate follow-up GetStatus as active person ann succeeds cleanly.
        r_post = in_session(ann, {"op": "getstatus"})
        V.note("DT3", "post-status", is_empty_generic_status(r_post), r_post)
    finally:
        shutil.rmtree(probe_dir, ignore_errors=True)
        if not root_existed:
            try:
                os.rmdir(MODELS_ROOT)
            except OSError:
                pass
        run_cmd(["systemctl", "restart", UNIT], timeout=30)


def main():
    if len(sys.argv) >= 2 and sys.argv[1] == "call-getstatus":
        print(json.dumps(varlink_call("GetStatus")))
        return
    if len(sys.argv) >= 3 and sys.argv[1] == "session":
        run_session_server(sys.argv[2])
        return
    if len(sys.argv) != 4 or sys.argv[1] != "run":
        sys.stderr.write("usage: dictation-guest.py run ANN BOB | session NAME | call-getstatus\n")
        sys.exit(2)

    ann, bob = sys.argv[2], sys.argv[3]
    V = Verdicts({
        "DT1": [
            "passwd",
            "group",
            "socket",
            "props",
            "score",
            "no-profile",
            "root-status",
            "ann-status",
        ],
        "DT2": [
            "ann-active",
            "bob-background",
            "system-unit",
            "flatpak-repo",
            "flatpak-install",
            "flatpak-allow",
            "flatpak-default",
            "flatpak-refused",
            "flatpak-removed",
        ],
        "DT3": [
            "oversized-reg",
            "endless-writer-pipe",
            "silent-stalled-pipe",
            "disconnect-sigkill",
            "worker-cleanup",
            "post-status",
        ],
    })

    os.makedirs(RUN, mode=0o1777, exist_ok=True)
    os.chmod(RUN, 0o1777)
    try:
        # Start bob (VT 8) then ann (VT 9) and make ann active on seat0.
        start_session_helper(bob)
        start_session_helper(ann)
        switch_seat_front(ann)
        run_cmd(
            ["systemctl", "-M", f"{ann}@", "--user", "is-system-running", "--wait"],
            timeout=60,
        )

        check_dt1(V, ann)
        check_dt2(V, ann, bob)
        check_dt3(V, ann)
    finally:
        for name in (ann, bob):
            try:
                in_session(name, {"op": "quit"}, timeout=5.0)
            except Exception:  # noqa: BLE001
                pass
            run_cmd(["systemctl", "stop", f"dt-{name}"], timeout=15)

    res = V.results(["DT1", "DT2", "DT3"], needs={"DT2": ["DT1"]})
    print(json.dumps({"results": res, "carry": {}}))


if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in ("session", "call-getstatus"):
        guest_lib.test_machine_only()
    main()
