#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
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
import math
import os
import re
import select
import shutil
import subprocess
import sys
import termios
import time
from dataclasses import asdict, dataclass, field
from pathlib import Path
from typing import Any, Callable

HIL_DIR = Path(__file__).resolve().parent
REPO_ROOT = HIL_DIR.parents[2] if len(HIL_DIR.parents) > 2 else HIL_DIR
DEFAULT_MATRIX_DIR = HIL_DIR / "matrix"
DEFAULT_SUPPORT_MD = HIL_DIR / "SUPPORT.md"
VALID_MATRIX_STATES = ("pass", "partial", "fail", "untested", "na")
MATRIX_SUBCOMMANDS = ("matrix", "matrix-update", "render-support", "validate-matrix")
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


# ---------------------------------------------------------------------------
# Hardware Validation Matrix: read-only probes, status tracking & SUPPORT.md
# ---------------------------------------------------------------------------


@dataclass
class ProbeOutcome:
    state: str
    evidence: str
    details: dict[str, Any] = field(default_factory=dict)


@dataclass
class ProbeEnv:
    """Read-only probe execution environment with injectable root and command runner."""

    root: Path = Path("/")
    uname_release: str | None = None
    command_runner: Callable[[list[str]], tuple[int, str, str]] | None = None

    def path(self, abs_path: str) -> Path:
        rel = abs_path.lstrip("/")
        return self.root / rel if rel else self.root

    def exists(self, abs_path: str) -> bool:
        return self.path(abs_path).exists()

    def is_dir(self, abs_path: str) -> bool:
        return self.path(abs_path).is_dir()

    def read_text(self, abs_path: str) -> str | None:
        try:
            return self.path(abs_path).read_text(encoding="utf-8", errors="replace").strip()
        except OSError:
            return None

    def read_bytes(self, abs_path: str) -> bytes | None:
        try:
            return self.path(abs_path).read_bytes()
        except OSError:
            return None

    def glob(self, abs_pattern: str) -> list[Path]:
        rel = abs_pattern.lstrip("/")
        try:
            return sorted(self.root.glob(rel))
        except OSError:
            return []

    def driver_name(self, dev_path: Path) -> str | None:
        for candidate in (dev_path / "device" / "driver", dev_path / "driver"):
            if candidate.is_symlink():
                try:
                    return Path(os.readlink(candidate)).name
                except OSError:
                    continue
            if candidate.is_file():
                try:
                    text = candidate.read_text(encoding="utf-8", errors="replace").strip()
                    if text:
                        return Path(text).name
                except OSError:
                    continue
        return None

    def get_uname_release(self) -> str:
        if self.uname_release is not None:
            return self.uname_release
        return os.uname().release

    def run_cmd(self, cmd: list[str], timeout: float = 3.0) -> tuple[int, str, str]:
        if self.command_runner is not None:
            return self.command_runner(cmd)
        if self.root != Path("/"):
            return (127, "", "command runner disabled for synthetic root")
        exe = cmd[0]
        if exe.startswith("/"):
            if not Path(exe).is_file():
                return (127, "", f"not found: {exe}")
        elif shutil.which(exe) is None:
            return (127, "", f"not found: {exe}")
        try:
            proc = subprocess.run(
                cmd,
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                timeout=timeout,
            )
            return (proc.returncode, proc.stdout, proc.stderr)
        except (OSError, subprocess.TimeoutExpired) as exc:
            return (124, "", str(exc))


def _read_path_text(p: Path) -> str | None:
    try:
        return p.read_text(encoding="utf-8", errors="replace").strip()
    except OSError:
        return None


def _parse_numeric(raw: str | None) -> float | None:
    if raw is None:
        return None
    stripped = raw.strip()
    if not stripped:
        return None
    try:
        val = float(stripped)
    except ValueError:
        return None
    return val if math.isfinite(val) else None


def _read_iio_als_channel(env: ProbeEnv) -> tuple[list[str], tuple[str, str, str] | None]:
    devs = env.glob("/sys/bus/iio/devices/iio:device*")
    names = [_read_path_text(d / "name") or d.name for d in devs]
    for dev, dev_name in zip(devs, names):
        channels: list[Path] = []
        illum = dev / "in_illuminance_input"
        if illum.exists():
            channels.append(illum)
        channels.extend(sorted(dev.glob("in_intensity_*_raw")))
        for ch in channels:
            raw = _read_path_text(ch)
            if _parse_numeric(raw) is not None and raw is not None:
                return names, (dev_name, ch.name, raw.strip())
    return names, None


def _v4l2_devices(env: ProbeEnv) -> list[tuple[str, str]]:
    found: list[tuple[str, str]] = []
    for name_path in env.glob("/sys/class/video4linux/video*/name"):
        name = _read_path_text(name_path)
        if name:
            found.append((name_path.parent.name, name))
    return found


def _cpuinfo_feature_tokens(env: ProbeEnv) -> set[str]:
    text = env.read_text("/proc/cpuinfo") or ""
    tokens: set[str] = set()
    for line in text.splitlines():
        if line.lower().startswith("features") and ":" in line:
            _, rhs = line.split(":", 1)
            tokens.update(rhs.strip().split())
    return tokens


def _lockdown_mode(env: ProbeEnv) -> str | None:
    raw = env.read_text("/sys/kernel/security/lockdown")
    if not raw:
        return None
    m = re.search(r"\[([^\]]+)\]", raw)
    return m.group(1) if m else raw


def _taint_clean(raw: str | None) -> bool:
    """Return True when kernel taint is 0 or only bit 2 (TAINT_CPU_OUT_OF_SPEC, expected on Apple AIC)."""
    if raw is None or not raw.isdigit():
        return False
    return (int(raw) & ~4) == 0


def _probe_boot(env: ProbeEnv) -> ProbeOutcome:
    kver = env.get_uname_release()
    cpus = env.read_text("/sys/devices/system/cpu/online")
    tainted = env.read_text("/proc/sys/kernel/tainted")
    if not cpus:
        return ProbeOutcome("fail", "CPU online sysfs missing")
    if _taint_clean(tainted):
        note = "tainted=0" if tainted == "0" else f"tainted={tainted} (CPU_OUT_OF_SPEC only)"
        return ProbeOutcome("pass", f"kernel={kver}, cpus={cpus}, {note}")
    return ProbeOutcome("partial", f"kernel={kver}, cpus={cpus}, tainted={tainted or 'unknown'}")


def _probe_nvram(env: ProbeEnv) -> ProbeOutcome:
    efivars = env.glob("/sys/firmware/efi/efivars/*")
    if efivars:
        return ProbeOutcome("pass", f"efivars exposed ({len(efivars)} entries)")
    nvram_devs = (
        env.glob("/sys/bus/platform/drivers/apple-nvram/*")
        + env.glob("/sys/devices/platform/*nvram*")
        + env.glob("/sys/bus/platform/devices/*nvram*")
        + env.glob("/sys/bus/nvmem/devices/mtd*")
        + env.glob("/sys/bus/nvmem/devices/*nvram*")
    )
    if nvram_devs:
        return ProbeOutcome("pass", f"NVRAM nvmem/sysfs present ({nvram_devs[0].name})")
    if env.exists("/dev/nvram"):
        return ProbeOutcome("pass", "/dev/nvram device present")
    return ProbeOutcome("fail", "no NVRAM or efivars interface found")


def _probe_display(env: ProbeEnv) -> ProbeOutcome:
    internal_conns = env.glob("/sys/class/drm/card*-eDP-*") + env.glob("/sys/class/drm/card*-DSI-*")
    connected_mode: str | None = None
    conn_name: str | None = None
    for conn in internal_conns:
        status = _read_path_text(conn / "status")
        modes_raw = _read_path_text(conn / "modes") or ""
        modes = [m.strip() for m in modes_raw.splitlines() if m.strip()]
        if status == "connected" and modes:
            conn_name = conn.name
            connected_mode = modes[0]
            break

    bl_info: str | None = None
    for max_bl in env.glob("/sys/class/backlight/*/max_brightness"):
        val = _read_path_text(max_bl)
        if val and val.isdigit() and int(val) > 0:
            bl_info = f"{max_bl.parent.name} (max={val})"
            break

    if conn_name and bl_info:
        return ProbeOutcome("pass", f"{conn_name} {connected_mode}, backlight={bl_info}")
    if conn_name:
        return ProbeOutcome("partial", f"{conn_name} {connected_mode}, no backlight class device")
    if bl_info:
        return ProbeOutcome("partial", f"backlight={bl_info}, no connected internal DRM connector")
    return ProbeOutcome("fail", "no connected internal display connector or backlight found")


def _probe_ext_display(env: ProbeEnv) -> ProbeOutcome:
    conns = env.glob("/sys/class/drm/card*-DP-*") + env.glob("/sys/class/drm/card*-HDMI-*")
    if not conns:
        return ProbeOutcome("fail", "no external DP/HDMI DRM connectors present")
    for conn in conns:
        status = _read_path_text(conn / "status")
        modes_raw = _read_path_text(conn / "modes") or ""
        modes = [m.strip() for m in modes_raw.splitlines() if m.strip()]
        if status == "connected" and modes:
            return ProbeOutcome("pass", f"{conn.name} connected ({modes[0]})")
    return ProbeOutcome(
        "untested",
        f"{len(conns)} external DRM connector(s) present, none currently connected",
    )


def _probe_notch(env: ProbeEnv) -> ProbeOutcome:
    notch_paths = (
        env.glob("/sys/class/drm/card*/notch*")
        + env.glob("/sys/class/drm/card*-eDP-*/notch*")
        + env.glob("/sys/devices/platform/*dcp*/notch*")
        + env.glob("/sys/firmware/devicetree/base/chosen/apple,display-notch*")
    )
    if notch_paths:
        return ProbeOutcome("pass", f"notch property exposed ({notch_paths[0].name})")
    rc, out, _ = env.run_cmd(["drm_info"])
    if rc == 0 and "notch" in out.lower():
        return ProbeOutcome("pass", "DRM notch property reported by drm_info")
    return ProbeOutcome("fail", "no DRM notch sysfs or property detected")


def _probe_gpu(env: ProbeEnv) -> ProbeOutcome:
    render_nodes = env.glob("/dev/dri/renderD*") or env.glob("/sys/class/drm/renderD*")
    drm_entries = env.glob("/sys/class/drm/renderD*") + env.glob("/sys/class/drm/card*")
    apple_drivers: list[str] = []
    for entry in drm_entries:
        drv = env.driver_name(entry)
        if drv and any(tok in drv.lower() for tok in ("asahi", "aurora", "agx")):
            if drv not in apple_drivers:
                apple_drivers.append(drv)

    renderer_note = ""
    is_sw = False
    rc, out, _ = env.run_cmd(["vulkaninfo", "--summary"])
    if rc == 0 and out:
        names = re.findall(r"deviceName\s*=\s*(.+)", out)
        if names:
            hw_names = [n.strip() for n in names if "llvmpipe" not in n.lower()]
            if hw_names:
                renderer_note = f", vulkan={hw_names[0]}"
            else:
                is_sw = True
                renderer_note = f", vulkan={names[0].strip()} (software)"

    if render_nodes and apple_drivers and not is_sw:
        return ProbeOutcome(
            "pass",
            f"render={render_nodes[0].name}, driver={','.join(apple_drivers)}{renderer_note}",
        )
    if render_nodes:
        detail = f"render={render_nodes[0].name}, drivers={apple_drivers or 'none'}{renderer_note}"
        return ProbeOutcome("partial", detail)
    return ProbeOutcome("fail", "no DRM render node or Apple GPU driver detected")


def _probe_gpu_rt_mesh(env: ProbeEnv) -> ProbeOutcome:
    rc, out, _ = env.run_cmd(["vulkaninfo"])
    if rc != 0 or not out:
        return ProbeOutcome("fail", "vulkaninfo unavailable or failed")
    has_rt = ("VK_KHR_ray_tracing_pipeline" in out) or ("VK_KHR_ray_query" in out)
    has_mesh = "VK_EXT_mesh_shader" in out
    if has_rt and has_mesh:
        return ProbeOutcome("pass", "Vulkan ray tracing and mesh shader extensions advertised")
    if has_rt or has_mesh:
        found = "ray_tracing" if has_rt else "mesh_shader"
        return ProbeOutcome("partial", f"only {found} Vulkan extension advertised")
    return ProbeOutcome("fail", "Vulkan ray tracing and mesh shader extensions not advertised")


def _probe_gpu_neural(env: ProbeEnv) -> ProbeOutcome:
    rc, out, _ = env.run_cmd(["vulkaninfo"])
    if rc != 0 or not out:
        return ProbeOutcome("fail", "vulkaninfo unavailable or failed")
    if "VK_KHR_cooperative_matrix" in out or "VK_NV_cooperative_matrix" in out:
        return ProbeOutcome("pass", "Vulkan cooperative-matrix extension advertised")
    return ProbeOutcome("fail", "Vulkan cooperative-matrix extension not advertised")


def _probe_wifi(env: ProbeEnv) -> ProbeOutcome:
    ifaces: list[tuple[str, str]] = []
    for net in env.glob("/sys/class/net/*"):
        if (net / "wireless").exists() or (net / "phy80211").exists():
            drv = env.driver_name(net) or "unknown"
            ifaces.append((net.name, drv))
    if not ifaces:
        return ProbeOutcome("fail", "no wireless network interface found")
    fw_files = env.glob("/run/rouge/firmware/brcm/*") + env.glob("/run/rouge/firmware/*")
    fw_note = f", staged_fw={len(fw_files)}" if fw_files else ""
    summary = ", ".join(f"{name}({drv})" for name, drv in ifaces)
    return ProbeOutcome("pass", f"wifi={summary}{fw_note}")


def _probe_wifi7(env: ProbeEnv) -> ProbeOutcome:
    wifi = _probe_wifi(env)
    if wifi.state != "pass":
        return ProbeOutcome("fail", "no Wi-Fi interface present")
    if env.glob("/sys/class/ieee80211/phy*/eht*"):
        return ProbeOutcome("pass", f"{wifi.evidence}, EHT/802.11be sysfs present")
    rc, out, _ = env.run_cmd(["iw", "phy"])
    if rc == 0 and ("EHT MAC Capabilities" in out or "EHT PHY Capabilities" in out or "802.11be" in out):
        return ProbeOutcome("pass", f"{wifi.evidence}, iw phy advertises EHT (802.11be)")
    return ProbeOutcome("fail", f"{wifi.evidence}, no 802.11be/EHT capability advertised")


def _probe_bluetooth(env: ProbeEnv) -> ProbeOutcome:
    hcis = env.glob("/sys/class/bluetooth/hci*")
    if not hcis:
        return ProbeOutcome("fail", "no /sys/class/bluetooth/hci* controller found")
    parts = [f"{h.name}({env.driver_name(h) or 'hci'})" for h in hcis]
    return ProbeOutcome("pass", f"bluetooth={', '.join(parts)}")


def _probe_thread(env: ProbeEnv) -> ProbeOutcome:
    phys = env.glob("/sys/class/ieee802154/phy*") + env.glob("/sys/class/net/wpan*")
    if phys:
        return ProbeOutcome("pass", f"ieee802154/thread={', '.join(p.name for p in phys)}")
    for dev in env.glob("/sys/bus/spmi/devices/*") + env.glob("/sys/bus/pci/devices/*"):
        drv = (env.driver_name(dev) or "").lower()
        mod = (_read_path_text(dev / "modalias") or "").lower()
        if "thread" in drv or "802154" in drv or "thread" in mod:
            return ProbeOutcome("pass", f"thread device={dev.name}({drv or mod})")
    return ProbeOutcome("fail", "no IEEE 802.15.4 / Thread radio interface found")


def _probe_nvme(env: ProbeEnv) -> ProbeOutcome:
    ctrls = env.glob("/sys/class/nvme/nvme*")
    if ctrls:
        models = [_read_path_text(c / "model") or c.name for c in ctrls]
        drv = env.driver_name(ctrls[0]) or "nvme"
        return ProbeOutcome("pass", f"nvme={ctrls[0].name} ({models[0]}, driver={drv})")
    devs = env.glob("/dev/nvme*")
    if devs:
        return ProbeOutcome("pass", f"nvme device={devs[0].name}")
    return ProbeOutcome("fail", "no NVMe controller found")


def _probe_usb(env: ProbeEnv) -> ProbeOutcome:
    hubs = env.glob("/sys/bus/usb/devices/usb*")
    udcs = env.glob("/sys/class/udc/*")
    if hubs and udcs:
        return ProbeOutcome(
            "pass",
            f"{len(hubs)} USB host controller(s) and {len(udcs)} UDC ({udcs[0].name}) enumerated",
        )
    if hubs:
        return ProbeOutcome("pass", f"{len(hubs)} USB host controller(s) enumerated")
    if udcs:
        return ProbeOutcome("pass", f"{len(udcs)} USB UDC controller(s) active ({udcs[0].name})")
    ctrl_meta = {"bind", "unbind", "uevent", "module"}
    dwc3_ctrls = [
        p for p in env.glob("/sys/bus/platform/drivers/dwc3-apple/*")
        if p.name not in ctrl_meta
    ]
    if dwc3_ctrls:
        names = ", ".join(p.name for p in dwc3_ctrls)
        return ProbeOutcome(
            "pass",
            f"{len(dwc3_ctrls)} Apple DWC3 USB controller(s) bound ({names}; ports idle/power-gated)",
        )
    return ProbeOutcome(
        "fail",
        "no USB host, UDC, or bound dwc3-apple controllers found under /sys/bus/usb, /sys/class/udc, or /sys/bus/platform/drivers/dwc3-apple",
    )


def _probe_usb_pd(env: ProbeEnv) -> ProbeOutcome:
    ports = env.glob("/sys/class/typec/port*")
    if not ports:
        return ProbeOutcome("fail", "no Type-C PD ports under /sys/class/typec")
    details = []
    for p in ports:
        role = _read_path_text(p / "power_role") or "unknown"
        details.append(f"{p.name}:{role}")
    return ProbeOutcome("pass", f"typec={', '.join(details)}")


def _probe_tb_p2p(env: ProbeEnv) -> ProbeOutcome:
    domains = env.glob("/sys/bus/thunderbolt/devices/domain*")
    if domains:
        return ProbeOutcome("pass", f"{len(domains)} Thunderbolt/USB4 domain(s) enumerated")
    return ProbeOutcome("fail", "no Thunderbolt/USB4 domains under /sys/bus/thunderbolt/devices")


def _probe_input(env: ProbeEnv) -> ProbeOutcome:
    names: list[str] = []
    proc_inputs = env.read_text("/proc/bus/input/devices") or ""
    for line in proc_inputs.splitlines():
        if line.startswith("N: Name="):
            names.append(line.split("N: Name=", 1)[1].strip().strip('"'))
    for name_file in env.glob("/sys/class/input/input*/name"):
        val = _read_path_text(name_file)
        if val and val not in names:
            names.append(val)

    has_kbd = any("keyboard" in n.lower() or "kbd" in n.lower() for n in names)
    has_tp = any("trackpad" in n.lower() or "touchpad" in n.lower() for n in names)
    if has_kbd and has_tp:
        return ProbeOutcome("pass", f"keyboard and trackpad present ({len(names)} input devices)")
    if has_kbd or has_tp:
        found = "keyboard" if has_kbd else "trackpad"
        missing = "trackpad" if has_kbd else "keyboard"
        return ProbeOutcome("partial", f"{found} present, {missing} missing")
    return ProbeOutcome("fail", "neither keyboard nor trackpad input devices detected")


def _probe_kbd_backlight(env: ProbeEnv) -> ProbeOutcome:
    leds = env.glob("/sys/class/leds/*kbd_backlight*")
    for led in leds:
        max_b = _read_path_text(led / "max_brightness")
        if max_b and max_b.isdigit() and int(max_b) > 0:
            cur_b = _read_path_text(led / "brightness") or "?"
            return ProbeOutcome("pass", f"{led.name} (brightness={cur_b}/{max_b})")
    return ProbeOutcome("fail", "no /sys/class/leds/*kbd_backlight* device with positive max_brightness")


def _probe_battery(env: ProbeEnv) -> ProbeOutcome:
    candidates = env.glob("/sys/class/power_supply/macsmc-battery")
    if not candidates:
        for ps in env.glob("/sys/class/power_supply/*"):
            if (_read_path_text(ps / "type") or "").lower() == "battery":
                candidates.append(ps)
    for bat in candidates:
        cap = _read_path_text(bat / "capacity")
        status = _read_path_text(bat / "status") or "unknown"
        if cap and cap.isdigit() and 0 <= int(cap) <= 100:
            return ProbeOutcome("pass", f"{bat.name}: capacity={cap}%, status={status}")
    return ProbeOutcome("fail", "no battery power_supply reporting valid capacity")


def _probe_magsafe(env: ProbeEnv) -> ProbeOutcome:
    leds = env.glob("/sys/class/leds/*magsafe*")
    ps = env.glob("/sys/class/power_supply/*magsafe*")
    if leds or ps:
        names = [p.name for p in leds + ps]
        return ProbeOutcome("pass", f"magsafe devices={', '.join(names)}")
    return ProbeOutcome("fail", "no MagSafe LED or power supply device found")


def _probe_smc(env: ProbeEnv) -> ProbeOutcome:
    smc_hwmon: list[str] = []
    for name_f in env.glob("/sys/class/hwmon/hwmon*/name"):
        val = _read_path_text(name_f) or ""
        if "macsmc" in val.lower() or "apple" in val.lower():
            smc_hwmon.append(val)
    if not smc_hwmon and env.glob("/sys/bus/platform/drivers/macsmc*"):
        smc_hwmon.append("macsmc-driver")

    sane_temp: float | None = None
    for tz in env.glob("/sys/class/thermal/thermal_zone*/temp"):
        raw = _read_path_text(tz)
        if raw and raw.lstrip("-").isdigit():
            mc = int(raw)
            if 5000 <= mc <= 105000:
                sane_temp = mc / 1000.0
                break

    if smc_hwmon and sane_temp is not None:
        return ProbeOutcome("pass", f"smc={smc_hwmon[0]}, thermal={sane_temp:.1f}C")
    if smc_hwmon:
        return ProbeOutcome("partial", f"smc={smc_hwmon[0]}, no sane thermal zone reading")
    if sane_temp is not None:
        return ProbeOutcome("partial", f"thermal={sane_temp:.1f}C, no macsmc hwmon device")
    return ProbeOutcome("fail", "no macsmc hwmon or thermal zones detected")


def _probe_power_profiles(env: ProbeEnv) -> ProbeOutcome:
    plat = env.read_text("/sys/firmware/acpi/platform_profile")
    if not plat:
        for p in sorted(env.glob("/sys/class/platform-profile/platform-profile-*/profile")):
            val = _read_path_text(p)
            if val:
                plat = val
                break
    rc_svc, out_svc, _ = env.run_cmd(["systemctl", "is-active", "rouge-power-modes.service"])
    if rc_svc == 0 and out_svc.strip() == "active":
        suffix = f", platform_profile={plat}" if plat else ""
        return ProbeOutcome("pass", f"rouge-power-modes=active{suffix}")
    if plat:
        return ProbeOutcome("pass", f"platform_profile={plat}")
    rc, out, _ = env.run_cmd(["powerprofilesctl", "get"])
    if rc == 0 and out.strip():
        return ProbeOutcome("pass", f"powerprofilesctl={out.strip()}")
    rc_bus, out_bus, _ = env.run_cmd(["busctl", "--system", "list"])
    if rc_bus == 0 and "PowerProfiles" in out_bus:
        return ProbeOutcome("pass", "PowerProfiles D-Bus service active")
    govs = env.glob("/sys/devices/system/cpu/cpufreq/policy*/scaling_available_governors")
    for g in govs:
        avail = (_read_path_text(g) or "").split()
        if len(avail) >= 2:
            return ProbeOutcome("partial", f"cpufreq governors only ({', '.join(avail)}), no profile daemon")
    return ProbeOutcome("fail", "no power profile interface or cpufreq governors found")


def _probe_sensors_aop(env: ProbeEnv) -> ProbeOutcome:
    names, reading = _read_iio_als_channel(env)
    if not names:
        return ProbeOutcome("fail", "no IIO sensor devices under /sys/bus/iio/devices")
    dev_list = ", ".join(names[:4])
    if reading is not None:
        dev_name, ch_name, val = reading
        return ProbeOutcome("pass", f"iio sensors ({len(names)}): {dev_list} ({dev_name}:{ch_name}={val})")
    return ProbeOutcome(
        "partial",
        f"iio device present ({dev_list}) but channels unreadable/ENODATA — calibration missing",
    )


def _probe_mem_sleep_mode(env: ProbeEnv, mode: str) -> ProbeOutcome:
    raw = env.read_text("/sys/power/mem_sleep")
    if not raw:
        return ProbeOutcome("fail", "/sys/power/mem_sleep unreadable or missing")
    tokens = [t.strip("[]") for t in raw.split()]
    if mode not in tokens:
        return ProbeOutcome("fail", f"{mode!r} not advertised in mem_sleep ({raw})")
    succ_raw = env.read_text("/sys/power/suspend_stats/success")
    fail_raw = env.read_text("/sys/power/suspend_stats/fail")
    succ_val = int(succ_raw) if (succ_raw is not None and succ_raw.isdigit()) else None
    fail_val = int(fail_raw) if (fail_raw is not None and fail_raw.isdigit()) else None

    if succ_val is not None and succ_val >= 1:
        if fail_val is not None and fail_val > 0:
            return ProbeOutcome(
                "partial",
                f"mem_sleep={raw}, suspend_success={succ_val}, suspend_fail={fail_val} — suspend failures recorded",
            )
        if fail_raw is not None and fail_val is None:
            return ProbeOutcome(
                "partial",
                f"mem_sleep={raw}, suspend_success={succ_val}, suspend_fail={fail_raw} — invalid suspend_stats/fail",
            )
        return ProbeOutcome(
            "pass",
            f"mem_sleep={raw}, suspend_success={succ_val}, suspend_fail={fail_val if fail_val is not None else 0}",
        )
    return ProbeOutcome(
        "partial",
        f"mem_sleep={raw}, suspend_success={succ_raw or 'missing'} — advertised in mem_sleep, no verified wake cycle on this boot",
    )


def _probe_s2idle(env: ProbeEnv) -> ProbeOutcome:
    return _probe_mem_sleep_mode(env, "s2idle")


def _probe_deep_sleep(env: ProbeEnv) -> ProbeOutcome:
    return _probe_mem_sleep_mode(env, "deep")


def _probe_sep(env: ProbeEnv) -> ProbeOutcome:
    has_sep_key = env.exists("/dev/sep-key")
    rng_cur = env.read_text("/sys/class/misc/hw_random/rng_current") or ""
    has_hwrng = env.exists("/dev/hwrng") or ("apple" in rng_cur.lower() or "sep" in rng_cur.lower())

    ms_note = ""
    ms_bin = "/usr/libexec/rouge/variants/apple/machine-secret"
    if env.exists(ms_bin):
        rc, _, err = env.run_cmd([ms_bin, "probe"])
        if rc in (0, 2):
            ms_note = f", machine-secret=ok(rc={rc})"
        elif rc != 127:
            ms_note = f", machine-secret=rc={rc}({err.strip()[:40]})"

    if has_sep_key and has_hwrng:
        return ProbeOutcome("pass", f"/dev/sep-key + hwrng present{ms_note}")
    if has_sep_key:
        return ProbeOutcome("pass", f"/dev/sep-key present{ms_note}")
    if has_hwrng:
        return ProbeOutcome("partial", "hwrng present, /dev/sep-key missing")
    return ProbeOutcome("fail", "no /dev/sep-key or SEP HWRNG detected")


def _probe_touchid_internal(env: ProbeEnv) -> ProbeOutcome:
    has_dev = env.exists("/dev/sep-bio")
    if not has_dev:
        return ProbeOutcome("fail", "/dev/sep-bio device missing")

    rc_sock, out_sock, _ = env.run_cmd(["systemctl", "is-active", "rouge-apple-biometrics.socket"])
    sock_active = rc_sock == 0 and out_sock.strip() == "active"
    rc_svc, out_svc, _ = env.run_cmd(["systemctl", "is-active", "rouge-apple-biometrics.service"])
    svc_active = rc_svc == 0 and out_svc.strip() == "active"
    has_sock = env.exists("/run/rouge-apple-biometrics/biometrics")

    if sock_active or svc_active or has_sock:
        return ProbeOutcome(
            "pass",
            "/dev/sep-bio present and rouge-apple-biometrics Varlink socket active",
        )
    return ProbeOutcome(
        "partial",
        "/dev/sep-bio present, rouge-apple-biometrics.socket inactive",
    )


def _probe_nfc(env: ProbeEnv) -> ProbeOutcome:
    nfc_devs = env.glob("/sys/class/nfc/nfc*")
    if nfc_devs:
        return ProbeOutcome("pass", f"nfc class device={nfc_devs[0].name}")
    for dev in env.glob("/sys/bus/spmi/devices/*") + env.glob("/sys/bus/platform/devices/*"):
        text = " ".join(
            [
                dev.name,
                env.driver_name(dev) or "",
                _read_path_text(dev / "modalias") or "",
                _read_path_text(dev / "of_node" / "compatible") or "",
            ]
        ).lower()
        if any(tok in text for tok in ("stockholm", "sn110", "sn210", "nfc")):
            return ProbeOutcome("pass", f"NFC/Stockholm device={dev.name}")
    return ProbeOutcome("fail", "no NFC or Stockholm SPMI device detected")


def _module_sig_enforced(env: ProbeEnv) -> bool:
    if (env.read_text("/sys/module/module/parameters/sig_enforce") or "").upper() in ("Y", "1"):
        return True
    cmdline = env.read_text("/proc/cmdline") or ""
    tokens = cmdline.split()
    return "module.sig_enforce=1" in tokens or "module.sig_enforce" in tokens


def _probe_secure_boot(env: ProbeEnv) -> ProbeOutcome:
    has_chosen = env.is_dir("/sys/firmware/devicetree/base/chosen")
    lockdown = _lockdown_mode(env)
    lockdown_on = lockdown in ("integrity", "confidentiality")
    sig_enforce = _module_sig_enforced(env)

    if has_chosen and lockdown_on and sig_enforce:
        return ProbeOutcome("pass", f"dt=/chosen, lockdown={lockdown}, sig_enforce=Y")
    if has_chosen or lockdown_on or sig_enforce:
        return ProbeOutcome(
            "partial",
            f"dt_chosen={has_chosen}, lockdown={lockdown or 'none'}, sig_enforce={sig_enforce}",
        )
    return ProbeOutcome("fail", "no DT /chosen, kernel lockdown, or module.sig_enforce detected")


def _probe_device_security(env: ProbeEnv) -> ProbeOutcome:
    tainted = env.read_text("/proc/sys/kernel/tainted")
    untainted = _taint_clean(tainted)
    lockdown = _lockdown_mode(env)
    lockdown_on = lockdown in ("integrity", "confidentiality")
    sig_enforce = _module_sig_enforced(env)

    taint_note = "tainted=0" if tainted == "0" else f"tainted={tainted} (CPU_OUT_OF_SPEC only)"
    if untainted and lockdown_on and sig_enforce:
        return ProbeOutcome("pass", f"{taint_note}, lockdown={lockdown}, sig_enforce=Y")
    if untainted:
        return ProbeOutcome(
            "partial",
            f"{taint_note}, lockdown={lockdown or 'none'}, sig_enforce={sig_enforce}",
        )
    return ProbeOutcome(
        "fail",
        f"tainted={tainted or 'missing'}, lockdown={lockdown or 'none'}, sig_enforce={sig_enforce}",
    )


def _has_apple_audio_card(env: ProbeEnv) -> str | None:
    cards = env.read_text("/proc/asound/cards") or ""
    # Prefer the main macaudio output/jack card over microphone-only aop_audio cards.
    fallback: str | None = None
    for line in cards.splitlines():
        low = line.lower()
        if "macaudio" in low:
            return line.strip()
        if fallback is None and any(tok in low for tok in ("macbook", "apple", "j313", "j813")):
            fallback = line.strip()
    if fallback is not None:
        return fallback
    for cid in env.glob("/sys/class/sound/card*/id"):
        val = _read_path_text(cid) or ""
        if any(tok in val.lower() for tok in ("macaudio", "macbook", "apple")):
            return val
    return None


def _probe_speakers(env: ProbeEnv) -> ProbeOutcome:
    card = _has_apple_audio_card(env)
    if not card:
        return ProbeOutcome("fail", "no macaudio ALSA sound card detected")
    rc, out, _ = env.run_cmd(["systemctl", "is-active", "rouge-audio-dsp"])
    if rc == 0 and out.strip() == "active":
        return ProbeOutcome("pass", f"card={card}, rouge-audio-dsp=active")
    return ProbeOutcome("partial", f"card={card}, rouge-audio-dsp inactive")


def _probe_headphones(env: ProbeEnv) -> ProbeOutcome:
    card = _has_apple_audio_card(env)
    if not card:
        return ProbeOutcome("fail", "no ALSA sound card detected")
    # Check ALSA jack input device exposed by macaudio/cs42l83 (works without amixer).
    input_names: list[str] = []
    for name_f in env.glob("/sys/class/input/event*/device/name") + env.glob("/sys/class/input/input*/name"):
        val = _read_path_text(name_f)
        if val:
            input_names.append(val)
    proc_inputs = env.read_text("/proc/bus/input/devices") or ""
    for line in proc_inputs.splitlines():
        if line.startswith("N: Name="):
            input_names.append(line.split("N: Name=", 1)[1].strip().strip('"'))
    for name in input_names:
        low = name.lower()
        if "headphone" in low or "headset" in low or ("jack" in low and "mic" not in low):
            return ProbeOutcome("pass", f"card={card}, jack_input={name}")
    rc, out, _ = env.run_cmd(["amixer", "controls"])
    if rc == 0 and any(tok in out.lower() for tok in ("headphone", "jack")):
        return ProbeOutcome("pass", f"card={card}, headphone/jack control present")
    if env.glob("/sys/class/sound/card*/control*"):
        pcm = env.read_text("/proc/asound/pcm") or ""
        if "headphone" in pcm.lower() or "jack" in pcm.lower():
            return ProbeOutcome("pass", f"card={card}, headphone PCM present")
    return ProbeOutcome("partial", f"card={card}, headphone jack control not verified")


def _probe_mics(env: ProbeEnv) -> ProbeOutcome:
    pcm = env.read_text("/proc/asound/pcm") or ""
    cap_lines = [ln.strip() for ln in pcm.splitlines() if "capture" in ln.lower()]
    if cap_lines:
        return ProbeOutcome("pass", f"{len(cap_lines)} capture PCM stream(s) ({cap_lines[0][:60]})")
    cap_sysfs = env.glob("/sys/class/sound/card*/pcm*c")
    if cap_sysfs:
        return ProbeOutcome("pass", f"{len(cap_sysfs)} capture PCM device(s) under /sys/class/sound")
    return ProbeOutcome("fail", "no ALSA capture PCM devices found")


def _probe_camera(env: ProbeEnv) -> ProbeOutcome:
    for dev, name in _v4l2_devices(env):
        if "isp" in name.lower():
            return ProbeOutcome("pass", f"{dev}: {name}")
    return ProbeOutcome("fail", "no apple-isp V4L2 video device found")


def _probe_cam_privacy_led(env: ProbeEnv) -> ProbeOutcome:
    nodes = (
        env.glob("/sys/class/drm/card*/capture_privacy_indicator")
        + env.glob("/sys/class/drm/card*-*/capture_privacy_indicator")
        + env.glob("/sys/bus/platform/drivers/apple-dcp/*/capture_privacy_indicator")
        + env.glob("/sys/devices/platform/*dcp*/capture_privacy_indicator")
        + env.glob("/sys/class/leds/*privacy*")
        + env.glob("/sys/class/leds/*camera*")
    )
    if nodes:
        return ProbeOutcome("pass", f"privacy indicator exposed ({nodes[0].name})")
    return ProbeOutcome("fail", "no hardware camera privacy indicator sysfs or LED found")


def _probe_capture_privacy_overlay(env: ProbeEnv) -> ProbeOutcome:
    nodes = (
        env.glob("/sys/class/drm/card*/capture_privacy_indicator")
        + env.glob("/sys/class/drm/card*/capture_active")
        + env.glob("/sys/class/drm/card*-*/capture_privacy_indicator")
        + env.glob("/sys/class/drm/card*-*/capture_active")
        + env.glob("/sys/bus/platform/drivers/apple-dcp/*/capture_privacy_indicator")
        + env.glob("/sys/bus/platform/drivers/apple-dcp/*/capture_active")
        + env.glob("/sys/devices/platform/*dcp*/capture_privacy_indicator")
        + env.glob("/sys/devices/platform/*dcp*/capture_active")
    )
    if nodes:
        return ProbeOutcome("pass", f"capture privacy overlay exposed ({nodes[0].name})")
    return ProbeOutcome("fail", "no DCP capture privacy overlay sysfs attribute found")


def _probe_center_stage(env: ProbeEnv) -> ProbeOutcome:
    devs = _v4l2_devices(env)
    has_isp = any("isp" in n.lower() for _, n in devs)
    has_scaler = any("scaler" in n.lower() for _, n in devs)
    has_cs_node = any("center-stage" in n.lower() or "ultrawide" in n.lower() for _, n in devs)
    rc, out, _ = env.run_cmd(["systemctl", "is-active", "rouge-camera-pipeline"])
    has_pipeline = has_cs_node or (rc == 0 and out.strip() == "active")
    if has_isp and has_scaler and has_pipeline:
        return ProbeOutcome("pass", "ISP, hardware scaler, and Center Stage pipeline present")
    if has_isp and has_scaler:
        return ProbeOutcome("partial", "ISP and scaler present, Center Stage pipeline inactive")
    return ProbeOutcome("fail", "missing ISP or hardware scaler for Center Stage")


def _probe_video(env: ProbeEnv) -> ProbeOutcome:
    decoders = [
        (d, n)
        for d, n in _v4l2_devices(env)
        if any(tok in n.lower() for tok in ("avd", "vdec", "decoder"))
    ]
    if not decoders:
        return ProbeOutcome("fail", "no V4L2 hardware video decoder device found")
    va_drivers = (
        env.glob("/usr/lib*/dri/v4l2_request_drv_video.so")
        + env.glob("/usr/lib/*/dri/v4l2_request_drv_video.so")
    )
    rc, out, _ = env.run_cmd(["vainfo"])
    va_ok = bool(va_drivers) or (
        rc == 0 and any(tok in out for tok in ("v4l2_request", "VAProfileH264", "VAProfileHEVC"))
    )
    dev, name = decoders[0]
    if va_ok:
        return ProbeOutcome("pass", f"{dev} ({name}) + VA-API driver present")
    return ProbeOutcome("partial", f"{dev} ({name}) present, VA-API v4l2_request driver missing")


def _probe_video_enc(env: ProbeEnv) -> ProbeOutcome:
    for dev, name in _v4l2_devices(env):
        if any(tok in name.lower() for tok in ("ave", "venc", "encoder")):
            return ProbeOutcome("pass", f"{dev}: {name}")
    return ProbeOutcome("fail", "no V4L2 hardware video encoder device found")


def _probe_av1(env: ProbeEnv) -> ProbeOutcome:
    devs = _v4l2_devices(env)
    for dev, name in devs:
        if "av1" in name.lower():
            return ProbeOutcome("pass", f"{dev}: {name}")
    has_dec = any(any(tok in n.lower() for tok in ("avd", "vdec", "decoder")) for _, n in devs)
    if has_dec:
        rc, out, _ = env.run_cmd(["vainfo"])
        if rc == 0 and "VAProfileAV1" in out:
            return ProbeOutcome("pass", "VA-API VAProfileAV1 hardware decode advertised")
    return ProbeOutcome("fail", "no hardware AV1 decode capability detected")


def _probe_prores(env: ProbeEnv) -> ProbeOutcome:
    for dev, name in _v4l2_devices(env):
        if "prores" in name.lower():
            return ProbeOutcome("pass", f"{dev}: {name}")
    plat = env.glob("/sys/bus/platform/devices/*prores*")
    if plat:
        return ProbeOutcome("pass", f"prores platform device={plat[0].name}")
    return ProbeOutcome("fail", "no hardware ProRes media engine device found")


def _probe_jpeg(env: ProbeEnv) -> ProbeOutcome:
    for dev, name in _v4l2_devices(env):
        if "jpeg" in name.lower():
            return ProbeOutcome("pass", f"{dev}: {name}")
    return ProbeOutcome("fail", "no V4L2 hardware JPEG codec device found")


def _probe_scaler(env: ProbeEnv) -> ProbeOutcome:
    for dev, name in _v4l2_devices(env):
        if "scaler" in name.lower():
            return ProbeOutcome("pass", f"{dev}: {name}")
    return ProbeOutcome("fail", "no V4L2 hardware image scaler device found")


def _probe_cpu_info(env: ProbeEnv) -> ProbeOutcome:
    online = env.read_text("/sys/devices/system/cpu/online")
    cpuinfo = env.read_text("/proc/cpuinfo") or ""
    procs = [ln for ln in cpuinfo.splitlines() if ln.lower().startswith("processor")]
    if online and procs:
        return ProbeOutcome("pass", f"online={online} ({len(procs)} logical CPUs)")
    return ProbeOutcome("fail", "missing /sys/devices/system/cpu/online or /proc/cpuinfo processors")


def _probe_cpufreq(env: ProbeEnv) -> ProbeOutcome:
    gov_files = env.glob("/sys/devices/system/cpu/cpufreq/policy*/scaling_governor")
    if not gov_files:
        return ProbeOutcome("fail", "no cpufreq policies found")
    govs = {f.parent.name: (_read_path_text(f) or "unknown") for f in gov_files}
    detail = ", ".join(f"{k}={v}" for k, v in govs.items())
    if all(v == "schedutil" for v in govs.values()):
        return ProbeOutcome("pass", detail)
    return ProbeOutcome("partial", f"non-schedutil governor(s): {detail}")


def _probe_cpuidle(env: ProbeEnv) -> ProbeOutcome:
    states = env.glob("/sys/devices/system/cpu/cpu0/cpuidle/state*")
    if len(states) >= 2:
        names = [_read_path_text(s / "name") or s.name for s in states]
        return ProbeOutcome("pass", f"{len(states)} idle states ({', '.join(names)})")
    if len(states) == 1:
        return ProbeOutcome("partial", "only 1 cpuidle state exposed")
    return ProbeOutcome("fail", "no cpuidle states found on cpu0")


def _probe_perf_pmu(env: ProbeEnv) -> ProbeOutcome:
    excluded = {"software", "tracepoint", "kprobe", "uprobe", "breakpoint", "msr"}
    pmus = [
        p.name
        for p in env.glob("/sys/bus/event_source/devices/*")
        if p.name not in excluded and ("pmu" in p.name.lower() or "apple" in p.name.lower())
    ]
    if pmus:
        return ProbeOutcome("pass", f"PMU sources={', '.join(pmus)}")
    return ProbeOutcome("fail", "no hardware PMU event sources found")


def _probe_crypto_aes(env: ProbeEnv) -> ProbeOutcome:
    crypto = env.read_text("/proc/crypto") or ""
    drivers = re.findall(r"^driver\s*:\s*(.+)$", crypto, re.MULTILINE)
    hw = [
        d.strip()
        for d in drivers
        if "apple-aes" in d.lower() or "aes-ce" in d.lower() or "aes_ce" in d.lower()
    ]
    if hw:
        unique = sorted(set(hw))
        return ProbeOutcome("pass", f"hardware AES drivers: {', '.join(unique[:4])}")
    return ProbeOutcome("fail", "no apple-aes or ARMv8 CE AES driver registered in /proc/crypto")


def _probe_ane(env: ProbeEnv) -> ProbeOutcome:
    accels = (
        env.glob("/dev/accel/accel*")
        + env.glob("/sys/class/accel/accel*")
        + env.glob("/sys/bus/platform/drivers/*ane*")
        + env.glob("/sys/devices/platform/*ane*")
    )
    if accels:
        return ProbeOutcome("pass", f"ANE device={accels[0].name}")
    return ProbeOutcome("fail", "no Apple Neural Engine accel/platform device found")


def _probe_mte(env: ProbeEnv) -> ProbeOutcome:
    tokens = _cpuinfo_feature_tokens(env)
    if "mte" in tokens:
        return ProbeOutcome("pass", "cpuinfo Features advertises mte")
    return ProbeOutcome("fail", "mte feature flag absent from /proc/cpuinfo")


def _probe_sme(env: ProbeEnv) -> ProbeOutcome:
    tokens = _cpuinfo_feature_tokens(env)
    if "sme" in tokens:
        return ProbeOutcome("pass", "cpuinfo Features advertises sme")
    return ProbeOutcome("fail", "sme feature flag absent from /proc/cpuinfo")


def _probe_idle_power(env: ProbeEnv) -> ProbeOutcome:
    power_readings: list[str] = []
    for hwmon in env.glob("/sys/class/hwmon/hwmon*"):
        name = (_read_path_text(hwmon / "name") or "").lower()
        if not any(tok in name for tok in ("macsmc", "apple")):
            continue
        for pwr in sorted(hwmon.glob("power*_input")):
            raw = _read_path_text(pwr)
            val = _parse_numeric(raw)
            if val is not None and val > 0:
                label = _read_path_text(pwr.with_name(pwr.name.replace("_input", "_label"))) or pwr.name
                power_readings.append(f"{label}={val / 1e6:.2f}W")

    suspended_darts: list[str] = []
    dart_status_paths = (
        env.glob("/sys/bus/platform/drivers/apple-dart/*/power/runtime_status")
        + env.glob("/sys/devices/platform/*dart*/power/runtime_status")
        + env.glob("/sys/devices/platform/*iommu*/power/runtime_status")
    )
    seen_darts: set[str] = set()
    for st_path in dart_status_paths:
        dev_name = st_path.parent.parent.name
        if dev_name in seen_darts:
            continue
        seen_darts.add(dev_name)
        if _read_path_text(st_path) == "suspended":
            suspended_darts.append(dev_name)

    pmgr_idle = False
    pmgr_paths = (
        env.glob("/sys/kernel/debug/apple-pmgr-misc-*/*")
        + env.glob("/sys/kernel/debug/apple-pmgr-misc-*")
        + env.glob("/sys/kernel/debug/apple_pmgr_misc*/*")
        + env.glob("/sys/kernel/debug/apple_pmgr_misc*")
    )
    for p in pmgr_paths:
        if p.is_file():
            text = _read_path_text(p) or ""
            if "tier=idle" in text:
                pmgr_idle = True
                break

    has_low_power = bool(suspended_darts) or pmgr_idle
    if power_readings and has_low_power:
        lp_parts = []
        if suspended_darts:
            lp_parts.append(f"suspended_darts={len(suspended_darts)}({suspended_darts[0]})")
        if pmgr_idle:
            lp_parts.append("pmgr=tier=idle")
        return ProbeOutcome(
            "pass",
            f"hwmon power ({', '.join(power_readings[:2])}), {', '.join(lp_parts)}",
        )
    if power_readings:
        return ProbeOutcome(
            "partial",
            f"hwmon power telemetry live ({', '.join(power_readings[:2])}), no suspended DART or tier=idle reached",
        )
    if has_low_power:
        return ProbeOutcome(
            "partial",
            "DART suspended or tier=idle reached, but macsmc hwmon power*_input telemetry missing",
        )
    return ProbeOutcome("fail", "no macsmc hwmon power telemetry, suspended DART, or apple_pmgr_misc tier=idle found")


def _probe_hibernation(env: ProbeEnv) -> ProbeOutcome:
    states_raw = env.read_text("/sys/power/state") or ""
    if "disk" not in states_raw.split():
        return ProbeOutcome("fail", f"disk hibernation not advertised in /sys/power/state ({states_raw or 'missing'})")

    resume_reasons: list[str] = []
    swaps_raw = env.read_text("/proc/swaps") or ""
    swap_lines = [
        ln.strip()
        for ln in swaps_raw.splitlines()
        if ln.strip() and not ln.strip().lower().startswith("filename")
    ]
    if swap_lines:
        resume_reasons.append(f"swap={swap_lines[0].split()[0]}")

    cmdline = env.read_text("/proc/cmdline") or ""
    for tok in cmdline.split():
        if tok.startswith("resume=") and len(tok) > len("resume="):
            resume_reasons.append(tok)
            break

    sys_resume = env.read_text("/sys/power/resume")
    if sys_resume and sys_resume != "0:0":
        resume_reasons.append(f"sys_resume={sys_resume}")

    if resume_reasons:
        return ProbeOutcome("pass", f"disk in /sys/power/state, {', '.join(resume_reasons)}")
    return ProbeOutcome(
        "partial",
        "disk advertised in /sys/power/state, but no active swap or resume target configured",
    )


def _probe_display_p3(env: ProbeEnv) -> ProbeOutcome:
    internal_conns = env.glob("/sys/class/drm/card*-eDP-*") + env.glob("/sys/class/drm/card*-DSI-*")
    conn_name: str | None = None
    for conn in internal_conns:
        status = _read_path_text(conn / "status")
        modes_raw = _read_path_text(conn / "modes") or ""
        if status == "connected" and any(m.strip() for m in modes_raw.splitlines()):
            conn_name = conn.name
            break
    if not conn_name:
        return ProbeOutcome("fail", "no connected internal display connector found")

    drm_color_evidence: list[str] = []
    p3_verified = False

    color_sysfs_paths = (
        env.glob("/sys/class/drm/card*-eDP-*/colorspace")
        + env.glob("/sys/class/drm/card*-eDP-*/color_space")
        + env.glob("/sys/class/drm/card*-eDP-*/gamut")
        + env.glob("/sys/class/drm/card*-eDP-*/icc_profile")
        + env.glob("/sys/class/drm/card*/colorspace")
        + env.glob("/sys/class/drm/card*/color_space")
        + env.glob("/sys/class/drm/card*/gamut")
        + env.glob("/sys/class/drm/card*/display_p3")
    )
    for p in color_sysfs_paths:
        val = _read_path_text(p)
        if val and val.lower() not in ("0", "none", "off", "default", "srgb"):
            drm_color_evidence.append(f"{p.name}={val}")
            if any(tok in val.lower() for tok in ("p3", "wide", "bt2020")):
                p3_verified = True

    rc_drm, out_drm, _ = env.run_cmd(["drm_info"])
    if rc_drm == 0 and out_drm:
        if "CTM" in out_drm and "GAMMA_LUT" in out_drm:
            drm_color_evidence.append("drm_info:CTM+GAMMA_LUT")
        if any(tok in out_drm.lower() for tok in ("display p3", "dci-p3", "p3_d65", "bt2020")):
            drm_color_evidence.append("drm_info:P3")
            p3_verified = True

    icc_files = (
        env.glob("/usr/share/color/icc/*")
        + env.glob("/usr/share/rouge/color/*")
        + env.glob("/var/lib/colord/icc/*")
    )
    p3_iccs = [f.name for f in icc_files if "p3" in f.name.lower()]

    rc_wl, out_wl, _ = env.run_cmd(["wayland-info"])
    compositor_cm = rc_wl == 0 and (
        "wp_color_manager" in out_wl or "color_management" in out_wl
    )

    if drm_color_evidence and (p3_verified or compositor_cm or p3_iccs):
        extras: list[str] = list(drm_color_evidence)
        if compositor_cm:
            extras.append("compositor=wp_color_manager")
        if p3_iccs:
            extras.append(f"icc={p3_iccs[0]}")
        return ProbeOutcome("pass", f"{conn_name}: {', '.join(extras)}")
    return ProbeOutcome(
        "partial",
        f"{conn_name} active without verified wide-gamut Display P3 color-management pipeline",
    )


def _probe_auto_brightness(env: ProbeEnv) -> ProbeOutcome:
    has_kbd_bl = any(
        (val := _read_path_text(led / "max_brightness")) is not None and val.isdigit() and int(val) > 0
        for led in env.glob("/sys/class/leds/*kbd_backlight*")
    )
    iio_names, als_reading = _read_iio_als_channel(env)
    has_iio = bool(iio_names)

    active_svc: str | None = None
    if env.glob("/run/user/*/rouge-power/power"):
        active_svc = "rouge-power"
    if active_svc is None:
        for cmd, label in (
            (["systemctl", "--user", "is-active", "rouge-auto-brightness"], "rouge-auto-brightness(user)"),
            (["systemctl", "is-active", "rouge-auto-brightness"], "rouge-auto-brightness"),
            (["systemctl", "is-active", "rouge-kbd-light"], "rouge-kbd-light"),
        ):
            rc, out, _ = env.run_cmd(cmd)
            if rc == 0 and out.strip() == "active":
                active_svc = label
                break

    if active_svc and als_reading is not None and has_kbd_bl:
        dev_name, ch_name, val = als_reading
        return ProbeOutcome("pass", f"{active_svc}=active, ALS={dev_name}:{ch_name}={val}")
    if has_kbd_bl and has_iio:
        if active_svc:
            return ProbeOutcome("partial", f"{active_svc}=active, but ALS lux channel unreadable/ENODATA")
        return ProbeOutcome(
            "partial",
            f"kbd_backlight + iio ({iio_names[0]}) present, session auto-brightness inactive",
        )
    return ProbeOutcome("fail", "auto-brightness hardware absent (requires kbd_backlight LED and IIO ALS device)")


def _probe_speaker_dsp_tuning(env: ProbeEnv) -> ProbeOutcome:
    card = _has_apple_audio_card(env)
    if not card:
        return ProbeOutcome("fail", "no macaudio ALSA sound card detected")

    rc_svc, out_svc, _ = env.run_cmd(["systemctl", "is-active", "rouge-audio-dsp"])
    dsp_active = rc_svc == 0 and out_svc.strip() == "active"

    tuning_evidence: str | None = None
    tuning_tokens = ("biquad", "convolver", "equalizer", "fir", "iir", "tuning")
    dsp_profiles = (
        env.glob("/usr/share/rouge/audio-dsp/profiles/*.json")
        + env.glob("/usr/share/rouge/variants/*/audio-dsp/*.json")
        + env.glob("/usr/share/rouge-audio-dsp/profiles/*.json")
        + env.glob("/usr/share/rouge/audio-dsp/profiles/*.toml")
        + env.glob("/usr/share/rouge/variants/*/audio-dsp/*.toml")
        + env.glob("/usr/share/rouge-audio-dsp/profiles/*.toml")
    )
    for prof in dsp_profiles:
        raw = _read_path_text(prof) or ""
        if prof.suffix == ".json":
            try:
                parsed = json.loads(raw)
            except ValueError:
                parsed = None
            if isinstance(parsed, dict):
                dsp_block = parsed.get("dsp")
                if not isinstance(dsp_block, dict):
                    limiter_block = parsed.get("limiter")
                    if isinstance(limiter_block, dict):
                        dsp_block = limiter_block.get("dsp")
                if isinstance(dsp_block, dict) and any(
                    dsp_block.get(k) for k in ("excursion_hp_hz", "eq", "envelope")
                ):
                    tuning_evidence = f"profile={prof.name}"
                    break
        text = raw.lower()
        if any(tok in text for tok in tuning_tokens):
            tuning_evidence = f"profile={prof.name}"
            break

    if tuning_evidence is None:
        pw_confs = (
            env.glob("/usr/share/rouge/pipewire/filter-chain/*.conf")
            + env.glob("/usr/share/rouge/variants/*/pipewire/*.conf")
            + env.glob("/etc/pipewire/filter-chain/*rouge*.conf")
        )
        for conf in pw_confs:
            text = (_read_path_text(conf) or "").lower()
            if "filter-chain" in text or any(tok in text for tok in ("biquad", "convolver", "macaudio")):
                tuning_evidence = f"pipewire={conf.name}"
                break

    if tuning_evidence is None:
        rc_pw, out_pw, _ = env.run_cmd(["pw-cli", "ls", "Node"])
        if rc_pw == 0 and any(tok in out_pw.lower() for tok in ("rouge-speaker-dsp", "effect_input.macaudio")):
            tuning_evidence = "pipewire=filter-chain-node"

    if dsp_active and tuning_evidence:
        return ProbeOutcome("pass", f"card={card}, rouge-audio-dsp=active, {tuning_evidence}")
    if not dsp_active and not tuning_evidence:
        return ProbeOutcome("partial", f"card={card}, rouge-audio-dsp inactive and Phase 2 acoustic tuning profile absent")
    if not dsp_active:
        return ProbeOutcome("partial", f"card={card}, {tuning_evidence} present, rouge-audio-dsp inactive")
    return ProbeOutcome("partial", f"card={card}, rouge-audio-dsp=active (safety clamp only), Phase 2 acoustic tuning profile absent")


def _probe_webcam_pipeline(env: ProbeEnv) -> ProbeOutcome:
    devs = _v4l2_devices(env)
    isp = next(((d, n) for d, n in devs if "isp" in n.lower()), None)
    if isp is None:
        return ProbeOutcome("fail", "no apple-isp V4L2 video device found")

    rc_svc, out_svc, _ = env.run_cmd(["systemctl", "is-active", "rouge-camera-pipeline"])
    if rc_svc == 0 and out_svc.strip() == "active":
        return ProbeOutcome("pass", f"{isp[0]} ({isp[1]}), rouge-camera-pipeline=active")

    virt = next(((d, n) for d, n in devs if any(tok in n.lower() for tok in ("rouge-camera", "denoised"))), None)
    if virt is not None:
        return ProbeOutcome("pass", f"{isp[0]} ({isp[1]}), virtual camera={virt[0]} ({virt[1]})")

    rc_pw, out_pw, _ = env.run_cmd(["pw-cli", "ls", "Node"])
    if rc_pw == 0 and any(tok in out_pw.lower() for tok in ("rouge-camera", "libcamera")):
        return ProbeOutcome("pass", f"{isp[0]} ({isp[1]}), PipeWire/libcamera pipeline node active")

    rc_isp, out_isp, _ = env.run_cmd(["systemctl", "is-active", "rouge-apple-fwextract-isp.service"])
    isp_dats = env.glob("/run/rouge-apple-firmware/firmware/apple/isp_*.dat")
    if rc_isp == 0 and out_isp.strip() == "active" and isp_dats:
        return ProbeOutcome(
            "pass",
            f"{isp[0]} ({isp[1]}), rouge-apple-fwextract-isp active with {len(isp_dats)} ISP tuning file(s) staged",
        )

    return ProbeOutcome("partial", f"{isp[0]} ({isp[1]}) present without active denoised ISP tuning or camera pipeline")


def _probe_haptics_palm(env: ProbeEnv) -> ProbeOutcome:
    names: list[str] = []
    proc_inputs = env.read_text("/proc/bus/input/devices") or ""
    for line in proc_inputs.splitlines():
        if line.startswith("N: Name="):
            names.append(line.split("N: Name=", 1)[1].strip().strip('"'))
    for name_file in env.glob("/sys/class/input/input*/name") + env.glob("/sys/class/input/event*/device/name"):
        val = _read_path_text(name_file)
        if val and val not in names:
            names.append(val)

    trackpad = next((n for n in names if "trackpad" in n.lower() or "touchpad" in n.lower()), None)
    haptic_input = next(
        (n for n in names if any(tok in n.lower() for tok in ("force click", "haptic", "mtp_haptic"))),
        None,
    )
    haptic_mod = env.exists("/sys/module/hid_apple_mtp_haptic") or bool(
        env.glob("/sys/bus/hid/drivers/*haptic*/*")
    )

    if trackpad and (haptic_input or haptic_mod):
        h_desc = haptic_input or "hid_apple_mtp_haptic"
        return ProbeOutcome("pass", f"trackpad={trackpad}, haptic={h_desc}")
    if trackpad:
        return ProbeOutcome("partial", f"trackpad={trackpad} present without Force Click / hid_apple_mtp_haptic device")
    if haptic_input or haptic_mod:
        return ProbeOutcome("partial", f"haptic={haptic_input or 'hid_apple_mtp_haptic'} present without trackpad")
    return ProbeOutcome("fail", "neither Apple trackpad nor Force Click haptic device detected")


def _probe_awdl(env: ProbeEnv) -> ProbeOutcome:
    awdl_nets = env.glob("/sys/class/net/awdl*")
    if awdl_nets:
        return ProbeOutcome("pass", f"AWDL interface={awdl_nets[0].name}")

    rc_iw, out_iw, _ = env.run_cmd(["iw", "dev"])
    if rc_iw == 0 and "awdl" in out_iw.lower():
        return ProbeOutcome("pass", "AWDL interface reported by iw dev")

    for param in env.glob("/sys/module/brcmfmac/parameters/*awdl*"):
        val = (_read_path_text(param) or "").lower()
        if val in ("1", "y", "true", "yes"):
            return ProbeOutcome("pass", f"brcmfmac AWDL enabled ({param.name}={val})")

    wifi = _probe_wifi(env)
    if wifi.state == "pass":
        return ProbeOutcome("partial", f"{wifi.evidence}, no active AWDL interface or brcmfmac AWDL capability")
    return ProbeOutcome("fail", "no Wi-Fi or AWDL interface detected")


def _probe_x86_compat(env: ProbeEnv) -> ProbeOutcome:
    user4k_sysctl = env.read_text("/proc/sys/kernel/user4k")
    cmdline_tokens = (env.read_text("/proc/cmdline") or "").split()
    has_user4k_cmdline = any(
        tok == "user4k" or (tok.startswith("user4k=") and tok.split("=", 1)[1] not in ("", "0", "off", "false"))
        for tok in cmdline_tokens
    )
    has_user4k = (user4k_sysctl is not None and user4k_sysctl not in ("", "0")) or has_user4k_cmdline

    fex_found: str | None = None
    for cand in ("/usr/bin/FEXInterpreter", "/usr/local/bin/FEXInterpreter", "/bin/FEXInterpreter"):
        if env.exists(cand):
            fex_found = cand
            break
    if fex_found is None and env.root == Path("/"):
        fex_found = shutil.which("FEXInterpreter")
    if fex_found is None:
        rc, _, _ = env.run_cmd(["FEXInterpreter", "--version"])
        if rc == 0:
            fex_found = "FEXInterpreter"

    if has_user4k and fex_found:
        return ProbeOutcome("pass", f"kernel user4k enabled, FEXInterpreter={fex_found}")
    if has_user4k:
        return ProbeOutcome("partial", "kernel user4k enabled, FEXInterpreter binary missing")
    if fex_found:
        return ProbeOutcome("partial", f"FEXInterpreter={fex_found} present, kernel user4k not enabled")
    return ProbeOutcome("fail", "neither kernel user4k nor FEXInterpreter found")


MATRIX_PROBES: dict[str, Callable[[ProbeEnv], ProbeOutcome]] = {
    "ane": _probe_ane,
    "auto_brightness": _probe_auto_brightness,
    "av1": _probe_av1,
    "awdl": _probe_awdl,
    "battery": _probe_battery,
    "bluetooth": _probe_bluetooth,
    "boot": _probe_boot,
    "cam_privacy_led": _probe_cam_privacy_led,
    "camera": _probe_camera,
    "capture_privacy_overlay": _probe_capture_privacy_overlay,
    "center_stage": _probe_center_stage,
    "cpu_info": _probe_cpu_info,
    "cpufreq": _probe_cpufreq,
    "cpuidle": _probe_cpuidle,
    "crypto_aes": _probe_crypto_aes,
    "deep_sleep": _probe_deep_sleep,
    "device_security": _probe_device_security,
    "display": _probe_display,
    "display_p3": _probe_display_p3,
    "ext_display": _probe_ext_display,
    "gpu": _probe_gpu,
    "gpu_neural": _probe_gpu_neural,
    "gpu_rt_mesh": _probe_gpu_rt_mesh,
    "haptics_palm": _probe_haptics_palm,
    "headphones": _probe_headphones,
    "hibernation": _probe_hibernation,
    "idle_power": _probe_idle_power,
    "input": _probe_input,
    "jpeg": _probe_jpeg,
    "kbd_backlight": _probe_kbd_backlight,
    "magsafe": _probe_magsafe,
    "mics": _probe_mics,
    "mte": _probe_mte,
    "nfc": _probe_nfc,
    "notch": _probe_notch,
    "nvme": _probe_nvme,
    "nvram": _probe_nvram,
    "perf_pmu": _probe_perf_pmu,
    "power_profiles": _probe_power_profiles,
    "prores": _probe_prores,
    "s2idle": _probe_s2idle,
    "scaler": _probe_scaler,
    "secure_boot": _probe_secure_boot,
    "sensors_aop": _probe_sensors_aop,
    "sep": _probe_sep,
    "smc": _probe_smc,
    "sme": _probe_sme,
    "speaker_dsp_tuning": _probe_speaker_dsp_tuning,
    "speakers": _probe_speakers,
    "tb_p2p": _probe_tb_p2p,
    "thread": _probe_thread,
    "touchid_internal": _probe_touchid_internal,
    "usb": _probe_usb,
    "usb_pd": _probe_usb_pd,
    "video": _probe_video,
    "video_enc": _probe_video_enc,
    "webcam_pipeline": _probe_webcam_pipeline,
    "wifi": _probe_wifi,
    "wifi7": _probe_wifi7,
    "x86_compat": _probe_x86_compat,
}


def load_matrix(matrix_dir: Path = DEFAULT_MATRIX_DIR) -> tuple[dict[str, Any], dict[str, Any], dict[str, dict[str, Any]]]:
    features_data = json.loads((matrix_dir / "features.json").read_text(encoding="utf-8"))
    boards_data = json.loads((matrix_dir / "boards.json").read_text(encoding="utf-8"))
    statuses: dict[str, dict[str, Any]] = {}
    for board in boards_data.get("boards", []):
        bid = board["id"]
        status_path = matrix_dir / "status" / f"{bid}.json"
        if status_path.is_file():
            statuses[bid] = json.loads(status_path.read_text(encoding="utf-8"))
    return features_data, boards_data, statuses


def validate_matrix(matrix_dir: Path = DEFAULT_MATRIX_DIR) -> list[str]:
    """Validate declarative feature/board matrix and per-board status JSON files."""
    errors: list[str] = []
    features_path = matrix_dir / "features.json"
    boards_path = matrix_dir / "boards.json"
    for label, path in (("features.json", features_path), ("boards.json", boards_path)):
        if not path.is_file():
            errors.append(f"missing {label}: {path}")
    if errors:
        return errors

    try:
        features_data = json.loads(features_path.read_text(encoding="utf-8"))
        boards_data = json.loads(boards_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return [f"JSON parse error: {exc}"]

    if features_data.get("schema_version") != 1:
        errors.append("features.json schema_version must be 1")
    if boards_data.get("schema_version") != 1:
        errors.append("boards.json schema_version must be 1")

    categories = features_data.get("categories")
    if not isinstance(categories, list) or not categories:
        errors.append("features.json categories must be a non-empty list")
        cat_ids: set[str] = set()
    else:
        cat_ids = set()
        for cat in categories:
            cid = cat.get("id") if isinstance(cat, dict) else None
            if not isinstance(cid, str) or not cid:
                errors.append(f"invalid category entry: {cat!r}")
            elif cid in cat_ids:
                errors.append(f"duplicate category id: {cid}")
            else:
                cat_ids.add(cid)

    features = features_data.get("features")
    feature_ids: set[str] = set()
    if not isinstance(features, list) or not features:
        errors.append("features.json features must be a non-empty list")
    else:
        for feat in features:
            if not isinstance(feat, dict):
                errors.append(f"invalid feature entry: {feat!r}")
                continue
            fid = feat.get("id")
            if not isinstance(fid, str) or not fid:
                errors.append(f"feature missing string id: {feat!r}")
                continue
            if fid in feature_ids:
                errors.append(f"duplicate feature id: {fid}")
            feature_ids.add(fid)
            if feat.get("category") not in cat_ids:
                errors.append(f"feature {fid!r} references unknown category {feat.get('category')!r}")
            probe = feat.get("probe")
            if probe != "manual" and probe not in MATRIX_PROBES:
                errors.append(f"feature {fid!r} references unregistered probe {probe!r}")
            owner_task = feat.get("owner_task")
            if owner_task is not None and not (isinstance(owner_task, str) and re.match(r"^T\d+$", owner_task)):
                errors.append(f"feature {fid!r} has invalid owner_task {owner_task!r}")
            if not isinstance(feat.get("criterion"), str) or not feat["criterion"].strip():
                errors.append(f"feature {fid!r} missing non-empty criterion")

    boards = boards_data.get("boards")
    board_ids: set[str] = set()
    if not isinstance(boards, list) or not boards:
        errors.append("boards.json boards must be a non-empty list")
    else:
        for board in boards:
            if not isinstance(board, dict):
                errors.append(f"invalid board entry: {board!r}")
                continue
            bid = board.get("id")
            if not isinstance(bid, str) or not bid:
                errors.append(f"board missing id: {board!r}")
                continue
            if bid in board_ids:
                errors.append(f"duplicate board id: {bid}")
            board_ids.add(bid)

            b_feats = board.get("features")
            if not isinstance(b_feats, list) or not b_feats:
                errors.append(f"board {bid!r} features must be a non-empty list")
                continue
            seen_bf: set[str] = set()
            for fid in b_feats:
                if fid not in feature_ids:
                    errors.append(f"board {bid!r} references unknown feature {fid!r}")
                if fid in seen_bf:
                    errors.append(f"board {bid!r} lists duplicate feature {fid!r}")
                seen_bf.add(fid)

            status_path = matrix_dir / "status" / f"{bid}.json"
            if not status_path.is_file():
                errors.append(f"missing status file for board {bid!r}: {status_path}")
                continue
            try:
                status_data = json.loads(status_path.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as exc:
                errors.append(f"failed to parse status/{bid}.json: {exc}")
                continue
            if status_data.get("schema_version") != 1:
                errors.append(f"status/{bid}.json schema_version must be 1")
            if status_data.get("board") != bid:
                errors.append(f"status/{bid}.json board field {status_data.get('board')!r} != {bid!r}")
            s_feats = status_data.get("features")
            if not isinstance(s_feats, dict):
                errors.append(f"status/{bid}.json features must be an object")
                continue
            missing = seen_bf - set(s_feats.keys())
            extra = set(s_feats.keys()) - seen_bf
            if missing:
                errors.append(f"status/{bid}.json missing features: {sorted(missing)}")
            if extra:
                errors.append(f"status/{bid}.json has non-applicable features: {sorted(extra)}")
            for fid, entry in s_feats.items():
                if not isinstance(entry, dict):
                    errors.append(f"status/{bid}.json feature {fid!r} must be an object")
                    continue
                st = entry.get("state")
                if st not in VALID_MATRIX_STATES:
                    errors.append(f"status/{bid}.json feature {fid!r} invalid state {st!r}")
                task = entry.get("task")
                if task is not None and not (isinstance(task, str) and re.match(r"^T\d+$", task)):
                    errors.append(f"status/{bid}.json feature {fid!r} invalid task {task!r}")

    return errors


def detect_board_from_dt(env: ProbeEnv, boards_data: dict[str, Any]) -> str | None:
    raw = env.read_bytes("/sys/firmware/devicetree/base/compatible")
    if not raw:
        return None
    compats = [c.decode("utf-8", "replace").strip() for c in raw.split(b"\x00") if c.strip()]
    for board in boards_data.get("boards", []):
        for target_compat in board.get("dt_compatibles", []):
            if target_compat in compats:
                return str(board["id"])
    return None


def run_matrix_sweep(
    env: ProbeEnv,
    matrix_dir: Path = DEFAULT_MATRIX_DIR,
    board: str | None = None,
    kernel_release: str | None = None,
    image_commit: str | None = None,
    feature_filter: set[str] | None = None,
    timestamp_utc: str | None = None,
) -> dict[str, Any]:
    features_data, boards_data, _ = load_matrix(matrix_dir)
    if board is None:
        board = detect_board_from_dt(env, boards_data)
        if board is None:
            raise ValueError(
                "Could not auto-detect board from /sys/firmware/devicetree/base/compatible; pass --board."
            )

    board_entry = next((b for b in boards_data["boards"] if b["id"] == board), None)
    if board_entry is None:
        valid = [b["id"] for b in boards_data["boards"]]
        raise ValueError(f"Unknown board {board!r}; valid boards: {valid}")

    feat_by_id = {f["id"]: f for f in features_data["features"]}
    applicable = list(board_entry["features"])
    if feature_filter is not None:
        unknown = feature_filter - set(applicable)
        if unknown:
            raise ValueError(f"Unknown feature(s) for board {board!r}: {sorted(unknown)}")
        selected = [fid for fid in applicable if fid in feature_filter]
    else:
        selected = applicable

    kver = kernel_release or env.get_uname_release()
    ts = timestamp_utc or time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())

    results: dict[str, dict[str, Any]] = {}
    counts = {"pass": 0, "partial": 0, "fail": 0, "untested": 0, "manual": 0}
    probed = 0

    for fid in selected:
        fdef = feat_by_id[fid]
        probe_name = fdef["probe"]
        if probe_name == "manual":
            counts["manual"] += 1
            results[fid] = {
                "probe": "manual",
                "state": "manual",
                "evidence": "Manual verification required (skipped during automated sweep).",
            }
            continue

        probe_fn = MATRIX_PROBES[probe_name]
        outcome = probe_fn(env)
        probed += 1
        counts[outcome.state] = counts.get(outcome.state, 0) + 1
        results[fid] = {
            "probe": probe_name,
            "state": outcome.state,
            "evidence": outcome.evidence,
        }

    return {
        "schema_version": 1,
        "board": board,
        "pin": {
            "kernel_release": kver,
            "image_commit": image_commit,
            "timestamp_utc": ts,
        },
        "summary": {
            "applicable": len(selected),
            "probed": probed,
            "manual": counts["manual"],
            "pass": counts["pass"],
            "partial": counts["partial"],
            "fail": counts["fail"],
            "untested": counts["untested"],
        },
        "results": results,
    }


def apply_receipt_to_status(
    matrix_dir: Path,
    receipt: dict[str, Any],
    overwrite_manual: bool = False,
) -> Path:
    features_data, boards_data, statuses = load_matrix(matrix_dir)
    board = receipt["board"]
    board_entry = next((b for b in boards_data["boards"] if b["id"] == board), None)
    if board_entry is None:
        raise ValueError(f"Unknown board in receipt: {board!r}")

    feat_by_id = {f["id"]: f for f in features_data["features"]}
    status_path = matrix_dir / "status" / f"{board}.json"
    status_data = statuses.get(board) or {
        "schema_version": 1,
        "board": board,
        "pin": {"kernel_release": None, "image_commit": None, "updated_utc": None},
        "features": {},
    }

    pin_info = receipt.get("pin", {})
    kver = pin_info.get("kernel_release")
    img_commit = pin_info.get("image_commit")
    updated_utc = pin_info.get("timestamp_utc")
    pin_tag = kver if not img_commit else f"{kver} ({img_commit})"

    status_data["pin"] = {
        "kernel_release": kver or status_data.get("pin", {}).get("kernel_release"),
        "image_commit": img_commit if img_commit is not None else status_data.get("pin", {}).get("image_commit"),
        "updated_utc": updated_utc or status_data.get("pin", {}).get("updated_utc"),
    }

    status_feats: dict[str, Any] = status_data.setdefault("features", {})
    for fid in board_entry["features"]:
        existing = status_feats.get(fid, {
            "state": "untested",
            "pin": None,
            "evidence": "Pending sweep.",
            "task": feat_by_id[fid].get("owner_task"),
        })
        rec = receipt.get("results", {}).get(fid)
        if not rec:
            status_feats[fid] = existing
            continue
        if rec.get("probe") == "manual" and not overwrite_manual:
            status_feats[fid] = existing
            continue
        new_state = rec.get("state")
        if new_state not in VALID_MATRIX_STATES:
            status_feats[fid] = existing
            continue
        task = None if new_state == "pass" else (existing.get("task") or feat_by_id[fid].get("owner_task"))
        status_feats[fid] = {
            "state": new_state,
            "pin": pin_tag,
            "evidence": rec.get("evidence", ""),
            "task": task,
        }

    status_data["features"] = {k: status_feats[k] for k in sorted(status_feats)}
    status_path.parent.mkdir(parents=True, exist_ok=True)
    status_path.write_text(json.dumps(status_data, indent=2) + "\n", encoding="utf-8")
    return status_path


def update_feature_status(
    matrix_dir: Path,
    board: str,
    feature_id: str,
    state: str,
    evidence: str | None = None,
    task: str | None = None,
    clear_task: bool = False,
    kernel_release: str | None = None,
    image_commit: str | None = None,
    updated_utc: str | None = None,
) -> Path:
    if state not in VALID_MATRIX_STATES:
        raise ValueError(f"Invalid state {state!r}; valid: {VALID_MATRIX_STATES}")
    features_data, boards_data, statuses = load_matrix(matrix_dir)
    board_entry = next((b for b in boards_data["boards"] if b["id"] == board), None)
    if board_entry is None:
        raise ValueError(f"Unknown board {board!r}")
    if feature_id not in board_entry["features"]:
        raise ValueError(f"Feature {feature_id!r} is not applicable to board {board!r}")

    feat_by_id = {f["id"]: f for f in features_data["features"]}
    status_path = matrix_dir / "status" / f"{board}.json"
    status_data = statuses[board]
    pin = status_data.setdefault("pin", {"kernel_release": None, "image_commit": None, "updated_utc": None})
    if kernel_release is not None:
        pin["kernel_release"] = kernel_release
    if image_commit is not None:
        pin["image_commit"] = image_commit
    if updated_utc is not None:
        pin["updated_utc"] = updated_utc

    kver = pin.get("kernel_release")
    ic = pin.get("image_commit")
    pin_tag = None if not kver else (kver if not ic else f"{kver} ({ic})")

    entry = status_data["features"][feature_id]
    entry["state"] = state
    if pin_tag is not None:
        entry["pin"] = pin_tag
    if evidence is not None:
        entry["evidence"] = evidence
    if clear_task or state == "pass":
        entry["task"] = None
    elif task is not None:
        entry["task"] = task
    elif entry.get("task") is None:
        entry["task"] = feat_by_id[feature_id].get("owner_task")

    status_path.write_text(json.dumps(status_data, indent=2) + "\n", encoding="utf-8")
    return status_path


def _progress_bar(passed: int, total: int, width: int = 20) -> str:
    if total <= 0:
        return f"`[{'-' * width}]` 0.0%"
    ratio = max(0.0, min(1.0, passed / total))
    filled = int(round(ratio * width))
    pct = (passed / total) * 100.0
    return f"`[{'#' * filled}{'-' * (width - filled)}]` {pct:.1f}%"


def _state_badge(state: str, task: str | None) -> str:
    labels = {
        "pass": "PASS",
        "partial": "PARTIAL",
        "fail": "FAIL",
        "untested": "UNTESTED",
        "na": "N/A",
    }
    label = labels.get(state, state.upper())
    if state != "pass" and state != "na" and task:
        return f"{label} ({task})"
    return label


def render_support_markdown(matrix_dir: Path = DEFAULT_MATRIX_DIR) -> str:
    """Deterministically render SUPPORT.md from declarative matrix and status JSON files."""
    features_data, boards_data, statuses = load_matrix(matrix_dir)
    categories = features_data["categories"]
    features = features_data["features"]
    boards = boards_data["boards"]
    feat_by_id = {f["id"]: f for f in features}

    lines: list[str] = [
        "# Rouge Apple Silicon Hardware Support Scorecard",
        "",
        "Generated deterministically from `hardware/apple/hil/matrix/` via "
        "`python3 -I hardware/apple/hil/rouge-hil.py render-support`.",
        "Do not edit manually.",
        "",
        "## Board Scorecard",
        "",
        "| Board | SoC | Target Pin | Support Progress | Pass / Applicable | Partial | Fail | Untested |",
        "| --- | --- | --- | --- | ---: | ---: | ---: | ---: |",
    ]

    board_counts: dict[str, dict[str, int]] = {}
    for board in boards:
        bid = board["id"]
        st_data = statuses.get(bid, {})
        st_feats = st_data.get("features", {})
        pin = st_data.get("pin", {})
        kver = pin.get("kernel_release")
        commit = pin.get("image_commit")
        if kver and commit:
            pin_str = f"`{kver}` (`{commit}`)"
        elif kver:
            pin_str = f"`{kver}`"
        else:
            pin_str = "_unpinned_"

        counts = {"pass": 0, "partial": 0, "fail": 0, "untested": 0, "na": 0}
        for fid in board["features"]:
            s = st_feats.get(fid, {}).get("state", "untested")
            counts[s] = counts.get(s, 0) + 1
        applicable = len(board["features"]) - counts["na"]
        board_counts[bid] = counts
        bar = _progress_bar(counts["pass"], applicable)
        lines.append(
            f"| `{bid}` — {board['name']} | {board['soc']} | {pin_str} | {bar} | "
            f"{counts['pass']} / {applicable} | {counts['partial']} | {counts['fail']} | {counts['untested']} |"
        )

    lines.extend([
        "",
        "## Category Breakdown",
        "",
        "| Category | " + " | ".join(f"`{b['id']}` ({b['soc']})" for b in boards) + " |",
        "| --- | " + " | ".join("---:" for _ in boards) + " |",
    ])

    for cat in categories:
        cid = cat["id"]
        cat_fids = [f["id"] for f in features if f["category"] == cid]
        row = [cat["name"]]
        for board in boards:
            bid = board["id"]
            b_set = set(board["features"])
            st_feats = statuses.get(bid, {}).get("features", {})
            app = [fid for fid in cat_fids if fid in b_set and st_feats.get(fid, {}).get("state") != "na"]
            passed = sum(1 for fid in app if st_feats.get(fid, {}).get("state") == "pass")
            pct = (passed / len(app) * 100.0) if app else 100.0
            row.append(f"{passed}/{len(app)} ({pct:.0f}%)")
        lines.append("| " + " | ".join(row) + " |")

    lines.extend([
        "",
        "## Feature Matrix",
        "",
    ])

    for cat in categories:
        cid = cat["id"]
        cat_feats = [f for f in features if f["category"] == cid]
        lines.extend([
            f"### {cat['name']}",
            "",
            "| Feature | ID | Probe | " + " | ".join(f"`{b['id']}` ({b['soc']})" for b in boards) + " |",
            "| --- | --- | --- | " + " | ".join("---" for _ in boards) + " |",
        ])
        for feat in cat_feats:
            fid = feat["id"]
            probe_kind = "manual" if feat["probe"] == "manual" else f"`{feat['probe']}`"
            cells = [feat["name"], f"`{fid}`", probe_kind]
            for board in boards:
                bid = board["id"]
                if fid not in board["features"]:
                    cells.append("N/A")
                else:
                    entry = statuses.get(bid, {}).get("features", {}).get(fid, {})
                    cells.append(_state_badge(entry.get("state", "untested"), entry.get("task")))
            lines.append("| " + " | ".join(cells) + " |")
        lines.append("")

    lines.extend([
        "## Open Gaps & Task Mapping",
        "",
    ])

    for board in boards:
        bid = board["id"]
        st_feats = statuses.get(bid, {}).get("features", {})
        gaps = [
            fid
            for fid in board["features"]
            if st_feats.get(fid, {}).get("state", "untested") not in ("pass", "na")
        ]
        lines.append(f"### `{bid}` — {board['name']} ({len(gaps)} remaining)")
        lines.append("")
        if not gaps:
            lines.append("All applicable features passing (100%).")
            lines.append("")
            continue
        lines.extend([
            "| Feature | State | Task | Evidence |",
            "| --- | --- | --- | --- |",
        ])
        for fid in gaps:
            entry = st_feats.get(fid, {})
            st = entry.get("state", "untested").upper()
            task = entry.get("task") or feat_by_id[fid].get("owner_task") or "—"
            ev = (entry.get("evidence") or feat_by_id[fid].get("criterion", "")).replace("|", "\\|")
            lines.append(f"| `{fid}` | {st} | {task} | {ev} |")
        lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def _main_matrix(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(
        prog="rouge-hil.py matrix",
        description="Run read-only automated Apple Silicon hardware validation matrix probes",
    )
    ap.add_argument("--board", default=None, help="Target board ID (default: auto-detect from DT compatible)")
    ap.add_argument("--matrix-dir", type=Path, default=DEFAULT_MATRIX_DIR, help="Path to matrix/ directory")
    ap.add_argument("--root", type=Path, default=Path("/"), help="Filesystem root for probes (default: /)")
    ap.add_argument("--kernel-release", default=None, help="Override kernel release recorded in receipt")
    ap.add_argument("--image-commit", default=None, help="Optional Rouge image commit recorded in receipt")
    ap.add_argument("--features", default=None, help="Comma-separated subset of feature IDs to probe")
    ap.add_argument("--receipt", type=Path, default=None, help="Write structured JSON receipt to file")
    ap.add_argument("--update-status", action="store_true", help="Apply receipt into matrix/status/<board>.json")
    ap.add_argument(
        "--render-support",
        nargs="?",
        const=str(DEFAULT_SUPPORT_MD),
        default=None,
        help="Also render SUPPORT.md (optional output path)",
    )
    ap.add_argument("--json", action="store_true", dest="as_json", help="Print JSON receipt to stdout")
    args = ap.parse_args(argv)

    feature_filter = (
        {f.strip() for f in args.features.split(",") if f.strip()} if args.features else None
    )
    env = ProbeEnv(root=args.root, uname_release=args.kernel_release)
    try:
        receipt = run_matrix_sweep(
            env=env,
            matrix_dir=args.matrix_dir,
            board=args.board,
            kernel_release=args.kernel_release,
            image_commit=args.image_commit,
            feature_filter=feature_filter,
        )
    except (OSError, ValueError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2

    if args.receipt is not None:
        args.receipt.parent.mkdir(parents=True, exist_ok=True)
        args.receipt.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")

    if args.update_status:
        apply_receipt_to_status(args.matrix_dir, receipt)

    if args.render_support is not None:
        out_path = Path(args.render_support)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(render_support_markdown(args.matrix_dir), encoding="utf-8")

    if args.as_json:
        print(json.dumps(receipt, indent=2))
    else:
        s = receipt["summary"]
        print(
            f"[rouge-hil] Matrix sweep board={receipt['board']} "
            f"kernel={receipt['pin']['kernel_release']}: "
            f"pass={s['pass']} partial={s['partial']} fail={s['fail']} "
            f"untested={s['untested']} manual={s['manual']} (total={s['applicable']})"
        )
        for fid, res in receipt["results"].items():
            print(f"  [{res['state'].upper():8s}] {fid}: {res['evidence']}")
    return 0


def _main_matrix_update(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(
        prog="rouge-hil.py matrix-update",
        description="Apply a sweep receipt or update a single feature cell in matrix/status/<board>.json",
    )
    ap.add_argument("--matrix-dir", type=Path, default=DEFAULT_MATRIX_DIR, help="Path to matrix/ directory")
    ap.add_argument("--board", default=None, help="Target board ID (inferred from --receipt when provided)")
    ap.add_argument("--receipt", type=Path, default=None, help="Import a JSON receipt produced by `matrix`")
    ap.add_argument("--feature", default=None, help="Single feature ID to update (e.g. manual check)")
    ap.add_argument("--state", choices=VALID_MATRIX_STATES, default=None, help="New state for --feature")
    ap.add_argument("--evidence", default=None, help="Evidence summary for --feature")
    ap.add_argument("--task", default=None, help="Owning task ID (e.g. T600) for --feature")
    ap.add_argument("--clear-task", action="store_true", help="Clear owning task link for --feature")
    ap.add_argument("--kernel-release", default=None, help="Pin kernel release")
    ap.add_argument("--image-commit", default=None, help="Pin image commit")
    ap.add_argument(
        "--render-support",
        nargs="?",
        const=str(DEFAULT_SUPPORT_MD),
        default=None,
        help="Also render SUPPORT.md (optional output path)",
    )
    args = ap.parse_args(argv)

    try:
        if args.receipt is not None:
            receipt = json.loads(args.receipt.read_text(encoding="utf-8"))
            if args.board:
                receipt["board"] = args.board
            if args.kernel_release:
                receipt.setdefault("pin", {})["kernel_release"] = args.kernel_release
            if args.image_commit:
                receipt.setdefault("pin", {})["image_commit"] = args.image_commit
            path = apply_receipt_to_status(args.matrix_dir, receipt)
            print(f"[rouge-hil] Updated {path} from receipt {args.receipt}")
        elif args.feature and args.state and args.board:
            path = update_feature_status(
                matrix_dir=args.matrix_dir,
                board=args.board,
                feature_id=args.feature,
                state=args.state,
                evidence=args.evidence,
                task=args.task,
                clear_task=args.clear_task,
                kernel_release=args.kernel_release,
                image_commit=args.image_commit,
                updated_utc=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            )
            print(f"[rouge-hil] Updated {args.board}/{args.feature} -> {args.state} in {path}")
        else:
            print(
                "ERROR: supply either --receipt <file> or (--board <id> --feature <id> --state <state>).",
                file=sys.stderr,
            )
            return 2
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2

    if args.render_support is not None:
        out_path = Path(args.render_support)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(render_support_markdown(args.matrix_dir), encoding="utf-8")
        print(f"[rouge-hil] Rendered {out_path}")
    return 0


def _main_render_support(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(
        prog="rouge-hil.py render-support",
        description="Render deterministic SUPPORT.md scorecard from hardware/apple/hil/matrix/",
    )
    ap.add_argument("--matrix-dir", type=Path, default=DEFAULT_MATRIX_DIR, help="Path to matrix/ directory")
    ap.add_argument("--output", type=Path, default=DEFAULT_SUPPORT_MD, help="Output Markdown path")
    ap.add_argument("--check", action="store_true", help="Exit 1 if output file differs from rendered scorecard")
    ap.add_argument("--stdout", action="store_true", help="Print rendered Markdown to stdout instead of writing")
    args = ap.parse_args(argv)

    errors = validate_matrix(args.matrix_dir)
    if errors:
        print("ERROR: invalid matrix:", file=sys.stderr)
        for item in errors:
            print(f"  - {item}", file=sys.stderr)
        return 1

    rendered = render_support_markdown(args.matrix_dir)
    if args.stdout:
        sys.stdout.write(rendered)
        return 0
    if args.check:
        if not args.output.is_file() or args.output.read_text(encoding="utf-8") != rendered:
            print(f"DRIFT: {args.output} is out of date; run `rouge-hil.py render-support`.", file=sys.stderr)
            return 1
        print(f"[rouge-hil] SUPPORT.md up to date: {args.output}")
        return 0

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(rendered, encoding="utf-8")
    print(f"[rouge-hil] Rendered {args.output}")
    return 0


def _main_validate_matrix(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(
        prog="rouge-hil.py validate-matrix",
        description="Validate hardware/apple/hil/matrix/ schema and board status integrity",
    )
    ap.add_argument("--matrix-dir", type=Path, default=DEFAULT_MATRIX_DIR, help="Path to matrix/ directory")
    args = ap.parse_args(argv)

    errors = validate_matrix(args.matrix_dir)
    if errors:
        print(f"INVALID matrix in {args.matrix_dir}:", file=sys.stderr)
        for item in errors:
            print(f"  - {item}", file=sys.stderr)
        return 1
    features_data, boards_data, _ = load_matrix(args.matrix_dir)
    board_summary = ", ".join(f"{b['id']}={len(b['features'])}" for b in boards_data["boards"])
    print(
        f"[rouge-hil] Matrix OK: {len(features_data['features'])} features, "
        f"{len(boards_data['boards'])} boards ({board_summary})"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    effective_argv = list(sys.argv[1:] if argv is None else argv)
    if effective_argv:
        if effective_argv[0] == "matrix":
            return _main_matrix(effective_argv[1:])
        if effective_argv[0] == "matrix-update":
            return _main_matrix_update(effective_argv[1:])
        if effective_argv[0] == "render-support":
            return _main_render_support(effective_argv[1:])
        if effective_argv[0] == "validate-matrix":
            return _main_validate_matrix(effective_argv[1:])
        if "--matrix" in effective_argv:
            rest = [a for a in effective_argv if a != "--matrix"]
            return _main_matrix(rest)

    ap = argparse.ArgumentParser(
        description=(
            "Rouge Apple Silicon Hardware-in-the-Loop Regression Suite "
            "(also supports subcommands: matrix, matrix-update, render-support, validate-matrix)"
        )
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
