#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""
rouge-hil: Automated Hardware-in-the-Loop (HIL) Regression Suite for Rouge Apple Silicon.

Drives tethered bare-metal EL2 qualification over aura/m1n1 + USB CDC-ACM serial
against external per-board JSON regression baselines (supplied via --baseline,
--baselines-dir, or ROUGE_HIL_BASELINES_DIR).

Zero external dependencies beyond Python 3 stdlib (external aura proxyclient
tools are only invoked during tethered boot, not with --no-boot or
--validate-baseline). Non-destructive by default (RAM-only boot,
apple_sep.keystore_only=1, apple_sep.xart_guard=1).
"""

from __future__ import annotations

import argparse
import glob
import json
import os
import re
import select
import subprocess
import sys
import termios
import time
from dataclasses import asdict, dataclass, field
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[3]
ALL_GATES = [
    "boot",
    "usb_gadget",
    "peripherals",
    "idle_power",
    "display_gpu",
    "sep_security",
    "sleep_s2r",
]

REQUIRED_BASELINE_KEYS = (
    "board",
    "soc",
    "dtb",
    "min_kernel_prefix",
    "expected_cpus_online",
    "native_panel_mode",
    "bootargs",
    "usb_gadget_max_boot_s",
    "power_budget_w",
)

REQUIRED_POWER_BUDGET_KEYS = (
    "display_on_system_max",
    "display_on_soc_max",
    "dpms_off_system_max",
    "dpms_off_soc_max",
)

REQUIRED_SAFETY_BOOTARGS = (
    "apple_sep.keystore_only=1",
    "apple_sep.xart_guard=1",
)

OPTIONAL_STRING_LIST_KEYS = (
    "must_suspend_darts",
    "must_be_off_domains",
    "expected_pci_ids",
    "expected_input_devices",
    "expected_asound_cards",
)

OPTIONAL_BOOL_KEYS = (
    "expect_dwc3_int_ep_quirk",
    "expect_pmgr_misc_idle",
)


@dataclass
class CheckResult:
    name: str
    passed: bool
    detail: str
    value: Any = None


@dataclass
class GateResult:
    gate: str
    passed: bool
    duration_s: float
    checks: list[CheckResult] = field(default_factory=list)


def _is_number(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def validate_baseline(data: Any) -> list[str]:
    """Validate an external baseline dict against schema and safety invariants."""
    errors: list[str] = []
    if not isinstance(data, dict):
        return ["baseline root must be a JSON object"]

    for key in REQUIRED_BASELINE_KEYS:
        if key not in data:
            errors.append(f"missing required key: {key}")

    string_keys = (
        "board",
        "soc",
        "dtb",
        "min_kernel_prefix",
        "expected_cpus_online",
        "native_panel_mode",
        "bootargs",
    )
    for key in string_keys:
        if key in data:
            val = data[key]
            if not isinstance(val, str) or not val.strip():
                errors.append(f"{key} must be a non-empty string")

    if isinstance(data.get("dtb"), str) and data["dtb"].strip():
        dtb = data["dtb"]
        if dtb.startswith("/") or ".." in Path(dtb).parts:
            errors.append("dtb must be a relative path without '..' segments")

    if isinstance(data.get("bootargs"), str):
        tokens = set(data["bootargs"].split())
        for flag in REQUIRED_SAFETY_BOOTARGS:
            if flag not in tokens:
                errors.append(f"bootargs must include non-destructive safety flag {flag!r}")

    if "usb_gadget_max_boot_s" in data:
        val = data["usb_gadget_max_boot_s"]
        if not _is_number(val) or float(val) <= 0:
            errors.append("usb_gadget_max_boot_s must be a positive number")

    if "power_budget_w" in data:
        pb = data["power_budget_w"]
        if not isinstance(pb, dict):
            errors.append("power_budget_w must be a JSON object")
        else:
            valid_pb = True
            for pkey in REQUIRED_POWER_BUDGET_KEYS:
                if pkey not in pb:
                    errors.append(f"power_budget_w missing required key: {pkey}")
                    valid_pb = False
                elif not _is_number(pb[pkey]) or float(pb[pkey]) <= 0:
                    errors.append(f"power_budget_w.{pkey} must be a positive number")
                    valid_pb = False
            if valid_pb:
                disp_sys = float(pb["display_on_system_max"])
                disp_soc = float(pb["display_on_soc_max"])
                off_sys = float(pb["dpms_off_system_max"])
                off_soc = float(pb["dpms_off_soc_max"])
                if not (off_sys < disp_sys):
                    errors.append(
                        "power_budget_w.dpms_off_system_max must be strictly less than "
                        "power_budget_w.display_on_system_max"
                    )
                if off_soc > disp_soc:
                    errors.append(
                        "power_budget_w.dpms_off_soc_max must be <= "
                        "power_budget_w.display_on_soc_max"
                    )
                if disp_soc > disp_sys:
                    errors.append(
                        "power_budget_w.display_on_soc_max must be <= "
                        "power_budget_w.display_on_system_max"
                    )
                if off_soc > off_sys:
                    errors.append(
                        "power_budget_w.dpms_off_soc_max must be <= "
                        "power_budget_w.dpms_off_system_max"
                    )

    for key in OPTIONAL_STRING_LIST_KEYS:
        if key in data:
            val = data[key]
            if not isinstance(val, list) or not all(isinstance(x, str) and x.strip() for x in val):
                errors.append(f"{key} must be a list of non-empty strings")

    for key in OPTIONAL_BOOL_KEYS:
        if key in data and not isinstance(data[key], bool):
            errors.append(f"{key} must be a boolean")

    if "min_usb4_domains" in data:
        val = data["min_usb4_domains"]
        if isinstance(val, bool) or not isinstance(val, int) or val < 0:
            errors.append("min_usb4_domains must be a non-negative integer")

    return errors


class SerialTarget:
    """Line-paced raw USB CDC-ACM console client for /dev/cu.usbmodemROUGEEL2*."""

    def __init__(self, device_glob: str = "/dev/cu.usbmodemROUGEEL2*"):
        self.device_glob = device_glob
        self.fd: int | None = None
        self.device: str | None = None

    def wait_device(self, timeout: float = 35.0) -> str:
        t0 = time.time()
        while time.time() - t0 < timeout:
            devs = sorted(glob.glob(self.device_glob))
            if devs:
                return devs[0]
            time.sleep(0.25)
        raise TimeoutError(f"Timed out waiting for {self.device_glob}")

    def connect(self, timeout: float = 35.0) -> str:
        self.close()
        dev = self.wait_device(timeout)
        fd = os.open(dev, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
        attrs = termios.tcgetattr(fd)
        attrs[0] = 0
        attrs[1] = 0
        attrs[2] = (
            (attrs[2] & ~(termios.CSIZE | termios.PARENB))
            | termios.CS8
            | termios.CLOCAL
            | termios.CREAD
        )
        attrs[3] = 0
        termios.tcsetattr(fd, termios.TCSANOW, attrs)
        self.fd = fd
        self.device = dev
        self._drain(0.3)
        return dev

    def close(self) -> None:
        if self.fd is not None:
            try:
                os.close(self.fd)
            except OSError:
                pass
            self.fd = None

    def _drain(self, wait: float = 0.3) -> str:
        assert self.fd is not None
        out = bytearray()
        end = time.time() + wait
        while time.time() < end:
            r, _, _ = select.select([self.fd], [], [], max(0.05, end - time.time()))
            if not r:
                continue
            try:
                chunk = os.read(self.fd, 4096)
                if chunk:
                    out.extend(chunk)
            except BlockingIOError:
                pass
        return out.decode("utf-8", "replace")

    def run(self, commands: list[str], timeout: float = 15.0) -> str:
        if self.fd is None:
            self.connect()
        assert self.fd is not None
        self._drain(0.15)
        token = f"{int(time.time() * 1000) % 1000000}"
        marker = f"__HIL_DONE_{token}__"
        # Split the echoed marker across shell quotes so TTY echo never matches the output marker.
        marker_cmd = f'echo "__HIL_""DONE_{token}__"'
        buf = ""
        for cmd in commands + [marker_cmd]:
            os.write(self.fd, (cmd + "\n").encode())
            buf += self._drain(0.15)
        end = time.time() + timeout
        while time.time() < end and marker not in buf:
            buf += self._drain(0.2)
        if marker not in buf:
            raise TimeoutError(f"Command timed out waiting for {marker}; tail={buf[-300:]!r}")
        return buf.split(marker)[0]

    def send_raw(self, text: str) -> None:
        assert self.fd is not None
        os.write(self.fd, text.encode())


def wait_bootloader(timeout: float = 35.0) -> str:
    t0 = time.time()
    while time.time() - t0 < timeout:
        devs = sorted(d for d in glob.glob("/dev/cu.usbmodem*") if "ROUGEEL2" not in d)
        if devs:
            return devs[0]
        time.sleep(0.5)
    raise TimeoutError(
        f"Timed out waiting for bootloader USB proxy; devs={glob.glob('/dev/cu.usbmodem*')}"
    )


def boot_target(
    bundle_dir: Path,
    aura_bin: Path,
    dtb_rel: str,
    initrd_path: Path,
    bootargs: str,
    proxy_python: Path,
    aura_tools: Path,
) -> tuple[float, str]:
    chainload_py = aura_tools / "chainload.py"
    linux_py = aura_tools / "linux.py"
    for label, path in (
        ("proxy python", proxy_python),
        ("aura binary", aura_bin),
        ("aura chainload.py", chainload_py),
        ("aura linux.py", linux_py),
    ):
        if not path.exists():
            raise FileNotFoundError(f"Missing {label}: {path}")

    # If target is already running Linux ROUGEEL2, cleanly reboot it to bootloader first.
    if glob.glob("/dev/cu.usbmodemROUGEEL2*"):
        st = SerialTarget()
        st.connect(timeout=5.0)
        st.send_raw("modprobe macsmc_reboot 2>/dev/null; sync; reboot -f\n")
        time.sleep(0.5)
        st.close()

    dev = wait_bootloader(35.0)
    time.sleep(1.0)
    env = os.environ.copy()
    env["AURADEVICE"] = dev

    r = subprocess.run(
        [str(proxy_python), str(chainload_py), "-r", str(aura_bin)],
        env=env,
        text=True,
        capture_output=True,
    )
    if r.returncode != 0:
        raise RuntimeError(f"aura chainload failed:\n{r.stdout}\n{r.stderr}")

    time.sleep(1.5)
    dev = wait_bootloader(20.0)
    env["AURADEVICE"] = dev

    img = bundle_dir / "Image"
    dtb = bundle_dir / dtb_rel
    r = subprocess.run(
        [
            str(proxy_python),
            str(linux_py),
            "--compression",
            "none",
            "-b",
            bootargs,
            str(img),
            str(dtb),
            str(initrd_path),
        ],
        env=env,
        text=True,
        capture_output=True,
    )
    if "Preparing to boot kernel" not in r.stdout:
        raise RuntimeError(f"aura linux.py boot failed:\n{r.stdout[-1200:]}\n{r.stderr[-600:]}")

    t0 = time.time()
    SerialTarget().wait_device(timeout=35.0)
    boot_s = time.time() - t0
    time.sleep(1.5)
    return boot_s, r.stdout


def parse_kv(output: str) -> dict[str, str]:
    kv: dict[str, str] = {}
    for line in output.splitlines():
        line = line.strip()
        if "=" in line and not line.startswith(("el2-", "# ", "> ", "echo ")):
            k, v = line.split("=", 1)
            k = k.strip()
            if re.match(r"^[A-Za-z0-9_.\-/ ]+$", k):
                kv[k] = v.strip()
    return kv


def gate_boot(st: SerialTarget, baseline: dict[str, Any], bundle_dir: Path | None) -> GateResult:
    t0 = time.time()
    checks: list[CheckResult] = []
    out = st.run([
        "echo KERNEL=$(uname -r)",
        "echo TAINT=$(cat /proc/sys/kernel/tainted)",
        "echo CPUS=$(cat /sys/devices/system/cpu/online)",
        "echo EL2=$(dmesg | grep -c 'started at EL2')",
        "echo BAD_LOGS=$(dmesg | grep -cE 'WARNING:|BUG:|Oops:|Call Trace:|Kernel panic')",
        "echo PAGESZ=$(getconf PAGESIZE 2>/dev/null || echo 16384)",
    ])
    kv = parse_kv(out)
    kver = kv.get("KERNEL", "")
    checks.append(
        CheckResult("kernel_release", baseline["min_kernel_prefix"] in kver, f"uname -r = {kver}", kver)
    )
    checks.append(
        CheckResult("tainted_zero", kv.get("TAINT") == "0", f"tainted = {kv.get('TAINT')}", kv.get("TAINT"))
    )
    checks.append(
        CheckResult("el2_boot", int(kv.get("EL2", "0")) >= 1, f"EL2 matches = {kv.get('EL2')}", kv.get("EL2"))
    )
    checks.append(
        CheckResult(
            "cpus_online",
            kv.get("CPUS") == baseline["expected_cpus_online"],
            f"online = {kv.get('CPUS')}",
            kv.get("CPUS"),
        )
    )
    checks.append(
        CheckResult(
            "zero_kernel_oops_warn",
            kv.get("BAD_LOGS") == "0",
            f"warnings/bugs = {kv.get('BAD_LOGS')}",
            kv.get("BAD_LOGS"),
        )
    )

    kcheck = REPO_ROOT / "os/tools/kernel-check"
    if bundle_dir and kcheck.exists():
        r = subprocess.run([str(kcheck), str(bundle_dir / "Image")], text=True, capture_output=True)
        detail = r.stdout.strip().splitlines()[-1] if r.stdout.strip() else r.stderr.strip()
        checks.append(CheckResult("rouge_kernel_check", r.returncode == 0, detail))

    return GateResult("boot", all(c.passed for c in checks), round(time.time() - t0, 2), checks)


def gate_usb_gadget(
    st: SerialTarget, baseline: dict[str, Any], boot_latency_s: float | None
) -> GateResult:
    t0 = time.time()
    checks: list[CheckResult] = []
    if boot_latency_s is not None:
        max_s = float(baseline["usb_gadget_max_boot_s"])
        checks.append(
            CheckResult(
                "usb_gadget_enum_latency",
                boot_latency_s <= max_s,
                f"{boot_latency_s:.1f}s (limit <= {max_s}s)",
                round(boot_latency_s, 2),
            )
        )
    out = st.run([
        "modprobe thunderbolt_apple 2>/dev/null; sleep 1",
        "echo DWC3_QUIRK=$(dmesg | grep -c 'int_ep_as_bulk=1')",
        "echo TB_DOMAINS=$(ls -1 /sys/bus/thunderbolt/devices/ 2>/dev/null | grep -c '^domain')",
    ])
    kv = parse_kv(out)
    if baseline.get("expect_dwc3_int_ep_quirk", False):
        checks.append(
            CheckResult(
                "dwc3_int_ep_quirk",
                int(kv.get("DWC3_QUIRK", "0")) >= 1,
                f"matches = {kv.get('DWC3_QUIRK')}",
            )
        )
    min_tb = int(baseline.get("min_usb4_domains", 2))
    tb_cnt = int(kv.get("TB_DOMAINS", "0"))
    checks.append(
        CheckResult("usb4_domains", tb_cnt >= min_tb, f"{tb_cnt} domains (min {min_tb})", tb_cnt)
    )
    return GateResult("usb_gadget", all(c.passed for c in checks), round(time.time() - t0, 2), checks)


def gate_idle_power(st: SerialTarget, baseline: dict[str, Any]) -> GateResult:
    t0 = time.time()
    checks: list[CheckResult] = []

    out = st.run(
        [
            "modprobe apple-isp 2>/dev/null || true",
            "sleep 4",
            "for c in /sys/devices/system/cpu/cpufreq/policy*; do echo GOV_$(basename $c)=$(cat $c/scaling_governor); done",
            "for d in /sys/bus/platform/drivers/apple-dart/*iommu*; do echo DART_$(basename $d)=$(cat $d/power/runtime_status); done",
            "for p in /sys/class/hwmon/hwmon*/power*_input; do [ -e $p ] && echo PWR_ON_$(cat ${p%_input}_label 2>/dev/null | tr ' ' '_')=$(cat $p); done",
            "echo PMGR_MISC_START",
            "cat /sys/kernel/debug/apple-pmgr-misc-*/* 2>/dev/null || cat /sys/kernel/debug/apple-pmgr-misc-* 2>/dev/null",
            "echo PMGR_MISC_END",
            "echo GENPD_START",
            "cat /sys/kernel/debug/pm_genpd/pm_genpd_summary 2>/dev/null",
            "echo GENPD_END",
        ],
        timeout=18.0,
    )
    kv = parse_kv(out)

    gov_entries = {k: v for k, v in sorted(kv.items()) if k.startswith("GOV_policy")}
    gov_ok = bool(gov_entries) and all(v == "schedutil" for v in gov_entries.values())
    gov_detail = (
        " ".join(f"{k.removeprefix('GOV_')}={v}" for k, v in gov_entries.items())
        or "no cpufreq policies found"
    )
    checks.append(CheckResult("cpufreq_schedutil_default", gov_ok, gov_detail))

    for dart in baseline.get("must_suspend_darts", []):
        val = kv.get(f"DART_{dart}", "missing")
        checks.append(CheckResult(f"dart_suspended_{dart}", val == "suspended", f"{dart} = {val}", val))

    # Verify unbound power domains report off in pm_genpd_summary.
    genpd_block = out.split("GENPD_START")[-1].split("GENPD_END")[0]
    for dom in baseline.get("must_be_off_domains", []):
        m = re.search(rf"^\s*{re.escape(dom)}\s+(\S+)", genpd_block, re.MULTILINE)
        state = m.group(1) if m else "missing"
        checks.append(CheckResult(f"pmgr_off_{dom}", state.startswith("off"), f"{dom} = {state}", state))

    # Measure display-active power via hwmon.
    sys_on_uw = int(kv.get("PWR_ON_Total_System_Power", "0"))
    soc_on_uw = int(kv.get("PWR_ON_SoC_PMVC", "0"))
    sys_on_w = sys_on_uw / 1e6
    soc_on_w = soc_on_uw / 1e6
    if sys_on_uw > 0:
        max_on = float(baseline["power_budget_w"]["display_on_system_max"])
        checks.append(
            CheckResult(
                "power_display_on_system",
                sys_on_w <= max_on,
                f"{sys_on_w:.3f} W (limit <= {max_on:.3f} W)",
                round(sys_on_w, 3),
            )
        )
    if soc_on_uw > 0:
        max_soc_on = float(baseline["power_budget_w"]["display_on_soc_max"])
        checks.append(
            CheckResult(
                "power_display_on_soc",
                soc_on_w <= max_soc_on,
                f"{soc_on_w:.3f} W (limit <= {max_soc_on:.3f} W)",
                round(soc_on_w, 3),
            )
        )

    # Measure DPMS-blanked power and idle tier after readings settle.
    out_off = st.run(
        [
            "echo 4 > /sys/class/graphics/fb0/blank",
            "sleep 6",
            "for p in /sys/class/hwmon/hwmon*/power*_input; do [ -e $p ] && echo PWR_OFF_$(cat ${p%_input}_label 2>/dev/null | tr ' ' '_')=$(cat $p); done",
            "cat /sys/kernel/debug/apple-pmgr-misc-*/* 2>/dev/null | grep -E 'tier=|voter\\[' || true",
            "echo 0 > /sys/class/graphics/fb0/blank",
            "sleep 1",
        ],
        timeout=20.0,
    )
    kv_off = parse_kv(out_off)
    sys_off_uw = int(kv_off.get("PWR_OFF_Total_System_Power", "0"))
    soc_off_uw = int(kv_off.get("PWR_OFF_SoC_PMVC", "0"))
    sys_off_w = sys_off_uw / 1e6
    soc_off_w = soc_off_uw / 1e6
    if sys_off_uw > 0:
        max_off = float(baseline["power_budget_w"]["dpms_off_system_max"])
        checks.append(
            CheckResult(
                "power_dpms_off_system",
                sys_off_w <= max_off,
                f"{sys_off_w:.3f} W (limit <= {max_off:.3f} W)",
                round(sys_off_w, 3),
            )
        )
    if soc_off_uw > 0:
        max_soc_off = float(baseline["power_budget_w"]["dpms_off_soc_max"])
        checks.append(
            CheckResult(
                "power_dpms_off_soc",
                soc_off_w <= max_soc_off,
                f"{soc_off_w:.3f} W (limit <= {max_soc_off:.3f} W)",
                round(soc_off_w, 3),
            )
        )

    if baseline.get("expect_pmgr_misc_idle", True):
        idle_ok = "tier=idle" in out_off or "tier=idle" in out
        checks.append(
            CheckResult(
                "apple_pmgr_misc_idle_tier",
                idle_ok,
                "tier=idle reached" if idle_ok else "tier=idle NOT reached",
            )
        )

    return GateResult("idle_power", all(c.passed for c in checks), round(time.time() - t0, 2), checks)


def gate_display_gpu(st: SerialTarget, baseline: dict[str, Any], expect_5k: bool) -> GateResult:
    t0 = time.time()
    checks: list[CheckResult] = []
    out = st.run([
        "echo GPU_INIT=$(dmesg | grep -c 'Initialized aurora')",
        "echo BL_MAX=$(cat /sys/class/backlight/apple-panel-bl/max_brightness 2>/dev/null || echo 0)",
        "echo MODES=$(cat /sys/class/drm/card*-eDP-*/modes /sys/class/drm/card*-DP-*/modes 2>/dev/null | tr '\\n' ',')",
    ])
    kv = parse_kv(out)
    checks.append(
        CheckResult("aurora_gpu_drm_init", int(kv.get("GPU_INIT", "0")) >= 1, f"matches = {kv.get('GPU_INIT')}")
    )
    checks.append(
        CheckResult("panel_backlight", int(kv.get("BL_MAX", "0")) > 0, f"max_brightness = {kv.get('BL_MAX')}")
    )
    modes = kv.get("MODES", "")
    native_mode = baseline["native_panel_mode"]
    checks.append(
        CheckResult("internal_panel_mode", native_mode in modes, f"expected {native_mode} in {modes[:120]}")
    )
    if expect_5k:
        checks.append(
            CheckResult("external_5k_mode", "5120x2880" in modes, f"expected 5120x2880 in {modes[:160]}")
        )
    return GateResult("display_gpu", all(c.passed for c in checks), round(time.time() - t0, 2), checks)


def gate_sleep_s2r(st: SerialTarget, baseline: dict[str, Any], s2r_cycles: int) -> GateResult:
    t0 = time.time()
    checks: list[CheckResult] = []
    out = st.run([
        "echo MEM_SLEEP=$(cat /sys/power/mem_sleep)",
        "echo RTC_DEV=$(grep -l apple-pmu-rtc /sys/class/rtc/rtc*/name 2>/dev/null | head -n1 | sed 's|/name||')",
    ])
    kv = parse_kv(out)
    mem_sleep = kv.get("MEM_SLEEP", "")
    rtc_dev = kv.get("RTC_DEV", "/sys/class/rtc/rtc1")
    checks.append(
        CheckResult(
            "mem_sleep_deep_available",
            "[deep]" in mem_sleep or "deep" in mem_sleep,
            f"mem_sleep = {mem_sleep}",
            mem_sleep,
        )
    )

    # 1) s2idle cycle
    st.run([
        "echo s2idle > /sys/power/mem_sleep",
        f"echo 0 > {rtc_dev}/wakealarm",
        f"echo +5 > {rtc_dev}/wakealarm",
    ])
    st.send_raw("echo mem > /sys/power/state\n")
    time.sleep(1.5)
    st.close()
    try:
        st.connect(timeout=25.0)
        time.sleep(1.0)
        post = parse_kv(
            st.run([
                "echo SUCC=$(cat /sys/power/suspend_stats/success)",
                "echo FAIL=$(cat /sys/power/suspend_stats/fail)",
                "echo TAINT=$(cat /proc/sys/kernel/tainted)",
                "echo RNG=$(hexdump -n 8 -e '8/1 \"%02x\"' /dev/hwrng 2>/dev/null)",
            ])
        )
        s2idle_ok = (
            int(post.get("SUCC", "0")) >= 1
            and post.get("FAIL") == "0"
            and post.get("TAINT") == "0"
            and len(post.get("RNG", "")) == 16
        )
        checks.append(
            CheckResult(
                "s2idle_cycle",
                s2idle_ok,
                f"succ={post.get('SUCC')} fail={post.get('FAIL')} taint={post.get('TAINT')} rng={post.get('RNG')}",
            )
        )
    except Exception as e:
        checks.append(CheckResult("s2idle_cycle", False, f"s2idle reconnect failed: {e}"))
        return GateResult("sleep_s2r", False, round(time.time() - t0, 2), checks)

    # 2) Bare-metal mem_sleep=deep (S2R) cycles
    if "deep" in mem_sleep and s2r_cycles > 0:
        for cycle in range(1, s2r_cycles + 1):
            st.run([
                "echo deep > /sys/power/mem_sleep",
                f"echo 0 > {rtc_dev}/wakealarm",
                f"echo +6 > {rtc_dev}/wakealarm",
            ])
            st.send_raw("echo mem > /sys/power/state\n")
            time.sleep(1.5)
            st.close()
            try:
                st.connect(timeout=25.0)
                time.sleep(1.5)
                post = parse_kv(
                    st.run([
                        "echo SUCC=$(cat /sys/power/suspend_stats/success)",
                        "echo FAIL=$(cat /sys/power/suspend_stats/fail)",
                        "echo TAINT=$(cat /proc/sys/kernel/tainted)",
                        "echo CPUS=$(cat /sys/devices/system/cpu/online)",
                        "echo S2R_RESUMES=$(dmesg | grep -c 'back from sleep, boot object resumes')",
                        "echo L1SS_WARNS=$(dmesg | grep -c 'failed to restore PCIe L1SS after sleep')",
                        "echo PCI_POST=$(for p in /sys/bus/pci/devices/*; do [ -e $p ] && echo -n $(cat $p/vendor):$(cat $p/device),; done)",
                        "echo RNG=$(hexdump -n 8 -e '8/1 \"%02x\"' /dev/hwrng 2>/dev/null)",
                    ])
                )
                pci_post = post.get("PCI_POST", "")
                pci_ok = all(pid in pci_post for pid in baseline.get("expected_pci_ids", []))
                l1ss_warns = int(post.get("L1SS_WARNS", "0"))
                ok = (
                    post.get("FAIL") == "0"
                    and post.get("TAINT") == "0"
                    and post.get("CPUS") == baseline["expected_cpus_online"]
                    and int(post.get("S2R_RESUMES", "0")) >= cycle
                    and l1ss_warns == 0
                    and pci_ok
                    and len(post.get("RNG", "")) == 16
                )
                checks.append(
                    CheckResult(
                        f"s2r_deep_cycle_{cycle}",
                        ok,
                        (
                            f"succ={post.get('SUCC')} fail={post.get('FAIL')} "
                            f"s2r_resumes={post.get('S2R_RESUMES')} l1ss_warns={l1ss_warns} "
                            f"cpus={post.get('CPUS')} pci_ok={pci_ok} rng={post.get('RNG')}"
                        ),
                    )
                )
            except Exception as e:
                checks.append(
                    CheckResult(
                        f"s2r_deep_cycle_{cycle}",
                        False,
                        f"S2R deep wake failed (did it cold-boot?): {e}",
                    )
                )
                break

    return GateResult("sleep_s2r", all(c.passed for c in checks), round(time.time() - t0, 2), checks)


def gate_sep_security(st: SerialTarget, baseline: dict[str, Any]) -> GateResult:
    t0 = time.time()
    checks: list[CheckResult] = []
    out = st.run([
        "echo SEP_READY=$(dmesg | grep -c 'key store open')",
        "echo XART_CLEAN=$(dmesg | grep -c '0 malformed, 0 duplicate')",
        "echo TRUSTED_SEP=$(dmesg | grep -c \"source 'applesep' registered\")",
        "echo RNG=$(hexdump -n 16 -e '16/1 \"%02x\"' /dev/hwrng 2>/dev/null)",
        "/usr/libexec/rouge/variants/apple/machine-secret probe >/tmp/ms.out 2>/tmp/ms.err; echo MS_PROBE_RC=$?; echo MS_PROBE_ERR=$(cat /tmp/ms.err | tr '\\n' ' ')",
        "echo MS_DESCRIBE_START",
        "/usr/libexec/rouge/variants/apple/machine-secret describe 2>/dev/null || true",
        "echo MS_DESCRIBE_END",
    ])
    kv = parse_kv(out)
    checks.append(
        CheckResult("sep_keystore_open", int(kv.get("SEP_READY", "0")) >= 1, f"matches = {kv.get('SEP_READY')}")
    )
    checks.append(
        CheckResult(
            "sep_xart_zero_errors", int(kv.get("XART_CLEAN", "0")) >= 1, f"matches = {kv.get('XART_CLEAN')}"
        )
    )
    checks.append(
        CheckResult(
            "trusted_keys_applesep",
            int(kv.get("TRUSTED_SEP", "0")) >= 1,
            f"matches = {kv.get('TRUSTED_SEP')}",
        )
    )
    rng = kv.get("RNG", "")
    checks.append(
        CheckResult("sep_hwrng_entropy", len(rng) == 32 and rng != "0" * 32, f"16B sample = {rng}")
    )
    # In non-destructive RAM boot, probe must succeed or fail-closed with RC=2 refusing ephemeral state.
    probe_rc = kv.get("MS_PROBE_RC", "")
    probe_err = kv.get("MS_PROBE_ERR", "")
    probe_ok = (probe_rc == "0") or (
        probe_rc == "2" and "refusing ephemeral or mismatched state" in probe_err
    )
    checks.append(CheckResult("machine_secret_probe_guard", probe_ok, f"rc={probe_rc} ({probe_err[:90]})"))
    desc = out.split("MS_DESCRIBE_START")[-1].split("MS_DESCRIBE_END")[0]
    req_keys = (
        "machine-bound=yes",
        "boot-state=",
        "survives-os-update=yes",
        "cleared-by=",
        "answers-in-initramfs=",
        "backend=apple-sep",
    )
    missing = [k for k in req_keys if k not in desc]
    checks.append(
        CheckResult(
            "machine_secret_describe",
            not missing,
            "all 6 contract keys present" if not missing else f"missing: {missing}",
        )
    )
    return GateResult("sep_security", all(c.passed for c in checks), round(time.time() - t0, 2), checks)


def gate_peripherals(st: SerialTarget, baseline: dict[str, Any]) -> GateResult:
    t0 = time.time()
    checks: list[CheckResult] = []
    out = st.run(
        [
            "for m in gpio_macsmc macsmc_power macsmc_input macsmc_reboot hid_magicmouse apple_pmp_thermal; do modprobe $m 2>/dev/null; done",
            "sleep 1",
            "for p in /sys/bus/pci/devices/*; do [ -e $p/power/control ] && echo auto > $p/power/control 2>/dev/null; done",
            "echo BAT_CAP=$(cat /sys/class/power_supply/macsmc-battery/capacity 2>/dev/null || echo missing)",
            "echo SOC_TEMP=$(cat /sys/class/thermal/thermal_zone0/temp 2>/dev/null || echo 0)",
            "echo INPUTS=$(grep '^N:' /proc/bus/input/devices | tr '\\n' ';')",
            "echo PCI_DEVS=$(for p in /sys/bus/pci/devices/*; do [ -e $p ] && echo -n $(cat $p/vendor):$(cat $p/device),; done)",
            "echo NVME_PRESENT=$(ls -1 /dev/nvme* 2>/dev/null | head -n1)",
            "echo ASOUND_CARDS=$(cat /proc/asound/cards 2>/dev/null | tr '\\n' ';')",
        ],
        timeout=15.0,
    )
    kv = parse_kv(out)
    checks.append(
        CheckResult("macsmc_battery", kv.get("BAT_CAP", "").isdigit(), f"capacity = {kv.get('BAT_CAP')}%")
    )
    temp = int(kv.get("SOC_TEMP", "0")) if kv.get("SOC_TEMP", "").isdigit() else 0
    checks.append(CheckResult("soc_thermal_zone", 5000 <= temp <= 105000, f"temp = {temp / 1000:.1f} C", temp))
    inputs = kv.get("INPUTS", "")
    for expected in baseline.get("expected_input_devices", []):
        checks.append(
            CheckResult(
                f"input_{expected.lower().replace(' ', '_')}",
                expected in inputs,
                f"looking for {expected!r}",
            )
        )
    pci_devs = kv.get("PCI_DEVS", "")
    for expected_pci in baseline.get("expected_pci_ids", []):
        checks.append(CheckResult(f"pci_{expected_pci}", expected_pci in pci_devs, f"pci={pci_devs}"))
    checks.append(
        CheckResult("nvme_device", bool(kv.get("NVME_PRESENT")), f"nvme = {kv.get('NVME_PRESENT')}")
    )
    asound_cards = kv.get("ASOUND_CARDS", "")
    for expected_card in baseline.get("expected_asound_cards", []):
        checks.append(
            CheckResult(
                f"audio_card_{expected_card.lower()}",
                expected_card in asound_cards,
                f"looking for {expected_card!r}",
            )
        )
    return GateResult("peripherals", all(c.passed for c in checks), round(time.time() - t0, 2), checks)


def _load_json_file(path: Path) -> tuple[Any, str | None]:
    if not path.is_file():
        return None, f"Baseline file not found: {path}"
    try:
        return json.loads(path.read_text(encoding="utf-8")), None
    except (OSError, json.JSONDecodeError) as exc:
        return None, f"Failed to read/parse baseline {path}: {exc}"


def _resolve_env_path(cli_value: Path | None, env_var: str) -> Path | None:
    if cli_value is not None:
        return cli_value
    raw = os.environ.get(env_var)
    if raw:
        return Path(raw)
    return None


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        description="Rouge Apple Silicon Hardware-in-the-Loop Regression Suite"
    )
    ap.add_argument(
        "--board",
        default=None,
        help="Target board profile identifier (required when using --baselines-dir without --baseline)",
    )
    ap.add_argument(
        "--baseline",
        type=Path,
        default=None,
        help="Path to an external JSON baseline file",
    )
    ap.add_argument(
        "--baselines-dir",
        type=Path,
        default=None,
        help="Directory containing external <board>.json baselines (or set ROUGE_HIL_BASELINES_DIR)",
    )
    ap.add_argument(
        "--validate-baseline",
        type=Path,
        default=None,
        help="Validate an external baseline JSON file offline and exit without accessing hardware",
    )
    ap.add_argument(
        "--bundle",
        type=Path,
        default=None,
        help="Path to staged kernel bundle (Image, dtbs/, ramfs) for tethered boot and kernel-check",
    )
    ap.add_argument("--initrd", type=Path, default=None, help="Override initramfs .cpio.gz path")
    ap.add_argument(
        "--aura",
        type=Path,
        default=None,
        help="Path to aura/m1n1 binary for tethered boot (or set ROUGE_HIL_AURA_BIN)",
    )
    ap.add_argument(
        "--proxy-python",
        type=Path,
        default=None,
        help="Path to Python interpreter for aura proxyclient tools (or set ROUGE_HIL_PROXY_PYTHON)",
    )
    ap.add_argument(
        "--aura-tools",
        type=Path,
        default=None,
        help="Path to aura proxyclient tools directory (or set ROUGE_HIL_AURA_TOOLS)",
    )
    ap.add_argument(
        "--gates",
        default="all",
        help=f"Comma-separated gates or 'all' ({','.join(ALL_GATES)})",
    )
    ap.add_argument("--s2r-cycles", type=int, default=2, help="Number of mem_sleep=deep S2R cycles")
    ap.add_argument(
        "--expect-5k",
        action="store_true",
        help="Require external 5120x2880 display mode",
    )
    ap.add_argument(
        "--no-boot",
        action="store_true",
        help="Attach to an already-running ROUGEEL2 target without rebooting",
    )
    ap.add_argument(
        "--reboot-after",
        action="store_true",
        help="Reboot target back to bootloader after suite completes",
    )
    ap.add_argument("--report", type=Path, default=None, help="Write full JSON qualification report to file")
    args = ap.parse_args(argv)

    if args.validate_baseline is not None:
        data, err = _load_json_file(args.validate_baseline)
        if err is not None:
            print(f"ERROR: {err}", file=sys.stderr)
            return 2
        errors = validate_baseline(data)
        if errors:
            print(f"INVALID baseline {args.validate_baseline}:", file=sys.stderr)
            for item in errors:
                print(f"  - {item}", file=sys.stderr)
            return 1
        print(f"[rouge-hil] Baseline OK: {args.validate_baseline} (board={data['board']})")
        return 0

    selected_gates = (
        list(ALL_GATES)
        if args.gates == "all"
        else [g.strip() for g in args.gates.split(",") if g.strip()]
    )
    if not selected_gates:
        print(f"ERROR: no gates selected; valid: {ALL_GATES}", file=sys.stderr)
        return 2
    for g in selected_gates:
        if g not in ALL_GATES:
            print(f"ERROR: unknown gate {g!r}; valid: {ALL_GATES}", file=sys.stderr)
            return 2

    if args.baseline is not None:
        baseline_path = args.baseline
    else:
        baselines_dir = _resolve_env_path(args.baselines_dir, "ROUGE_HIL_BASELINES_DIR")
        if baselines_dir is None:
            print(
                "ERROR: no external baseline configured. Pass --baseline <file>, "
                "--baselines-dir <dir>, or set ROUGE_HIL_BASELINES_DIR.",
                file=sys.stderr,
            )
            return 2
        if not args.board:
            print(
                "ERROR: --board is required when resolving a baseline from "
                "--baselines-dir / ROUGE_HIL_BASELINES_DIR.",
                file=sys.stderr,
            )
            return 2
        baseline_path = baselines_dir / f"{args.board}.json"

    baseline, load_err = _load_json_file(baseline_path)
    if load_err is not None:
        print(f"ERROR: {load_err}", file=sys.stderr)
        return 2
    validation_errors = validate_baseline(baseline)
    if validation_errors:
        print(f"ERROR: invalid baseline {baseline_path}:", file=sys.stderr)
        for item in validation_errors:
            print(f"  - {item}", file=sys.stderr)
        return 2

    board = args.board or baseline["board"]

    boot_latency_s: float | None = None
    if not args.no_boot:
        if args.bundle is None:
            print("ERROR: --bundle is required unless --no-boot is set.", file=sys.stderr)
            return 2
        initrd = args.initrd
        if initrd is None:
            ramfs = sorted(args.bundle.glob("*-ramfs.cpio.gz"))
            if not ramfs:
                print(f"ERROR: no *-ramfs.cpio.gz found in {args.bundle}; pass --initrd", file=sys.stderr)
                return 2
            initrd = ramfs[-1]

        aura_bin = _resolve_env_path(args.aura, "ROUGE_HIL_AURA_BIN")
        proxy_python = _resolve_env_path(args.proxy_python, "ROUGE_HIL_PROXY_PYTHON")
        aura_tools = _resolve_env_path(args.aura_tools, "ROUGE_HIL_AURA_TOOLS")
        missing_boot_opts = [
            f"{flag} / {env_var}"
            for flag, env_var, val in (
                ("--aura", "ROUGE_HIL_AURA_BIN", aura_bin),
                ("--proxy-python", "ROUGE_HIL_PROXY_PYTHON", proxy_python),
                ("--aura-tools", "ROUGE_HIL_AURA_TOOLS", aura_tools),
            )
            if val is None
        ]
        if missing_boot_opts:
            print(
                "ERROR: tethered boot requires " + ", ".join(missing_boot_opts) + " (or pass --no-boot).",
                file=sys.stderr,
            )
            return 2

        assert aura_bin is not None and proxy_python is not None and aura_tools is not None
        print(
            f"[rouge-hil] Booting board={board} bundle={args.bundle.name} initrd={initrd.name} via aura...",
            flush=True,
        )
        boot_latency_s, _ = boot_target(
            args.bundle,
            aura_bin,
            baseline["dtb"],
            initrd,
            baseline["bootargs"],
            proxy_python=proxy_python,
            aura_tools=aura_tools,
        )
        print(f"[rouge-hil] Target online on ROUGEEL2 in {boot_latency_s:.1f}s", flush=True)

    st = SerialTarget()
    st.connect(timeout=20.0)
    results: list[GateResult] = []
    try:
        for g in selected_gates:
            print(f"[rouge-hil] === Gate: {g} ===", flush=True)
            if g == "boot":
                res = gate_boot(st, baseline, args.bundle)
            elif g == "usb_gadget":
                res = gate_usb_gadget(st, baseline, boot_latency_s)
            elif g == "idle_power":
                res = gate_idle_power(st, baseline)
            elif g == "display_gpu":
                res = gate_display_gpu(st, baseline, args.expect_5k)
            elif g == "sleep_s2r":
                res = gate_sleep_s2r(st, baseline, args.s2r_cycles)
            elif g == "sep_security":
                res = gate_sep_security(st, baseline)
            elif g == "peripherals":
                res = gate_peripherals(st, baseline)
            else:
                continue
            results.append(res)
            status = "PASS" if res.passed else "FAIL"
            print(f"[rouge-hil] Gate {g}: {status} ({res.duration_s:.1f}s)", flush=True)
            for c in res.checks:
                mark = "OK" if c.passed else "FAIL"
                print(f"  [{mark}] {c.name}: {c.detail}", flush=True)
    finally:
        if args.reboot_after:
            try:
                st.send_raw("modprobe macsmc_reboot 2>/dev/null; sync; reboot -f\n")
                time.sleep(0.5)
            except Exception:
                pass
        st.close()

    overall = all(r.passed for r in results)
    summary = {
        "board": board,
        "timestamp_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "overall_pass": overall,
        "boot_latency_s": round(boot_latency_s, 2) if boot_latency_s is not None else None,
        "gates": [asdict(r) for r in results],
    }
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
        print(f"[rouge-hil] Wrote JSON report to {args.report}", flush=True)

    print(
        f"\n[rouge-hil] OVERALL: {'PASS' if overall else 'FAIL'} "
        f"({sum(r.passed for r in results)}/{len(results)} gates passed)"
    )
    return 0 if overall else 1


if __name__ == "__main__":
    raise SystemExit(main())
