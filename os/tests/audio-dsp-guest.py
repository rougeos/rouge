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


def make_j313_profile(
    *,
    profile_id="j313",
    compatibles=None,
    guard_kind="alsa_signal_path_lease",
    lease_ms=100,
    refresh_interval_ms=30,
    ceiling_db="-30.00",
    hw_buffer_frames=2048,
    include_speaker_switch=True,
    extra=None,
):
    guard = {
        "kind": guard_kind,
        "hw_card_id": "AppleJ313",
        "hw_playback_device": 1,
        "loopback_card_id": "RougeSpkLoop",
        "loopback_capture_device": 1,
        "interface_control": "Speaker Protection Interface",
        "interface_value": "Speaker Protection",
        "lease_control": "Speaker Protection",
        "sleeps_control": "Speaker Protection Sleeps",
        "lease_ms": lease_ms,
        "refresh_interval_ms": refresh_interval_ms,
        "route_control": "Speaker Playback Mux",
        "route_value": "Secondary",
        "crossover_control": "Speaker Protection Crossover",
        "volume_controls": [
            "Left Speaker Playback Volume",
            "Right Speaker Playback Volume",
        ],
        "amp_gain_controls": [
            "Left Amp Gain Volume",
            "Right Amp Gain Volume",
        ],
        "sense_switches": [
            "Left ISENSE Switch",
            "Left VSENSE Switch",
            "Right ISENSE Switch",
            "Right VSENSE Switch",
        ],
    }
    if include_speaker_switch:
        guard["speaker_switch"] = "Speaker Switch"
    prof = {
        "id": profile_id,
        "compatibles": ["apple,j313"] if compatibles is None else compatibles,
        "model_name": "MacBook Air (M1, 2020)",
        "kernel_guard": guard,
        "limiter": {
            "sample_rate_hz": 48000,
            "channels": 2,
            "period_frames": 256,
            "hw_buffer_frames": hw_buffer_frames,
            "ceiling_db": ceiling_db,
            "dc_blocker_hz": 20,
            "idle_release_ms": 500,
        },
    }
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

    # systemctl show hardening properties (I7 backoff restart + I8 narrowed syscalls + prlimit64).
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
        "Restart": "on-failure",
        "RestartUSec": "1s",
        "RestartSteps": "5",
        "RestartMaxDelayUSec": "30s",
        "StartLimitIntervalUSec": "0",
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
        "AD1",
        "props",
        rc == 0 and not mismatches and prlimit_ok,
        f"rc={rc} mismatches={mismatches} prlimit64={prlimit_ok} {err}",
    )

    # systemd-analyze security exposure score <= 1.0.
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

    def write_case(name, obj, filename="synthetic.json"):
        d = os.path.join(tmp_root, name)
        os.makedirs(d, mode=0o755, exist_ok=True)
        p = os.path.join(d, filename)
        with open(p, "w", encoding="utf-8") as f:
            json.dump(obj, f)
        os.chmod(p, 0o644)
        return d, p

    # Positive control 1: valid compiled-bounds j313 profile passes validation cleanly
    # and reports "none" on a non-j313 generic VM (or "matched=j313 ..." if run on j313).
    valid_dir, valid_path = write_case("valid", make_j313_profile(), "j313.json")
    rc, out, err = run_cmd([BIN, "--profiles-dir", valid_dir, "--check-profile"])
    expected_out = "matched=j313 guard=alsa_signal_path_lease" if machine_id == "apple,j313" else "none"
    V.note(
        "AD2",
        "valid-check",
        rc == 0 and out == expected_out,
        f"rc={rc} out={out!r} expected={expected_out!r} err={err!r}",
    )

    # Positive control 2: running without --check-profile on generic VM exits 0 cleanly
    # (no matching machine); if run on apple,j313 without ALSA hardware, exits 1 cleanly.
    rc, out, err = run_cmd([BIN, "--profiles-dir", valid_dir])
    err_lines = [l for l in err.splitlines() if l.strip()]
    if machine_id == "apple,j313":
        run_ok = (
            rc == 1
            and out == ""
            and len(err_lines) == 1
            and err_lines[0].startswith("rouge-audio-dsp:")
            and "panicked" not in err.lower()
        )
    else:
        run_ok = (
            rc == 0
            and out == ""
            and any("no matching speaker protection profile for this machine; exiting" in l for l in err_lines)
        )
    V.note(
        "AD2",
        "non-matching-clean-exit",
        run_ok,
        f"rc={rc} out={out!r} err_lines={err_lines!r}",
    )

    # Negative control 1: unknown model id (S3 compiled-in bounds) -> refused.
    d_unk_id, _ = write_case(
        "unknown-model",
        make_j313_profile(profile_id="synthetic-vm", compatibles=[machine_id]),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_unk_id, "--check-profile"])
    V.note("AD2", "unknown-model", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 2: ceiling louder than compiled -30.00 dB bound (S3) -> refused.
    d_loud, _ = write_case(
        "louder-than-bound",
        make_j313_profile(ceiling_db="-23.00"),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_loud, "--check-profile"])
    V.note("AD2", "louder-than-bound", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 3: family compatible ("apple,t8103") instead of exact model -> refused.
    d_fam, _ = write_case(
        "family-compatible",
        make_j313_profile(compatibles=["apple,t8103"]),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_fam, "--check-profile"])
    V.note("AD2", "family-compatible", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 4: legacy alsa_volume_lock profile (S2 removed) -> refused.
    d_legacy, _ = write_case(
        "legacy-volume-lock",
        {
            "id": "j313",
            "compatibles": ["apple,j313"],
            "model_name": "Legacy",
            "card_id_match": "AppleJ313",
            "kernel_guard": {
                "kind": "alsa_volume_lock",
                "unlock_control": "Speaker Volume Unlock",
                "activity_control": None,
                "unlock_magic": 1515897795,
                "ping_interval_ms": 80,
                "lease_timeout_ms": 250,
                "poll_timeout_ms": 120,
            },
            "safe_gain_db": -20.0,
            "max_gain_db": -11.0,
            "amp_step_db": 0.5,
            "drivers": [{"name": "left", "mixer_volume_control": "Left Speaker Playback Volume"}],
        },
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_legacy, "--check-profile"])
    V.note("AD2", "legacy-volume-lock", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 5: bad lease timing -> refused.
    d_lease, _ = write_case(
        "bad-lease-timing",
        make_j313_profile(lease_ms=80, refresh_interval_ms=45),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_lease, "--check-profile"])
    V.note("AD2", "bad-lease-timing", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 6: unknown JSON field -> refused.
    d_unk, _ = write_case(
        "unknown-field",
        make_j313_profile(extra={"unexpected_field": True}),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_unk, "--check-profile"])
    V.note("AD2", "unknown-field", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 7: symlinked .json profile -> refused.
    d_sym = os.path.join(tmp_root, "symlink")
    os.makedirs(d_sym, mode=0o755, exist_ok=True)
    os.symlink(valid_path, os.path.join(d_sym, "link.json"))
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_sym, "--check-profile"])
    V.note("AD2", "symlink-profile", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 8: missing required speaker_switch -> refused.
    d_nosw, _ = write_case(
        "missing-speaker-switch",
        make_j313_profile(include_speaker_switch=False),
    )
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_nosw, "--check-profile"])
    V.note("AD2", "missing-speaker-switch", rc != 0, f"rc={rc} out={out!r} err={err[-200:]!r}")

    # Negative control 9: duplicate j313 profiles -> refused.
    d_dup, _ = write_case("dup-machine", make_j313_profile(), "a.json")
    write_case("dup-machine", make_j313_profile(), "b.json")
    rc, out, err = run_cmd([BIN, "--profiles-dir", d_dup, "--check-profile"])
    V.note(
        "AD2",
        "duplicate-machine-profile",
        rc != 0 and ("duplicate" in err.lower() or "ambiguous" in err.lower()),
        f"rc={rc} out={out!r} err={err[-200:]!r}",
    )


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
            "non-matching-clean-exit",
            "unknown-model",
            "louder-than-bound",
            "family-compatible",
            "legacy-volume-lock",
            "bad-lease-timing",
            "unknown-field",
            "symlink-profile",
            "missing-speaker-switch",
            "duplicate-machine-profile",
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
