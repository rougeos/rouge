#!/usr/bin/python3
# SPDX-License-Identifier: MIT
"""Generic VM test for rouge-audio-dsp (T316, T324 stage C1a).

Run as root by os/tests/accounts.py, part AD, on the TEST image, which
carries services/audio-dsp/audio-dsp.bst with no maker profiles installed.

Prints one JSON object on its last line:
    {"results": [[id, passed, evidence], ...], "carry": {}}

Every result passes only when all of its mandatory checks ran and held
(Verdicts, matching os/tests/service-guest.py): a check not reached, a
command that failed, or an exception fails it.
"""
import glob
import json
import os
import re
import shutil
import stat
import subprocess
import time

BIN = "/usr/libexec/rouge-audio-dsp/rouge-audio-dsp"
UNIT = "rouge-audio-dsp.service"
USER = "rouge-audio-dsp"
UID = 853
NOLOGIN = ("", "-", "/usr/bin/nologin", "/usr/sbin/nologin", "/sbin/nologin", "/bin/false", "/usr/bin/false")


class Verdicts:
    """Mandatory checks per result: a result passes only if each was noted
    and held."""

    def __init__(self, required):
        self.required = required
        self.done = {tid: {} for tid in required}
        self.ev = {tid: [] for tid in required}

    def note(self, tid, key, good, line):
        good = bool(good)
        self.done[tid][key] = self.done[tid].get(key, True) and good
        self.ev[tid].append(("" if good else "FAIL: ") + f"[{key}] " + str(line))
        return good

    def passed(self, tid):
        missing = [k for k in self.required[tid] if k not in self.done[tid]]
        if missing:
            self.ev[tid].append(f"FAIL: checks not reached: {missing}")
        return not missing and all(self.done[tid].values())

    def results(self, order, needs=None):
        out, ok = [], {}
        for tid in order:
            ok[tid] = self.passed(tid)
            for dep in (needs or {}).get(tid, []):
                if not ok.get(dep, False):
                    ok[tid] = False
                    self.ev[tid].append(f"FAIL: its control {dep} failed")
            out.append([tid, ok[tid], "\n".join(self.ev[tid])])
        return out


def run_cmd(argv, timeout=60):
    """Run argv without a shell; returns (rc, stdout, stderr)."""
    try:
        r = subprocess.run(argv, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return 124, "", f"{argv}: did not end in {timeout} s"
    except OSError as e:
        return 127, "", f"{argv}: {e}"
    return r.returncode, r.stdout.strip(), r.stderr.strip()


def _owner(pid):
    try:
        return os.stat(f"/proc/{pid}").st_uid
    except OSError:
        return None


def read_machine_id():
    """Read the VM's Device Tree compatible or DMI product_name."""
    dt_path = "/sys/firmware/devicetree/base/compatible"
    if os.path.exists(dt_path):
        try:
            with open(dt_path, "rb") as f:
                raw = f.read(65536)
            for part in raw.split(b"\0"):
                s = part.decode("utf-8", "replace").strip()
                if s:
                    return s, f"dt:{s}"
        except OSError:
            pass
    dmi_path = "/sys/class/dmi/id/product_name"
    if os.path.exists(dmi_path):
        try:
            with open(dmi_path, "r", encoding="utf-8", errors="replace") as f:
                s = f.read(4096).strip()
            if s:
                return s, f"dmi:{s}"
        except OSError:
            pass
    return "", "none"


def make_synthetic_profile(
    machine_id,
    *,
    guard_kind="alsa_volume_lock",
    ping_interval_ms=80,
    lease_timeout_ms=250,
    poll_timeout_ms=120,
    safe_gain_db=-20.0,
    max_gain_db=-6.0,
    extra=None,
):
    prof = {
        "id": "synthetic-vm",
        "compatibles": [machine_id],
        "model_name": "Synthetic Generic VM",
        "sample_rate": 48000,
        "sense_channels": 4,
        "sense_pcm_device": 2,
        "card_id_match": "NonExistentSynthCard",
        "kernel_guard": {
            "kind": guard_kind,
            "unlock_control": "Synthetic Guard Unlock",
            "activity_control": None,
            "unlock_magic": 1515897795,
            "ping_interval_ms": ping_interval_ms,
            "lease_timeout_ms": lease_timeout_ms,
            "poll_timeout_ms": poll_timeout_ms,
        },
        "safe_gain_db": safe_gain_db,
        "amp_step_db": 0.5,
        "amp_hwmon_name": None,
        "drivers": [
            {
                "name": "left",
                "mixer_volume_control": "Left Speaker Volume",
                "sense_v_slot": 0,
                "sense_i_slot": 1,
                "thermal": {
                    "v_scale": 16.0,
                    "i_scale": 4.0,
                    "r_dc_25c": 6.0,
                    "tempco_alpha": 0.00393,
                    "r_th_coil_to_mag": 14.0,
                    "c_th_coil": 0.08,
                    "r_th_mag_to_amb": 12.0,
                    "c_th_mag": 3.5,
                    "warn_coil_temp_c": 80.0,
                    "max_coil_temp_c": 95.0,
                    "emergency_coil_temp_c": 105.0,
                    "ambient_temp_c": 25.0,
                },
                "excursion": {
                    "f0_hz": 110.0,
                    "q_ts": 0.9,
                    "bl_over_kms_mm_per_v": 0.14,
                    "x_warn_mm": 0.40,
                    "x_max_mm": 0.55,
                },
            }
        ],
    }
    if max_gain_db is not None:
        prof["max_gain_db"] = max_gain_db
    if extra:
        prof.update(extra)
    return prof


def check_ad1(V):
    # /etc/passwd entry: UID/GID 853, no home, nologin shell.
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
        V.note("AD1", "passwd", pw_ok, pw_hits[0] if pw_hits else "missing")
    except OSError as e:
        V.note("AD1", "passwd", False, e)

    # /etc/group entry: GID 853, no members, and USER is in no other group in /etc/group.
    try:
        gr_lines = open("/etc/group", encoding="utf-8").read().splitlines()
        gr_hits = [l.split(":") for l in gr_lines if l.startswith(f"{USER}:")]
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
        )
        V.note("AD1", "group", gr_ok, f"entry={gr_hits} member_of={member_of}")
    except OSError as e:
        V.note("AD1", "group", False, e)

    # systemctl show hardening properties (including empty SupplementaryGroups and bounded restarts).
    want_props = {
        "User": USER,
        "Group": USER,
        "SupplementaryGroups": "",
        "NoNewPrivileges": "yes",
        "CapabilityBoundingSet": "",
        "AmbientCapabilities": "",
        "DevicePolicy": "closed",
        "PrivateNetwork": "yes",
        "ProtectSystem": "strict",
        "MemoryDenyWriteExecute": "yes",
        "LimitCORE": "0",
        "StartLimitBurst": "5",
    }
    cmd = ["systemctl", "show", UNIT]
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
    V.note("AD1", "props", rc == 0 and not mismatches, f"rc={rc} mismatches={mismatches} {err}")

    # systemd-analyze security exposure score <= 1.0 (measured 0.9 SAFE on RougeOS).
    rc, sec, err = run_cmd(["systemd-analyze", "security", UNIT, "--no-pager"])
    m = re.search(r"exposure level for \S+: ([0-9.]+)", sec)
    score_line = (sec.splitlines() or [err])[-1]
    V.note("AD1", "score", rc == 0 and m is not None and float(m.group(1)) <= 1.0, score_line)

    # Run inside a transient unit with PrivateDevices=yes + DevicePolicy=closed (ZERO /dev/snd).
    rc, out, err = run_cmd([
        "systemd-run", "--wait", "-q", "-P",
        "-p", f"User={USER}",
        "-p", "PrivateDevices=yes",
        "-p", "DevicePolicy=closed",
        BIN,
    ])
    combined = (out + "\n" + err).strip()
    V.note(
        "AD1",
        "no-dev",
        rc == 0 and "no matching speaker protection profile for this machine; exiting" in combined,
        f"rc={rc} out={combined[-300:]!r}",
    )

    # Start the real systemd unit and verify clean exit 0 without restart or leftover processes.
    rc_start, _, err_start = run_cmd(["systemctl", "start", UNIT])
    st = {}
    rc_show, show_err = 1, ""
    deadline = time.monotonic() + 5.0
    while time.monotonic() < deadline:
        rc_show, show_out, show_err = run_cmd([
            "systemctl", "show", UNIT,
            "-p", "ExecMainStatus",
            "-p", "Result",
            "-p", "ActiveState",
            "-p", "SubState",
            "-p", "NRestarts",
        ])
        st = {}
        if rc_show == 0:
            for line in show_out.splitlines():
                k, sep, v = line.partition("=")
                if sep:
                    st[k] = v
        if st.get("ActiveState") == "inactive":
            break
        time.sleep(0.2)
    # Wait 2 s after reaching inactive to prove systemd does not restart it.
    time.sleep(2.0)
    rc_show, show_out, show_err = run_cmd([
        "systemctl", "show", UNIT,
        "-p", "ExecMainStatus",
        "-p", "Result",
        "-p", "ActiveState",
        "-p", "SubState",
        "-p", "NRestarts",
    ])
    st = {}
    if rc_show == 0:
        for line in show_out.splitlines():
            k, sep, v = line.partition("=")
            if sep:
                st[k] = v
    procs = [p for p in os.listdir("/proc") if p.isdigit() and _owner(p) == UID]
    svc_ok = (
        rc_start == 0
        and rc_show == 0
        and st.get("ExecMainStatus") == "0"
        and st.get("Result") == "success"
        and st.get("ActiveState") == "inactive"
        and st.get("SubState") == "dead"
        and st.get("NRestarts") == "0"
        and procs == []
    )
    V.note("AD1", "service", svc_ok, f"start_rc={rc_start} {err_start} state={st} procs={procs} {show_err}")


def check_ad2(V, tmp_root):
    machine_id, src = read_machine_id()
    if not V.note("AD2", "machine-id", bool(machine_id), f"id={src!r}"):
        return

    os.makedirs(tmp_root, mode=0o755, exist_ok=True)
    os.chmod(tmp_root, 0o755)

    def write_case(name, obj):
        d = os.path.join(tmp_root, name)
        os.makedirs(d, mode=0o755, exist_ok=True)
        p = os.path.join(d, "synthetic.json")
        with open(p, "w", encoding="utf-8") as f:
            json.dump(obj, f)
        os.chmod(p, 0o644)
        return d, p

    # Positive control 1: valid synthetic alsa_volume_lock profile matches cleanly.
    valid_dir, valid_path = write_case("valid", make_synthetic_profile(machine_id))
    rc, out, err = run_cmd([BIN, "--profiles-dir", valid_dir, "--check-profile"])
    V.note(
        "AD2",
        "valid-check",
        rc == 0 and out == "matched=synthetic-vm guard=alsa_volume_lock",
        f"rc={rc} out={out!r} err={err!r}",
    )

    # Positive control 2: running without --check-profile fails cleanly with exit 1
    # and a single clear error line because the matched ALSA card does not exist on the VM.
    rc, out, err = run_cmd([BIN, "--profiles-dir", valid_dir])
    err_lines = [l for l in err.splitlines() if l.strip()]
    clean_fail = (
        rc == 1
        and out == ""
        and len(err_lines) == 1
        and err_lines[0].startswith("rouge-audio-dsp:")
        and "panicked" not in err.lower()
    )
    V.note(
        "AD2",
        "missing-card-fail",
        clean_fail,
        f"rc={rc} out={out!r} err_lines={err_lines!r}",
    )

    # Negative control 1: kernel_guard.kind = "none" -> refused (unguarded hardware refused).
    d_none, _ = write_case(
        "kind-none",
        make_synthetic_profile(machine_id, guard_kind="none"),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_none, "--check-profile"])
    V.note("AD2", "kind-none", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 2: ping_interval_ms >= lease_timeout_ms -> refused.
    d_lease, _ = write_case(
        "bad-lease-timing",
        make_synthetic_profile(
            machine_id,
            ping_interval_ms=250,
            lease_timeout_ms=250,
            poll_timeout_ms=250,
        ),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_lease, "--check-profile"])
    V.note("AD2", "bad-lease-timing", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 3: positive safe_gain_db -> refused.
    d_gain, _ = write_case(
        "pos-gain",
        make_synthetic_profile(machine_id, safe_gain_db=3.0),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_gain, "--check-profile"])
    V.note("AD2", "positive-safe-gain", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 4: unknown JSON field -> refused.
    d_unk, _ = write_case(
        "unknown-field",
        make_synthetic_profile(machine_id, extra={"unexpected_field": True}),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_unk, "--check-profile"])
    V.note("AD2", "unknown-field", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 5: symlinked .json profile -> refused.
    d_sym = os.path.join(tmp_root, "symlink")
    os.makedirs(d_sym, mode=0o755, exist_ok=True)
    os.symlink(valid_path, os.path.join(d_sym, "link.json"))
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_sym, "--check-profile"])
    V.note("AD2", "symlink-profile", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 6: missing required max_gain_db -> refused.
    d_nomax, _ = write_case(
        "missing-max-gain",
        make_synthetic_profile(machine_id, max_gain_db=None),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_nomax, "--check-profile"])
    V.note("AD2", "missing-max-gain", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 7: safe_gain_db > -6.0 -> refused.
    d_shallow, _ = write_case(
        "shallow-safe-gain",
        make_synthetic_profile(machine_id, safe_gain_db=-3.0, max_gain_db=0.0),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_shallow, "--check-profile"])
    V.note("AD2", "shallow-safe-gain", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")


def check_ad3(V, tmp_root):
    # Installed binary: regular file (not symlink), 0755, owned by 0:0, record byte size.
    try:
        st = os.lstat(BIN)
        is_reg = stat.S_ISREG(st.st_mode)
        mode = stat.S_IMODE(st.st_mode)
        bin_ok = is_reg and mode == 0o755 and st.st_uid == 0 and st.st_gid == 0 and st.st_size > 0
        V.note(
            "AD3",
            "binary",
            bin_ok,
            f"path={BIN} regular={is_reg} mode={oct(mode)} owner={st.st_uid}:{st.st_gid} size={st.st_size} bytes",
        )
    except OSError as e:
        V.note("AD3", "binary", False, e)

    # Zero maker profiles installed on generic image.
    found = sorted(
        glob.glob("/usr/share/rouge-audio-dsp/**/*", recursive=True)
        + glob.glob("/usr/share/rouge/variants/*/audio-dsp/**/*", recursive=True)
    )
    V.note("AD3", "no-profiles", found == [], f"profile paths found={found}")

    # Clean up temporary synthetic profile directory and confirm gone.
    shutil.rmtree(tmp_root, ignore_errors=True)
    V.note("AD3", "cleanup", not os.path.exists(tmp_root), f"removed {tmp_root}")


def main():
    V = Verdicts({
        "AD1": ["passwd", "group", "props", "score", "no-dev", "service"],
        "AD2": [
            "machine-id",
            "valid-check",
            "missing-card-fail",
            "kind-none",
            "bad-lease-timing",
            "positive-safe-gain",
            "unknown-field",
            "symlink-profile",
            "missing-max-gain",
            "shallow-safe-gain",
        ],
        "AD3": ["binary", "no-profiles", "cleanup"],
    })
    tmp_root = f"/tmp/ad-test-{os.getpid()}"
    try:
        check_ad1(V)
        check_ad2(V, tmp_root)
    finally:
        check_ad3(V, tmp_root)

    res = V.results(["AD1", "AD2", "AD3"])
    print(json.dumps({"results": res, "carry": {}}))


if __name__ == "__main__":
    main()
