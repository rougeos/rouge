#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 The Rouge Authors
"""
power-bench: Deterministic Apple Silicon power, battery, and idle-wakeup harness.

Pure Python 3 stdlib (runs cleanly under `python3 -IB`) measurement and
comparison tool for Apple Silicon Linux targets (M1 through M5+). Works both
locally on the target and remotely over SSH (`--ssh user@host`) by streaming
itself to `python3 -IB -` with zero files installed permanently on the target.

Subcommands:
  measure     Run standardized power/efficiency workloads and emit JSON/Markdown.
  compare     Diff two JSON reports with power, battery-life, IRQ, and wakeup gates.
  idle-audit  Run a focused daemon wakeup audit and emit a Markdown/JSON report.
  history     Render chronological JSONL power history to spot gradual load creep.
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import json
import math
import mmap
import os
import re
import shlex
import shutil
import signal
import stat
import statistics
import struct
import subprocess
import sys
import tempfile
import threading
import time
from dataclasses import dataclass, field
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, Callable, Iterable

try:
    import fcntl
except ImportError:  # pragma: no cover - non-POSIX fallback
    fcntl = None  # type: ignore[assignment]

SCHEMA_VERSION = 1
TOOL_NAME = "rouge-power-bench"

STANDARD_WORKLOADS: tuple[str, ...] = (
    "dpms-off",
    "static-idle",
    "idle-audit",
    "light-desktop",
    "windowed-video",
    "browser-video",
    "scroll",
    "wkdm-zram",
)

COMMAND_WORKLOADS: frozenset[str] = frozenset(
    {"light-desktop", "windowed-video", "browser-video", "scroll"}
)

IDLE_WORKLOADS: tuple[str, ...] = ("dpms-off", "static-idle", "idle-audit")

SCREEN_ON_WORKLOADS: frozenset[str] = frozenset(
    {
        "static-idle",
        "idle-audit",
        "light-desktop",
        "windowed-video",
        "browser-video",
        "scroll",
    }
)

# Measurement duration presets: profile -> (duration_s, settle_s)
MEASUREMENT_PROFILES: dict[str, tuple[float, float]] = {
    "quick": (15.0, 3.0),
    "standard": (60.0, 5.0),
    "steady": (300.0, 10.0),
}

BRIGHTNESS_MISMATCH_TOLERANCE_PCT = 2.0

DEFAULT_SETTLE_S = 5.0
DEFAULT_DURATION_S = 15.0
DEFAULT_IDLE_AUDIT_DURATION_S = 30.0
DEFAULT_INTERVAL_S = 0.5
DEFAULT_MAX_IDLE_WAKES_PER_MIN = 5.0
DEFAULT_TOP_PROCS = 25
DEFAULT_ZRAM_PAGE_SIZE = 16384
DEFAULT_ZRAM_PAGES_PER_PATTERN = 4096
DEFAULT_ZRAM_MAX_MB = 256
DEFAULT_SCROLL_HZ = 60.0
DEFAULT_LIGHT_NUDGE_INTERVAL_S = 2.0
DEFAULT_SCROLL_FLIP_INTERVAL_S = 2.0
DEFAULT_SCROLL_HI_RES_STEP = 15

BROWSER_CANDIDATES: tuple[str, ...] = ("chromium", "google-chrome", "firefox")

# Linux uinput / input-event-codes constants (aarch64 and x86_64 share asm-generic ioctl layout).
EV_SYN = 0x00
SYN_REPORT = 0x00
EV_KEY = 0x01
BTN_LEFT = 0x110
EV_REL = 0x02
REL_X = 0x00
REL_Y = 0x01
REL_WHEEL = 0x08
REL_WHEEL_HI_RES = 0x0B

BUS_VIRTUAL = 0x06
UINPUT_MAX_NAME_SIZE = 80
UINPUT_SETUP_STRUCT = "<4H80sI"  # struct uinput_setup (92 bytes)
INPUT_EVENT_STRUCT = "<qqHHi"  # struct input_event on 64-bit Linux (24 bytes)

UI_DEV_CREATE = 0x00005501  # _IO('U', 1)
UI_DEV_DESTROY = 0x00005502  # _IO('U', 2)
UI_DEV_SETUP = 0x405C5503  # _IOW('U', 3, sizeof(struct uinput_setup) == 92)
UI_SET_EVBIT = 0x40045564  # _IOW('U', 100, int)
UI_SET_KEYBIT = 0x40045565  # _IOW('U', 101, int)
UI_SET_RELBIT = 0x40045566  # _IOW('U', 102, int)

# IRQ category matchers (case-insensitive substring/regex on /proc/interrupts description).
IRQ_CATEGORY_PATTERNS: tuple[tuple[str, re.Pattern[str]], ...] = (
    ("gpu", re.compile(r"\b(?:agx|aurora|gpu|sgx)\b|drm.*gpu|apple-gpu", re.IGNORECASE)),
    ("dcp", re.compile(r"\b(?:dcp|disp|disp0|iomfb|dptx|hdmi|dp-alt)\b|apple-dcp", re.IGNORECASE)),
    ("avd", re.compile(r"\b(?:avd|vdec|isp)\b|apple-avd", re.IGNORECASE)),
    ("mailbox", re.compile(r"\b(?:mbox|mailbox|rtkit|asc|smc)\b|apple-mbox", re.IGNORECASE)),
)

HEADLINE_RAIL_PRIORITIES: tuple[str, ...] = (
    "total system power",
    "system power",
    "total power",
    "pmu system power",
    "dc in power",
    "battery power",
)

SOC_TEMP_TOKENS: tuple[str, ...] = ("soc", "die", "pmu", "cpu", "gpu", "cluster", "ecpu", "pcpu")


@dataclass(frozen=True)
class SystemPaths:
    """Injectable filesystem and runtime roots for local execution and offline tests."""

    sys_root: Path = Path("/sys")
    proc_root: Path = Path("/proc")
    dev_root: Path = Path("/dev")
    page_size: int | None = None
    clk_tck: int | None = None
    exclude_pids: frozenset[int] | None = None
    allow_systemctl: bool = True
    uinput_factory: Callable[[Path, str, tuple[int, ...], tuple[int, ...]], Any] | None = None
    which_fn: Callable[[str], str | None] | None = None

    def effective_page_size(self) -> int:
        if self.page_size is not None:
            return self.page_size
        try:
            return int(os.sysconf("SC_PAGESIZE"))
        except (ValueError, OSError, AttributeError):
            return DEFAULT_ZRAM_PAGE_SIZE

    def effective_clk_tck(self) -> int:
        if self.clk_tck is not None:
            return self.clk_tck
        try:
            return int(os.sysconf("SC_CLK_TCK"))
        except (ValueError, OSError, AttributeError):
            return 100

    def effective_exclude_pids(self) -> frozenset[int]:
        if self.exclude_pids is not None:
            return self.exclude_pids
        return frozenset({os.getpid()})

    def which(self, binary: str) -> str | None:
        if self.which_fn is not None:
            return self.which_fn(binary)
        return shutil.which(binary)


@dataclass(frozen=True)
class ProcSample:
    pid: int
    comm: str
    starttime: int
    cpu_ticks: int
    voluntary: int
    nonvoluntary: int
    unit: str
    is_kernel: bool = False


# ---------------------------------------------------------------------------
# Pure utility helpers
# ---------------------------------------------------------------------------


def _natural_key(text: str) -> list[int | str]:
    return [int(tok) if tok.isdigit() else tok.lower() for tok in re.split(r"(\d+)", text)]


def _read_text(path: Path) -> str | None:
    try:
        return path.read_text(encoding="utf-8", errors="replace").strip()
    except OSError:
        return None


def _read_int(path: Path) -> int | None:
    raw = _read_text(path)
    if raw is None:
        return None
    try:
        return int(raw.split()[0])
    except (ValueError, IndexError):
        return None


def _write_text(path: Path, value: str) -> None:
    path.write_text(value, encoding="utf-8")


def _percentile(sorted_values: list[float], fraction: float) -> float:
    """Linear-interpolated percentile over a non-empty sorted list."""
    n = len(sorted_values)
    if n == 1:
        return sorted_values[0]
    pos = fraction * (n - 1)
    low = int(math.floor(pos))
    high = int(math.ceil(pos))
    if low == high:
        return sorted_values[low]
    weight = pos - low
    return sorted_values[low] * (1.0 - weight) + sorted_values[high] * weight


def summarize_series(values: Iterable[float]) -> dict[str, Any] | None:
    """Compute count, median, mean, min, max, and p95 for a numeric series."""
    clean = sorted(float(v) for v in values if isinstance(v, (int, float)) and not math.isnan(v))
    if not clean:
        return None
    return {
        "count": len(clean),
        "median": round(statistics.median(clean), 4),
        "mean": round(statistics.fmean(clean), 4),
        "min": round(clean[0], 4),
        "max": round(clean[-1], 4),
        "p95": round(_percentile(clean, 0.95), 4),
    }


def parse_cpu_list(text: str | None) -> list[int]:
    """Parse Linux cpulist or space-separated CPU IDs (e.g. '0-3,6' or '4 5 6 7')."""
    if not text:
        return []
    cpus: set[int] = set()
    for token in re.split(r"[\s,]+", text.strip()):
        if not token:
            continue
        if "-" in token:
            parts = token.split("-", 1)
            if parts[0].isdigit() and parts[1].isdigit():
                lo, hi = int(parts[0]), int(parts[1])
                if lo <= hi:
                    cpus.update(range(lo, hi + 1))
        elif token.isdigit():
            cpus.add(int(token))
    return sorted(cpus)


def extract_cgroup_unit(cgroup_text: str | None) -> str:
    """Extract a concise systemd unit or cgroup name from /proc/<pid>/cgroup."""
    if not cgroup_text:
        return "-"
    best_path = ""
    for line in cgroup_text.splitlines():
        parts = line.split(":", 2)
        if len(parts) != 3:
            continue
        hier, controllers, path = parts
        if hier == "0" or "systemd" in controllers or not best_path:
            best_path = path.strip()
            if hier == "0":
                break
    if not best_path or best_path == "/":
        return "root"
    segments = [seg for seg in best_path.split("/") if seg]
    for seg in reversed(segments):
        if seg.endswith((".service", ".scope", ".mount", ".socket", ".timer")):
            return seg
    return segments[-1] if segments else "root"


# ---------------------------------------------------------------------------
# Telemetry discovery & collection
# ---------------------------------------------------------------------------


def find_battery_dir(paths: SystemPaths) -> Path | None:
    ps_dir = paths.sys_root / "class" / "power_supply"
    if not ps_dir.is_dir():
        return None
    preferred = ps_dir / "macsmc-battery"
    if preferred.is_dir():
        return preferred
    try:
        entries = sorted(ps_dir.iterdir(), key=lambda p: _natural_key(p.name))
    except OSError:
        return None
    for entry in entries:
        if (_read_text(entry / "type") or "").lower() == "battery":
            return entry
    return None


def detect_power_source(paths: SystemPaths, battery_status: str | None) -> str:
    status_norm = (battery_status or "").strip().lower()
    if status_norm == "discharging":
        return "battery"
    ps_dir = paths.sys_root / "class" / "power_supply"
    if ps_dir.is_dir():
        try:
            entries = sorted(ps_dir.iterdir(), key=lambda p: _natural_key(p.name))
        except OSError:
            entries = []
        for entry in entries:
            ps_type = (_read_text(entry / "type") or "").strip().lower()
            if ps_type in ("mains", "usb", "usb_pd", "usb_c", "usb_dcp", "usb_cdp"):
                if _read_int(entry / "online") == 1:
                    return "ac"
    if status_norm in ("charging", "full", "not charging"):
        return "ac"
    return "unknown"


def read_battery_snapshot(paths: SystemPaths) -> dict[str, Any] | None:
    bat_dir = find_battery_dir(paths)
    if bat_dir is None:
        return None

    power_now_uw = _read_int(bat_dir / "power_now")
    voltage_now_uv = _read_int(bat_dir / "voltage_now")
    current_now_ua = _read_int(bat_dir / "current_now")
    capacity = _read_int(bat_dir / "capacity")
    status = _read_text(bat_dir / "status")

    energy_full_uwh = _read_int(bat_dir / "energy_full")
    energy_full_design_uwh = _read_int(bat_dir / "energy_full_design")

    # Fallback for drivers exposing charge_full (uAh) + voltage (uV) instead of energy_full (uWh).
    ref_voltage_uv = _read_int(bat_dir / "voltage_min_design") or voltage_now_uv
    if energy_full_uwh is None and ref_voltage_uv is not None:
        charge_full_uah = _read_int(bat_dir / "charge_full")
        if charge_full_uah is not None:
            energy_full_uwh = int((charge_full_uah * ref_voltage_uv) / 1_000_000)
    if energy_full_design_uwh is None and ref_voltage_uv is not None:
        charge_design_uah = _read_int(bat_dir / "charge_full_design")
        if charge_design_uah is not None:
            energy_full_design_uwh = int((charge_design_uah * ref_voltage_uv) / 1_000_000)

    # Fallback power_now from voltage * current if power_now file is absent.
    if power_now_uw is None and voltage_now_uv is not None and current_now_ua is not None:
        power_now_uw = int((voltage_now_uv * current_now_ua) / 1_000_000)

    return {
        "device": bat_dir.name,
        "status": status,
        "power_source": detect_power_source(paths, status),
        "capacity_pct": capacity,
        "power_now_w": round(power_now_uw / 1_000_000.0, 4) if power_now_uw is not None else None,
        "voltage_now_v": round(voltage_now_uv / 1_000_000.0, 4) if voltage_now_uv is not None else None,
        "current_now_a": round(current_now_ua / 1_000_000.0, 4) if current_now_ua is not None else None,
        "energy_full_wh": round(energy_full_uwh / 1_000_000.0, 4) if energy_full_uwh is not None else None,
        "energy_full_design_wh": (
            round(energy_full_design_uwh / 1_000_000.0, 4)
            if energy_full_design_uwh is not None
            else None
        ),
    }


def summarize_battery(
    snapshots: list[dict[str, Any]],
    headline_mean_w: float | None,
) -> dict[str, Any] | None:
    if not snapshots:
        return None
    first = snapshots[0]
    last = snapshots[-1]
    power_vals = [abs(s["power_now_w"]) for s in snapshots if s.get("power_now_w") is not None]
    signed_power_vals = [s["power_now_w"] for s in snapshots if s.get("power_now_w") is not None]
    voltage_vals = [s["voltage_now_v"] for s in snapshots if s.get("voltage_now_v") is not None]
    current_vals = [s["current_now_a"] for s in snapshots if s.get("current_now_a") is not None]

    energy_full_wh = last.get("energy_full_wh") or first.get("energy_full_wh")
    energy_full_design_wh = last.get("energy_full_design_wh") or first.get("energy_full_design_wh")
    power_summary = summarize_series(power_vals)
    signed_summary = summarize_series(signed_power_vals)

    effective_mean_w = headline_mean_w
    if (effective_mean_w is None or effective_mean_w <= 0) and power_summary is not None:
        effective_mean_w = power_summary["mean"]

    projected_hours: float | None = None
    if energy_full_wh and effective_mean_w and effective_mean_w > 0:
        projected_hours = round(energy_full_wh / effective_mean_w, 2)

    return {
        "device": last["device"],
        "status": last["status"],
        "power_source": last["power_source"],
        "capacity_start_pct": first.get("capacity_pct"),
        "capacity_end_pct": last.get("capacity_pct"),
        "voltage_now_v": round(statistics.fmean(voltage_vals), 4) if voltage_vals else None,
        "current_now_a": round(statistics.fmean(current_vals), 4) if current_vals else None,
        "power_now_abs_w": power_summary,
        "power_now_signed_w": signed_summary,
        "energy_full_wh": energy_full_wh,
        "energy_full_design_wh": energy_full_design_wh,
        "projected_battery_hours": projected_hours,
    }


def discover_macsmc_hwmon_dirs(paths: SystemPaths) -> list[tuple[str, Path]]:
    hwmon_root = paths.sys_root / "class" / "hwmon"
    if not hwmon_root.is_dir():
        return []
    found: list[tuple[str, Path]] = []
    try:
        dirs = sorted(hwmon_root.glob("hwmon*"), key=lambda p: _natural_key(p.name))
    except OSError:
        return []
    for hwdir in dirs:
        if not hwdir.is_dir():
            continue
        name = _read_text(hwdir / "name") or ""
        if "macsmc" in name.lower():
            found.append((name, hwdir))
    return found


def read_hwmon_snapshot(paths: SystemPaths) -> dict[str, Any]:
    devices: list[str] = []
    power_w: dict[str, float] = {}
    temp_c: dict[str, float] = {}

    for dev_name, hwdir in discover_macsmc_hwmon_dirs(paths):
        devices.append(dev_name)
        try:
            power_inputs = sorted(hwdir.glob("power*_input"), key=lambda p: _natural_key(p.name))
        except OSError:
            power_inputs = []
        for pfile in power_inputs:
            prefix = pfile.name[: -len("_input")]
            label = _read_text(hwdir / f"{prefix}_label") or prefix
            raw_uw = _read_int(pfile)
            if raw_uw is not None:
                key = label if label not in power_w else f"{label} ({hwdir.name}/{prefix})"
                power_w[key] = raw_uw / 1_000_000.0

        try:
            temp_inputs = sorted(hwdir.glob("temp*_input"), key=lambda p: _natural_key(p.name))
        except OSError:
            temp_inputs = []
        for tfile in temp_inputs:
            prefix = tfile.name[: -len("_input")]
            label = _read_text(hwdir / f"{prefix}_label") or prefix
            raw_mc = _read_int(tfile)
            if raw_mc is not None:
                key = label if label not in temp_c else f"{label} ({hwdir.name}/{prefix})"
                temp_c[key] = raw_mc / 1000.0

    return {"devices": devices, "power_w": power_w, "temp_c": temp_c}


def summarize_hwmon(snapshots: list[dict[str, Any]]) -> dict[str, Any]:
    devices: list[str] = []
    seen_devs: set[str] = set()
    power_series: dict[str, list[float]] = {}
    temp_series: dict[str, list[float]] = {}

    for snap in snapshots:
        for dev in snap.get("devices", []):
            if dev not in seen_devs:
                seen_devs.add(dev)
                devices.append(dev)
        for label, val in snap.get("power_w", {}).items():
            power_series.setdefault(label, []).append(val)
        for label, val in snap.get("temp_c", {}).items():
            temp_series.setdefault(label, []).append(val)

    power_rails_w: dict[str, Any] = {}
    for label in sorted(power_series, key=_natural_key):
        stats = summarize_series(power_series[label])
        if stats is not None:
            power_rails_w[label] = stats

    temp_sensors: dict[str, Any] = {}
    soc_max_candidates: list[float] = []
    all_max_candidates: list[float] = []
    for label in sorted(temp_series, key=_natural_key):
        stats = summarize_series(temp_series[label])
        if stats is not None:
            temp_sensors[label] = {
                "median": stats["median"],
                "max": stats["max"],
                "min": stats["min"],
            }
            all_max_candidates.append(stats["max"])
            label_l = label.lower()
            if any(tok in label_l for tok in SOC_TEMP_TOKENS):
                soc_max_candidates.append(stats["max"])

    max_temp_c = round(max(all_max_candidates), 2) if all_max_candidates else None
    max_soc_temp_c = (
        round(max(soc_max_candidates), 2)
        if soc_max_candidates
        else max_temp_c
    )

    return {
        "devices": devices,
        "power_rails_w": power_rails_w,
        "temp_summary_c": {
            "max_soc_temp_c": max_soc_temp_c,
            "max_temp_c": max_temp_c,
            "sensors": temp_sensors,
        },
    }


def select_headline_power(
    hwmon_summary: dict[str, Any],
    battery_summary: dict[str, Any] | None,
) -> tuple[str | None, dict[str, Any] | None]:
    """Select the primary system power rail deterministically."""
    rails: dict[str, Any] = hwmon_summary.get("power_rails_w", {})
    if rails:
        lower_map = {k.lower(): k for k in rails}
        for preferred in HEADLINE_RAIL_PRIORITIES:
            if preferred in lower_map:
                key = lower_map[preferred]
                return key, rails[key]
        for preferred in HEADLINE_RAIL_PRIORITIES:
            for low_k, orig_k in lower_map.items():
                if preferred in low_k:
                    return orig_k, rails[orig_k]
        first_key = next(iter(rails))
        return first_key, rails[first_key]

    if battery_summary and battery_summary.get("power_now_abs_w"):
        return f"{battery_summary['device']}.power_now", battery_summary["power_now_abs_w"]
    return None, None


def _classify_irq(description: str) -> str | None:
    for category, pattern in IRQ_CATEGORY_PATTERNS:
        if pattern.search(description):
            return category
    return None


def read_interrupts_snapshot(paths: SystemPaths) -> dict[str, tuple[int, str]]:
    """Parse /proc/interrupts into {irq_id: (total_count, description)}."""
    text = _read_text(paths.proc_root / "interrupts")
    if not text:
        return {}
    lines = text.splitlines()
    if not lines:
        return {}
    header_tokens = lines[0].split()
    num_cpus = sum(1 for tok in header_tokens if tok.startswith("CPU"))
    if num_cpus <= 0:
        return {}

    result: dict[str, tuple[int, str]] = {}
    for line in lines[1:]:
        if ":" not in line:
            continue
        irq_part, rest = line.split(":", 1)
        irq_id = irq_part.strip()
        tokens = rest.split()
        if not tokens:
            continue
        counts: list[int] = []
        idx = 0
        while idx < len(tokens) and idx < num_cpus and tokens[idx].isdigit():
            counts.append(int(tokens[idx]))
            idx += 1
        if not counts:
            continue
        desc = " ".join(tokens[idx:]).strip()
        result[irq_id] = (sum(counts), desc)
    return result


def diff_interrupts(
    start: dict[str, tuple[int, str]],
    end: dict[str, tuple[int, str]],
    elapsed_s: float,
) -> dict[str, Any]:
    elapsed = max(elapsed_s, 1e-6)
    matched_lines: list[dict[str, Any]] = []
    cat_totals: dict[str, float] = {"gpu": 0.0, "dcp": 0.0, "mailbox": 0.0, "avd": 0.0}
    matched_total = 0.0

    for irq_id, (end_count, desc) in end.items():
        category = _classify_irq(desc)
        if category is None:
            continue
        start_count = start.get(irq_id, (end_count, desc))[0]
        delta = max(0, end_count - start_count)
        rate = delta / elapsed
        cat_totals[category] += rate
        matched_total += rate
        matched_lines.append(
            {
                "irq": irq_id,
                "category": category,
                "description": desc,
                "delta": delta,
                "irq_per_sec": round(rate, 3),
            }
        )

    matched_lines.sort(key=lambda item: (-item["irq_per_sec"], _natural_key(item["irq"])))
    return {
        "gpu_irq_per_sec": round(cat_totals["gpu"], 3),
        "dcp_irq_per_sec": round(cat_totals["dcp"], 3),
        "mailbox_irq_per_sec": round(cat_totals["mailbox"], 3),
        "avd_irq_per_sec": round(cat_totals["avd"], 3),
        "matched_total_irq_per_sec": round(matched_total, 3),
        "lines": matched_lines,
    }


PF_KTHREAD = 0x00200000


def _parse_proc_stat(stat_text: str) -> tuple[str, int, int, bool] | None:
    """Return (comm, cpu_ticks, starttime, is_kernel) from /proc/<pid>/stat."""
    lparen = stat_text.find("(")
    rparen = stat_text.rfind(")")
    if lparen == -1 or rparen == -1 or rparen <= lparen:
        return None
    comm = stat_text[lparen + 1 : rparen]
    fields = stat_text[rparen + 2 :].split()
    # fields[0] is field 3 (state); ppid=field 4 (idx 1), flags=field 9 (idx 6),
    # utime=field 14 (idx 11), stime=field 15 (idx 12), starttime=field 22 (idx 19).
    if len(fields) < 20:
        return None
    try:
        ppid = int(fields[1])
        flags = int(fields[6])
        utime = int(fields[11])
        stime = int(fields[12])
        starttime = int(fields[19])
    except ValueError:
        return None
    is_kernel = (ppid == 2) or bool(flags & PF_KTHREAD)
    return comm, utime + stime, starttime, is_kernel


def _parse_proc_status_switches(status_text: str) -> tuple[int, int]:
    vol = 0
    nonvol = 0
    for line in status_text.splitlines():
        if line.startswith("voluntary_ctxt_switches:"):
            parts = line.split(":", 1)[1].strip().split()
            if parts and parts[0].isdigit():
                vol = int(parts[0])
        elif line.startswith("nonvoluntary_ctxt_switches:"):
            parts = line.split(":", 1)[1].strip().split()
            if parts and parts[0].isdigit():
                nonvol = int(parts[0])
    return vol, nonvol


def read_processes_snapshot(paths: SystemPaths) -> dict[int, ProcSample]:
    """Snapshot per-PID CPU ticks, context switches, and cgroup unit cleanly."""
    exclude = paths.effective_exclude_pids()
    samples: dict[int, ProcSample] = {}
    try:
        entries = list(paths.proc_root.iterdir())
    except OSError:
        return samples

    for entry in entries:
        if not entry.name.isdigit():
            continue
        pid = int(entry.name)
        if pid in exclude:
            continue
        try:
            stat_text = (entry / "stat").read_text(encoding="utf-8", errors="replace")
            status_text = (entry / "status").read_text(encoding="utf-8", errors="replace")
            cgroup_text = _read_text(entry / "cgroup")
        except (FileNotFoundError, ProcessLookupError, PermissionError, OSError):
            continue

        parsed = _parse_proc_stat(stat_text)
        if parsed is None:
            continue
        comm, cpu_ticks, starttime, is_kernel = parsed
        if pid == 2:
            is_kernel = True
        vol, nonvol = _parse_proc_status_switches(status_text)
        # Sum per-thread context switches when /proc/<pid>/task/*/status is present
        # so multi-threaded daemons (e.g. Tokio workers) do not hide idle wakeups
        # behind a quiet main thread.
        task_dir = entry / "task"
        if task_dir.is_dir():
            t_vol = 0
            t_nonvol = 0
            saw_task = False
            try:
                for tid_entry in task_dir.iterdir():
                    if not tid_entry.name.isdigit():
                        continue
                    try:
                        t_status = (tid_entry / "status").read_text(
                            encoding="utf-8", errors="replace"
                        )
                    except (FileNotFoundError, ProcessLookupError, PermissionError, OSError):
                        continue
                    tv, tnv = _parse_proc_status_switches(t_status)
                    t_vol += tv
                    t_nonvol += tnv
                    saw_task = True
            except OSError:
                saw_task = False
            if saw_task:
                vol, nonvol = t_vol, t_nonvol
        unit = extract_cgroup_unit(cgroup_text)
        samples[pid] = ProcSample(
            pid=pid,
            comm=comm,
            starttime=starttime,
            cpu_ticks=cpu_ticks,
            voluntary=vol,
            nonvoluntary=nonvol,
            unit=unit,
            is_kernel=is_kernel,
        )
    return samples


def diff_processes(
    start: dict[int, ProcSample],
    end: dict[int, ProcSample],
    elapsed_s: float,
    max_idle_wakes_per_min: float = DEFAULT_MAX_IDLE_WAKES_PER_MIN,
    top_n: int = DEFAULT_TOP_PROCS,
    clk_tck: int = 100,
) -> dict[str, Any]:
    elapsed = max(elapsed_s, 1e-6)
    per_min = 60.0 / elapsed
    tck = max(clk_tck, 1)

    rows: list[dict[str, Any]] = []
    kernel_rows: list[dict[str, Any]] = []
    vanished = 0
    new_pids = 0
    total_wakes = 0

    for pid, s0 in start.items():
        s1 = end.get(pid)
        if s1 is None or s1.starttime != s0.starttime:
            vanished += 1
            continue
        vol_d = max(0, s1.voluntary - s0.voluntary)
        nonvol_d = max(0, s1.nonvoluntary - s0.nonvoluntary)
        wakes = vol_d + nonvol_d
        cpu_ticks_d = max(0, s1.cpu_ticks - s0.cpu_ticks)
        cpu_ms = (cpu_ticks_d * 1000.0) / tck
        if wakes > 0 or cpu_ms > 0:
            wakes_per_min = wakes * per_min
            cpu_ms_per_min = cpu_ms * per_min
            row = {
                "pid": pid,
                "comm": s1.comm,
                "unit": s1.unit,
                "is_kernel": s1.is_kernel,
                "voluntary": vol_d,
                "nonvoluntary": nonvol_d,
                "total_wakes": wakes,
                "wakes_per_min": round(wakes_per_min, 2),
                "cpu_ms": round(cpu_ms, 2),
                "cpu_ms_per_min": round(cpu_ms_per_min, 2),
                "flagged": (not s1.is_kernel) and (wakes_per_min > max_idle_wakes_per_min),
            }
            if s1.is_kernel:
                kernel_rows.append(row)
            else:
                total_wakes += wakes
                rows.append(row)

    for pid, s1 in end.items():
        s0 = start.get(pid)
        if s0 is None or s0.starttime != s1.starttime:
            new_pids += 1

    rows.sort(key=lambda r: (-r["wakes_per_min"], -r["cpu_ms_per_min"], r["pid"]))
    kernel_rows.sort(key=lambda r: (-r["wakes_per_min"], -r["cpu_ms_per_min"], r["pid"]))
    flagged = [r for r in rows if r["flagged"]]

    return {
        "elapsed_s": round(elapsed_s, 3),
        "max_idle_wakes_per_min": max_idle_wakes_per_min,
        "total_wakes_per_min": round(total_wakes * per_min, 2),
        "flagged_count": len(flagged),
        "idle_audit_passed": len(flagged) == 0,
        "flagged_daemons": flagged,
        "top_wakers": rows[: max(top_n, 1)],
        "kernel_top_wakers": kernel_rows[: max(top_n, 1)],
        "vanished_pids": vanished,
        "new_pids": new_pids,
    }


def _read_time_in_state(path: Path) -> dict[int, int]:
    text = _read_text(path)
    if not text:
        return {}
    result: dict[int, int] = {}
    for line in text.splitlines():
        parts = line.split()
        if len(parts) >= 2 and parts[0].isdigit() and parts[1].isdigit():
            result[int(parts[0])] = int(parts[1])
    return result


def _read_cpu_cpuidle(paths: SystemPaths, cpu_id: int) -> dict[str, tuple[int, int]]:
    idle_dir = paths.sys_root / "devices" / "system" / "cpu" / f"cpu{cpu_id}" / "cpuidle"
    if not idle_dir.is_dir():
        return {}
    states: dict[str, tuple[int, int]] = {}
    try:
        state_dirs = sorted(idle_dir.glob("state*"), key=lambda p: _natural_key(p.name))
    except OSError:
        return states
    for sdir in state_dirs:
        name = _read_text(sdir / "name") or sdir.name
        time_us = _read_int(sdir / "time") or 0
        usage = _read_int(sdir / "usage") or 0
        states[name] = (time_us, usage)
    return states


def read_cpu_snapshot(paths: SystemPaths) -> dict[str, Any]:
    cpufreq_dir = paths.sys_root / "devices" / "system" / "cpu" / "cpufreq"
    policies: dict[str, dict[str, Any]] = {}
    policy_dirs: list[Path] = []
    if cpufreq_dir.is_dir():
        try:
            policy_dirs = sorted(cpufreq_dir.glob("policy*"), key=lambda p: _natural_key(p.name))
        except OSError:
            policy_dirs = []

    for pdir in policy_dirs:
        cpus = parse_cpu_list(
            _read_text(pdir / "related_cpus") or _read_text(pdir / "affected_cpus")
        )
        cur_khz = _read_int(pdir / "scaling_cur_freq")
        min_khz = _read_int(pdir / "cpuinfo_min_freq")
        max_khz = _read_int(pdir / "cpuinfo_max_freq")
        gov = _read_text(pdir / "scaling_governor")
        tis = _read_time_in_state(pdir / "stats" / "time_in_state")
        idle_by_cpu = {cpu: _read_cpu_cpuidle(paths, cpu) for cpu in cpus}
        policies[pdir.name] = {
            "policy": pdir.name,
            "cpus": cpus,
            "governor": gov,
            "cur_freq_khz": cur_khz,
            "min_freq_khz": min_khz,
            "max_freq_khz": max_khz,
            "time_in_state": tis,
            "cpuidle": idle_by_cpu,
        }

    # If no cpufreq policies exist, still collect per-CPU cpuidle under a synthetic group.
    if not policies:
        cpu_root = paths.sys_root / "devices" / "system" / "cpu"
        cpus: list[int] = []
        if cpu_root.is_dir():
            for entry in sorted(cpu_root.glob("cpu*"), key=lambda p: _natural_key(p.name)):
                suffix = entry.name[3:]
                if suffix.isdigit():
                    cpus.append(int(suffix))
        if cpus:
            policies["all-cpus"] = {
                "policy": "all-cpus",
                "cpus": cpus,
                "governor": None,
                "cur_freq_khz": None,
                "min_freq_khz": None,
                "max_freq_khz": None,
                "time_in_state": {},
                "cpuidle": {cpu: _read_cpu_cpuidle(paths, cpu) for cpu in cpus},
            }

    return {"policies": policies}


def read_cpu_cur_freqs_mhz(paths: SystemPaths) -> dict[str, float]:
    cpufreq_dir = paths.sys_root / "devices" / "system" / "cpu" / "cpufreq"
    result: dict[str, float] = {}
    if not cpufreq_dir.is_dir():
        return result
    try:
        pdirs = sorted(cpufreq_dir.glob("policy*"), key=lambda p: _natural_key(p.name))
    except OSError:
        return result
    for pdir in pdirs:
        cur_khz = _read_int(pdir / "scaling_cur_freq")
        if cur_khz is not None:
            result[pdir.name] = cur_khz / 1000.0
    return result


def diff_cpu(
    start: dict[str, Any],
    end: dict[str, Any],
    elapsed_s: float,
    freq_samples: dict[str, list[float]] | None = None,
) -> dict[str, Any]:
    elapsed = max(elapsed_s, 1e-6)
    end_policies: dict[str, Any] = end.get("policies", {})
    start_policies: dict[str, Any] = start.get("policies", {})

    # Derive simple E-cluster / P-cluster hints when distinct max frequencies exist.
    max_freqs = sorted(
        {
            p["max_freq_khz"]
            for p in end_policies.values()
            if isinstance(p.get("max_freq_khz"), int) and p["max_freq_khz"] > 0
        }
    )

    policy_reports: list[dict[str, Any]] = []
    for pname in sorted(end_policies, key=_natural_key):
        p1 = end_policies[pname]
        p0 = start_policies.get(pname, {})
        max_khz = p1.get("max_freq_khz")
        cluster_hint = pname
        if len(max_freqs) >= 2 and isinstance(max_khz, int):
            if max_khz == max_freqs[0]:
                cluster_hint = "E-cluster"
            elif max_khz == max_freqs[-1]:
                cluster_hint = "P-cluster"
            else:
                cluster_hint = "M-cluster"

        # Frequency time_in_state delta.
        tis0: dict[int, int] = p0.get("time_in_state", {})
        tis1: dict[int, int] = p1.get("time_in_state", {})
        tis_deltas = {
            freq: max(0, ticks - tis0.get(freq, ticks))
            for freq, ticks in tis1.items()
        }
        tis_total = sum(tis_deltas.values())
        time_in_state_pct: dict[str, float] = {}
        if tis_total > 0:
            for freq in sorted(tis_deltas):
                if tis_deltas[freq] > 0:
                    mhz_label = f"{round(freq / 1000.0, 1)}MHz"
                    time_in_state_pct[mhz_label] = round((tis_deltas[freq] / tis_total) * 100.0, 2)

        # cpuidle delta aggregated across CPUs in this policy.
        idle0: dict[int, dict[str, tuple[int, int]]] = p0.get("cpuidle", {})
        idle1: dict[int, dict[str, tuple[int, int]]] = p1.get("cpuidle", {})
        cpus = p1.get("cpus", [])
        state_time_us: dict[str, int] = {}
        state_usage: dict[str, int] = {}
        for cpu in cpus:
            c1 = idle1.get(cpu, {})
            c0 = idle0.get(cpu, {})
            for sname, (t1, u1) in c1.items():
                t0, u0 = c0.get(sname, (t1, u1))
                state_time_us[sname] = state_time_us.get(sname, 0) + max(0, t1 - t0)
                state_usage[sname] = state_usage.get(sname, 0) + max(0, u1 - u0)

        denom_us = elapsed * 1_000_000.0 * max(len(cpus), 1)
        cpuidle_summary: dict[str, Any] = {}
        for sname in sorted(state_time_us, key=_natural_key):
            residency = min(100.0, (state_time_us[sname] / denom_us) * 100.0)
            cpuidle_summary[sname] = {
                "residency_pct": round(residency, 2),
                "entries": state_usage[sname],
                "entries_per_sec": round(state_usage[sname] / elapsed, 2),
            }

        sampled = (freq_samples or {}).get(pname, [])
        freq_stats = summarize_series(sampled) if sampled else None

        policy_reports.append(
            {
                "policy": pname,
                "cluster_hint": cluster_hint,
                "cpus": cpus,
                "governor": p1.get("governor"),
                "cur_freq_mhz": (
                    round(p1["cur_freq_khz"] / 1000.0, 1)
                    if isinstance(p1.get("cur_freq_khz"), int)
                    else None
                ),
                "min_freq_mhz": (
                    round(p1["min_freq_khz"] / 1000.0, 1)
                    if isinstance(p1.get("min_freq_khz"), int)
                    else None
                ),
                "max_freq_mhz": (
                    round(max_khz / 1000.0, 1) if isinstance(max_khz, int) else None
                ),
                "sampled_freq_mhz": freq_stats,
                "time_in_state_pct": time_in_state_pct,
                "cpuidle": cpuidle_summary,
            }
        )

    return {"policies": policy_reports}


def find_backlight_dir(paths: SystemPaths) -> Path | None:
    bl_root = paths.sys_root / "class" / "backlight"
    if not bl_root.is_dir():
        return None
    preferred = bl_root / "apple-panel-bl"
    if preferred.is_dir():
        return preferred
    try:
        entries = sorted(bl_root.iterdir(), key=lambda p: _natural_key(p.name))
    except OSError:
        return None
    for entry in entries:
        if entry.is_dir():
            return entry
    return None


def find_kbd_backlight_dir(paths: SystemPaths) -> Path | None:
    leds_root = paths.sys_root / "class" / "leds"
    if not leds_root.is_dir():
        return None
    try:
        entries = sorted(leds_root.glob("*kbd_backlight*"), key=lambda p: _natural_key(p.name))
    except OSError:
        return None
    for entry in entries:
        if entry.is_dir():
            return entry
    return None


def read_backlight_info(paths: SystemPaths) -> dict[str, Any] | None:
    bdir = find_backlight_dir(paths)
    if bdir is None:
        return None
    brightness = _read_int(bdir / "brightness")
    actual = _read_int(bdir / "actual_brightness")
    max_b = _read_int(bdir / "max_brightness")
    eff_b = brightness if brightness is not None else actual
    pct = (
        round((eff_b / max_b) * 100.0, 1)
        if eff_b is not None and max_b and max_b > 0
        else None
    )
    return {
        "device": bdir.name,
        "brightness": brightness,
        "actual_brightness": actual,
        "max_brightness": max_b,
        "pct": pct,
    }


def read_backlight_pct(paths: SystemPaths) -> float | None:
    info = read_backlight_info(paths)
    if info is None:
        return None
    pct = info.get("pct")
    return float(pct) if isinstance(pct, (int, float)) else None


def resolve_measure_timing(
    profile: str | None,
    duration_s: float | None,
    settle_s: float | None,
) -> tuple[str, float, float]:
    """Resolve (profile_name, duration_s, settle_s) with explicit overrides taking priority."""
    if profile is not None:
        if profile not in MEASUREMENT_PROFILES:
            valid = ", ".join(MEASUREMENT_PROFILES)
            raise ValueError(f"unknown profile '{profile}'; valid choices: {valid}")
        base_dur, base_settle = MEASUREMENT_PROFILES[profile]
        eff_profile = profile
    else:
        base_dur = DEFAULT_DURATION_S
        base_settle = DEFAULT_SETTLE_S
        eff_profile = "custom"
    eff_dur = float(duration_s) if duration_s is not None else base_dur
    eff_settle = float(settle_s) if settle_s is not None else base_settle
    return eff_profile, eff_dur, eff_settle


def read_kbd_backlight_info(paths: SystemPaths) -> dict[str, Any] | None:
    kdir = find_kbd_backlight_dir(paths)
    if kdir is None:
        return None
    return {
        "device": kdir.name,
        "brightness": _read_int(kdir / "brightness"),
        "max_brightness": _read_int(kdir / "max_brightness"),
    }


def read_drm_connectors(paths: SystemPaths) -> list[dict[str, Any]]:
    drm_root = paths.sys_root / "class" / "drm"
    if not drm_root.is_dir():
        return []
    connectors: list[dict[str, Any]] = []
    try:
        entries = sorted(drm_root.glob("card*-*"), key=lambda p: _natural_key(p.name))
    except OSError:
        return []
    for entry in entries:
        status = _read_text(entry / "status")
        if status is None:
            continue
        enabled = _read_text(entry / "enabled")
        dpms = _read_text(entry / "dpms")
        modes_raw = _read_text(entry / "modes") or ""
        modes = [m.strip() for m in modes_raw.splitlines() if m.strip()]
        connectors.append(
            {
                "connector": entry.name,
                "status": status,
                "enabled": enabled,
                "dpms": dpms,
                "active_mode": modes[0] if modes else None,
                "mode_count": len(modes),
            }
        )
    return connectors


def read_zswap_info(paths: SystemPaths) -> dict[str, Any] | None:
    params_dir = paths.sys_root / "module" / "zswap" / "parameters"
    if not params_dir.is_dir():
        return None
    enabled_raw = _read_text(params_dir / "enabled")
    enabled: bool | None = None
    if enabled_raw is not None:
        enabled = enabled_raw.upper() in ("Y", "1", "TRUE")
    return {
        "enabled": enabled,
        "compressor": _read_text(params_dir / "compressor"),
        "zpool": _read_text(params_dir / "zpool"),
        "max_pool_percent": _read_int(params_dir / "max_pool_percent"),
    }


def count_failed_systemd_units(paths: SystemPaths) -> int | None:
    if not paths.allow_systemctl:
        return None
    try:
        proc = subprocess.run(
            ["systemctl", "--failed", "--no-legend", "--no-pager"],
            text=True,
            capture_output=True,
            timeout=5,
        )
    except (FileNotFoundError, subprocess.SubprocessError, OSError):
        return None
    if proc.returncode not in (0, 1):
        return None
    return sum(1 for line in proc.stdout.splitlines() if line.strip())


def collect_system_metadata(paths: SystemPaths) -> dict[str, Any]:
    kernel_release = _read_text(paths.proc_root / "sys" / "kernel" / "osrelease")
    if not kernel_release:
        try:
            kernel_release = os.uname().release
        except AttributeError:
            kernel_release = "unknown"

    tainted = _read_int(paths.proc_root / "sys" / "kernel" / "tainted")
    dt_compat_path = paths.sys_root / "firmware" / "devicetree" / "base" / "compatible"
    dt_compatible: str | None = None
    try:
        if dt_compat_path.is_file():
            raw_bytes = dt_compat_path.read_bytes()
            parts = [p.decode("utf-8", errors="replace") for p in raw_bytes.split(b"\x00") if p]
            if parts:
                dt_compatible = parts[0]
    except OSError:
        dt_compatible = None

    return {
        "kernel_release": kernel_release,
        "page_size": paths.effective_page_size(),
        "tainted": tainted,
        "dt_compatible": dt_compatible,
        "drm_connectors": read_drm_connectors(paths),
        "backlight": read_backlight_info(paths),
        "kbd_backlight": read_kbd_backlight_info(paths),
        "zswap": read_zswap_info(paths),
        "failed_systemd_units": count_failed_systemd_units(paths),
    }


# ---------------------------------------------------------------------------
# Hardware state guards (strictly restored in finally)
# ---------------------------------------------------------------------------


@contextlib.contextmanager
def backlight_guard(
    paths: SystemPaths,
    backlight_raw: int | None,
    kbd_backlight_raw: int | None,
) -> Any:
    """Temporarily set panel/keyboard backlight and ALWAYS restore in finally."""
    restorations: list[tuple[Path, str]] = []
    notes: list[str] = []
    try:
        if backlight_raw is not None:
            bdir = find_backlight_dir(paths)
            if bdir is None:
                notes.append("panel backlight device not found")
            else:
                bfile = bdir / "brightness"
                orig = _read_text(bfile)
                if orig is not None:
                    restorations.append((bfile, f"{orig}\n"))
                _write_text(bfile, f"{backlight_raw}\n")

        if kbd_backlight_raw is not None:
            kdir = find_kbd_backlight_dir(paths)
            if kdir is None:
                notes.append("keyboard backlight device not found")
            else:
                kfile = kdir / "brightness"
                orig = _read_text(kfile)
                if orig is not None:
                    restorations.append((kfile, f"{orig}\n"))
                _write_text(kfile, f"{kbd_backlight_raw}\n")

        yield notes
    finally:
        for target_path, orig_value in reversed(restorations):
            try:
                _write_text(target_path, orig_value)
            except OSError:
                pass


@contextlib.contextmanager
def dpms_blank_guard(paths: SystemPaths) -> Any:
    """Blank /sys/class/graphics/fb0/blank (4) and ALWAYS unblank (0) in finally."""
    blank_path = paths.sys_root / "class" / "graphics" / "fb0" / "blank"
    blanked = False
    note: str | None = None
    try:
        if blank_path.exists():
            _write_text(blank_path, "4\n")
            blanked = True
        else:
            note = "fb0/blank not present; sampled without DPMS blank"
        yield blanked, note
    finally:
        if blanked or blank_path.exists():
            try:
                _write_text(blank_path, "0\n")
            except OSError:
                pass


@contextlib.contextmanager
def _process_guard(argv: list[str]) -> Any:
    """Spawn a subprocess in its own process group and terminate cleanly in finally."""
    proc = subprocess.Popen(
        argv,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        start_new_session=True,
    )
    try:
        yield proc
    finally:
        if proc.poll() is None:
            try:
                os.killpg(os.getpgid(proc.pid), signal.SIGTERM)
            except (ProcessLookupError, PermissionError, OSError):
                try:
                    proc.terminate()
                except OSError:
                    pass
            try:
                proc.wait(timeout=3.0)
            except subprocess.TimeoutExpired:
                try:
                    os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
                except (ProcessLookupError, PermissionError, OSError):
                    try:
                        proc.kill()
                    except OSError:
                        pass
                try:
                    proc.wait(timeout=2.0)
                except subprocess.TimeoutExpired:
                    pass


@contextlib.contextmanager
def external_command_guard(cmd: str | None) -> Any:
    """Run an optional shell command during a workload and terminate cleanly in finally."""
    if not cmd:
        yield None
        return
    with _process_guard(["/bin/sh", "-c", cmd]) as proc:
        yield proc


# ---------------------------------------------------------------------------
# Built-in deterministic workload drivers (uinput, video, local HTTP browser)
# ---------------------------------------------------------------------------


class UInputUnavailableError(OSError):
    """Raised when /dev/uinput cannot be opened or configured."""


def pack_uinput_setup(
    name: str,
    *,
    bustype: int = BUS_VIRTUAL,
    vendor: int = 0x1209,
    product: int = 0x7062,
    version: int = 1,
    ff_effects_max: int = 0,
) -> bytes:
    """Pack Linux struct uinput_setup (<4H80sI, 92 bytes)."""
    name_bytes = name.encode("ascii", errors="ignore")[: UINPUT_MAX_NAME_SIZE - 1]
    return struct.pack(
        UINPUT_SETUP_STRUCT,
        bustype,
        vendor,
        product,
        version,
        name_bytes,
        ff_effects_max,
    )


def pack_input_event(
    ev_type: int,
    code: int,
    value: int,
    ts_s: float | None = None,
) -> bytes:
    """Pack 64-bit Linux struct input_event (<qqHHi, 24 bytes)."""
    ts = time.time() if ts_s is None else ts_s
    sec = int(ts)
    usec = int((ts - sec) * 1_000_000)
    return struct.pack(INPUT_EVENT_STRUCT, sec, usec, ev_type, code, value)


class UInputDevice:
    """Minimal pure-Python Linux /dev/uinput virtual pointer/wheel device."""

    def __init__(
        self,
        dev_path: Path,
        *,
        name: str,
        key_bits: tuple[int, ...] = (BTN_LEFT,),
        rel_bits: tuple[int, ...] = (REL_X, REL_Y),
        open_fn: Callable[[Any, int], int] = os.open,
        ioctl_fn: Callable[..., Any] | None = None,
        write_fn: Callable[[int, bytes], int] = os.write,
        close_fn: Callable[[int], None] = os.close,
        settle_s: float = 0.05,
    ) -> None:
        if ioctl_fn is None:
            if fcntl is None:
                raise UInputUnavailableError("fcntl module unavailable on this platform")
            ioctl_fn = fcntl.ioctl
        self._ioctl = ioctl_fn
        self._write = write_fn
        self._close = close_fn
        self._fd: int | None = None

        try:
            fd = open_fn(dev_path, os.O_WRONLY | os.O_NONBLOCK)
        except PermissionError as exc:
            raise UInputUnavailableError(f"{dev_path} permission denied: {exc}") from exc
        except FileNotFoundError as exc:
            raise UInputUnavailableError(f"{dev_path} not present") from exc
        except OSError as exc:
            raise UInputUnavailableError(f"failed to open {dev_path}: {exc}") from exc

        self._fd = fd
        try:
            self._ioctl(fd, UI_SET_EVBIT, EV_SYN)
            if key_bits:
                self._ioctl(fd, UI_SET_EVBIT, EV_KEY)
                for bit in key_bits:
                    self._ioctl(fd, UI_SET_KEYBIT, bit)
            if rel_bits:
                self._ioctl(fd, UI_SET_EVBIT, EV_REL)
                for bit in rel_bits:
                    self._ioctl(fd, UI_SET_RELBIT, bit)
            self._ioctl(fd, UI_DEV_SETUP, pack_uinput_setup(name))
            self._ioctl(fd, UI_DEV_CREATE)
        except OSError as exc:
            self.close()
            raise UInputUnavailableError(f"uinput setup ioctl failed on {dev_path}: {exc}") from exc

        if settle_s > 0:
            time.sleep(settle_s)

    def write_event(self, ev_type: int, code: int, value: int) -> None:
        if self._fd is None:
            raise OSError("uinput device already closed")
        self._write(self._fd, pack_input_event(ev_type, code, value))

    def syn(self) -> None:
        self.write_event(EV_SYN, SYN_REPORT, 0)

    def close(self) -> None:
        if self._fd is None:
            return
        fd = self._fd
        self._fd = None
        try:
            self._ioctl(fd, UI_DEV_DESTROY)
        except OSError:
            pass
        try:
            self._close(fd)
        except OSError:
            pass

    def __enter__(self) -> UInputDevice:
        return self

    def __exit__(self, exc_type: Any, exc: Any, tb: Any) -> None:
        self.close()


def open_uinput_device(
    paths: SystemPaths,
    *,
    name: str,
    key_bits: tuple[int, ...],
    rel_bits: tuple[int, ...],
) -> Any:
    uinput_path = paths.dev_root / "uinput"
    if paths.uinput_factory is not None:
        try:
            return paths.uinput_factory(uinput_path, name, key_bits, rel_bits)
        except UInputUnavailableError:
            raise
        except PermissionError as exc:
            raise UInputUnavailableError(f"{uinput_path} permission denied: {exc}") from exc
        except FileNotFoundError as exc:
            raise UInputUnavailableError(f"{uinput_path} not present") from exc
        except OSError as exc:
            raise UInputUnavailableError(f"uinput unavailable on {uinput_path}: {exc}") from exc
    if not uinput_path.exists():
        raise UInputUnavailableError(f"{uinput_path} not present")
    return UInputDevice(uinput_path, name=name, key_bits=key_bits, rel_bits=rel_bits)


def compute_scroll_tick(
    tick_index: int,
    scroll_hz: float,
    *,
    flip_interval_s: float = DEFAULT_SCROLL_FLIP_INTERVAL_S,
    hi_res_step: int = DEFAULT_SCROLL_HI_RES_STEP,
) -> tuple[int, int]:
    """
    Compute deterministic (REL_WHEEL_HI_RES, REL_WHEEL) deltas for a given tick.

    Alternates scroll-down (-1) and scroll-up (+1) every flip_interval_s so
    long runs stay bounded with zero net scroll drift over each 2x flip cycle.
    """
    ticks_per_flip = max(1, int(round(scroll_hz * max(flip_interval_s, 1e-3))))
    phase = (tick_index // ticks_per_flip) % 2
    direction = -1 if phase == 0 else 1
    in_phase_idx = tick_index % ticks_per_flip
    step = max(1, int(hi_res_step))
    hi_res_delta = direction * step
    steps_per_detent = max(1, 120 // step)
    wheel_delta = direction if ((in_phase_idx + 1) % steps_per_detent == 0) else 0
    return hi_res_delta, wheel_delta


@contextlib.contextmanager
def temporary_video_source(
    paths: SystemPaths,
    video_file: Path | None,
) -> Any:
    """
    Resolve --video-file or generate a temporary deterministic 1080p60 MP4 via ffmpeg.

    Yields (video_path_or_none, error_reason_or_none, was_generated). Any temporary
    directory created for synthetic generation is always removed in finally.
    """
    if video_file is not None:
        resolved = Path(video_file)
        if not resolved.is_file():
            yield None, f"video file not found: {resolved}", False
            return
        yield resolved, None, False
        return

    ffmpeg_bin = paths.which("ffmpeg")
    if not ffmpeg_bin:
        yield (
            None,
            "no --video-file provided and ffmpeg is not installed to generate synthetic 1080p60 MP4",
            False,
        )
        return

    with tempfile.TemporaryDirectory(prefix="rouge-pb-video-") as tmpdir:
        out_mp4 = Path(tmpdir) / "synthetic-1080p60.mp4"
        last_err = ""
        generated_ok = False
        for codec in ("libx264", "libx265"):
            cmd = [
                ffmpeg_bin,
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=1920x1080:rate=60:duration=10",
                "-c:v",
                codec,
                "-preset",
                "ultrafast",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
                str(out_mp4),
            ]
            try:
                proc = subprocess.run(cmd, text=True, capture_output=True, timeout=60)
            except (OSError, subprocess.SubprocessError) as exc:
                last_err = str(exc)
                continue
            if proc.returncode == 0 and out_mp4.is_file() and out_mp4.stat().st_size > 0:
                generated_ok = True
                break
            last_err = (proc.stderr or f"exit code {proc.returncode}").strip()

        if not generated_ok:
            yield (
                None,
                f"ffmpeg failed to generate synthetic 1080p60 MP4: {last_err}",
                True,
            )
            return

        yield out_mp4, None, True


def select_video_player(
    paths: SystemPaths,
    video_path: Path,
) -> tuple[list[str] | None, dict[str, Any], str | None]:
    """Select mpv (preferring VA-API/gpu-next) or gst-launch-1.0 for windowed playback."""
    mpv_bin = paths.which("mpv")
    if mpv_bin:
        dri_dir = paths.dev_root / "dri"
        has_render_node = dri_dir.is_dir() and any(dri_dir.glob("renderD*"))
        use_vaapi = has_render_node or bool(os.environ.get("LIBVA_DRIVER_NAME"))
        if use_vaapi:
            hwdec = "vaapi"
            vo = "gpu-next"
            argv = [
                mpv_bin,
                "--no-config",
                "--no-terminal",
                "--loop-file=inf",
                "--no-audio",
                "--hwdec=vaapi",
                "--vo=gpu-next",
                "--geometry=1280x720",
                "--no-fullscreen",
                str(video_path),
            ]
        else:
            hwdec = "auto-safe"
            vo = "gpu"
            argv = [
                mpv_bin,
                "--no-config",
                "--no-terminal",
                "--loop-file=inf",
                "--no-audio",
                "--hwdec=auto-safe",
                "--geometry=1280x720",
                "--no-fullscreen",
                str(video_path),
            ]
        return argv, {"player": "mpv", "hwdec": hwdec, "vo": vo}, None

    gst_bin = paths.which("gst-launch-1.0")
    if gst_bin:
        argv = [
            gst_bin,
            "-q",
            "playbin",
            f"uri={video_path.resolve().as_uri()}",
            "audio-sink=fakesink",
        ]
        return argv, {"player": "gst-launch-1.0", "hwdec": "auto", "vo": "autovideosink"}, None

    return (
        None,
        {},
        "neither mpv nor gst-launch-1.0 is installed (install mpv or gstreamer, or pass --cmd)",
    )


def select_browser(paths: SystemPaths, browser_bin: str | None) -> tuple[str | None, str | None]:
    """Resolve an explicit --browser-bin or the first installed supported browser."""
    if browser_bin:
        cand_path = Path(browser_bin)
        if cand_path.is_file() and os.access(cand_path, os.X_OK):
            return str(cand_path), None
        found = paths.which(browser_bin)
        if found:
            return found, None
        return None, f"requested browser binary not found: {browser_bin}"

    for cand in BROWSER_CANDIDATES:
        found = paths.which(cand)
        if found:
            return found, None
    return (
        None,
        "no supported browser installed (checked chromium, google-chrome, firefox; pass --browser-bin or --cmd)",
    )


def build_browser_command(browser_path: str, profile_dir: Path, url: str) -> list[str]:
    """Build deterministic browser launch argv using a clean temporary profile dir."""
    name_l = Path(browser_path).name.lower()
    if "firefox" in name_l:
        return [
            browser_path,
            "--no-remote",
            "--profile",
            str(profile_dir),
            "--new-window",
            url,
        ]
    return [
        browser_path,
        f"--user-data-dir={profile_dir}",
        "--no-first-run",
        "--no-default-browser-check",
        "--autoplay-policy=no-user-gesture-required",
        "--window-size=1280,720",
        "--new-window",
        url,
    ]


class _LocalBenchHTTPServer(ThreadingHTTPServer):
    allow_reuse_address = True
    daemon_threads = True


class LocalVideoHttpServer:
    """
    Minimal deterministic loopback-only (127.0.0.1) HTTP server on an ephemeral port.

    Serves an HTML5 `<video loop muted autoplay>` page at `/` and Range-capable
    MP4 bytes at `/video.mp4` with zero external network access.
    """

    HTML_PAGE: bytes = (
        b"<!DOCTYPE html>\n"
        b'<html lang="en">\n'
        b"<head>\n"
        b'<meta charset="utf-8">\n'
        b"<title>Rouge Power Bench Video</title>\n"
        b"<style>html,body{margin:0;background:#000;overflow:hidden}"
        b"video{width:100vw;height:100vh;object-fit:contain}</style>\n"
        b"</head>\n"
        b'<body><video id="bench-video" src="/video.mp4" loop muted autoplay playsinline></video></body>\n'
        b"</html>\n"
    )

    def __init__(self, video_path: Path) -> None:
        self.video_path = Path(video_path)
        self._server: _LocalBenchHTTPServer | None = None
        self._thread: threading.Thread | None = None
        self.port: int = 0
        self.url: str = ""

    def start(self) -> str:
        video_path = self.video_path
        html_bytes = self.HTML_PAGE

        class _Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, format: str, *args: Any) -> None:  # noqa: A002
                return

            def _send_html(self, send_body: bool) -> None:
                self.send_response(200)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(html_bytes)))
                self.send_header("Cache-Control", "no-store")
                self.send_header("Connection", "close")
                self.end_headers()
                if send_body:
                    self.wfile.write(html_bytes)

            def _send_video(self, send_body: bool) -> None:
                try:
                    file_size = video_path.stat().st_size
                except OSError:
                    self.send_error(404)
                    return

                range_hdr = self.headers.get("Range")
                start = 0
                end = file_size - 1
                partial = False

                if range_hdr and range_hdr.startswith("bytes="):
                    spec = range_hdr[len("bytes=") :].split(",", 1)[0].strip()
                    if "-" in spec:
                        s_part, e_part = spec.split("-", 1)
                        try:
                            if s_part:
                                start = int(s_part)
                                end = int(e_part) if e_part else file_size - 1
                            elif e_part:
                                suffix = int(e_part)
                                start = max(0, file_size - suffix)
                                end = file_size - 1
                            partial = True
                        except ValueError:
                            partial = False

                if file_size == 0 or start < 0 or start >= file_size or end < start:
                    self.send_response(416)
                    self.send_header("Content-Range", f"bytes */{file_size}")
                    self.send_header("Content-Length", "0")
                    self.send_header("Connection", "close")
                    self.end_headers()
                    return

                end = min(end, file_size - 1)
                length = end - start + 1

                if partial:
                    self.send_response(206)
                    self.send_header("Content-Range", f"bytes {start}-{end}/{file_size}")
                else:
                    self.send_response(200)
                self.send_header("Content-Type", "video/mp4")
                self.send_header("Accept-Ranges", "bytes")
                self.send_header("Content-Length", str(length))
                self.send_header("Connection", "close")
                self.end_headers()

                if not send_body:
                    return

                try:
                    with video_path.open("rb") as fh:
                        fh.seek(start)
                        rem = length
                        while rem > 0:
                            chunk = fh.read(min(65536, rem))
                            if not chunk:
                                break
                            self.wfile.write(chunk)
                            rem -= len(chunk)
                except (BrokenPipeError, ConnectionResetError, OSError):
                    return

            def do_HEAD(self) -> None:  # noqa: N802
                target = self.path.split("?", 1)[0]
                if target in ("/", "/index.html"):
                    self._send_html(send_body=False)
                elif target == "/video.mp4":
                    self._send_video(send_body=False)
                else:
                    self.send_error(404)

            def do_GET(self) -> None:  # noqa: N802
                target = self.path.split("?", 1)[0]
                if target in ("/", "/index.html"):
                    self._send_html(send_body=True)
                elif target == "/video.mp4":
                    self._send_video(send_body=True)
                else:
                    self.send_error(404)

        self._server = _LocalBenchHTTPServer(("127.0.0.1", 0), _Handler)
        self.port = int(self._server.server_address[1])
        self.url = f"http://127.0.0.1:{self.port}/"
        self._thread = threading.Thread(
            target=self._server.serve_forever,
            kwargs={"poll_interval": 0.05},
            daemon=True,
        )
        self._thread.start()
        return self.url

    def stop(self) -> None:
        if self._server is not None:
            try:
                self._server.shutdown()
            except OSError:
                pass
            if self._thread is not None:
                self._thread.join(timeout=3.0)
                self._thread = None
            try:
                self._server.server_close()
            except OSError:
                pass
            self._server = None

    def __enter__(self) -> LocalVideoHttpServer:
        self.start()
        return self

    def __exit__(self, exc_type: Any, exc: Any, tb: Any) -> None:
        self.stop()


@dataclass
class DriverHandle:
    driver_type: str
    status: str = "ok"
    reason: str | None = None
    proc: subprocess.Popen[Any] | None = None
    metadata: dict[str, Any] = field(default_factory=dict)
    snapshot_fn: Callable[[], dict[str, Any]] | None = None


@contextlib.contextmanager
def builtin_workload_driver(
    workload: str,
    paths: SystemPaths,
    *,
    video_file: Path | None = None,
    scroll_hz: float = DEFAULT_SCROLL_HZ,
    browser_bin: str | None = None,
    light_nudge_interval_s: float = DEFAULT_LIGHT_NUDGE_INTERVAL_S,
    scroll_flip_interval_s: float = DEFAULT_SCROLL_FLIP_INTERVAL_S,
) -> Any:
    """Start the built-in deterministic driver for one of the 4 active daily workloads."""
    if workload == "light-desktop":
        try:
            dev = open_uinput_device(
                paths,
                name="rouge-pb-light-desktop",
                key_bits=(BTN_LEFT,),
                rel_bits=(REL_X, REL_Y),
            )
        except UInputUnavailableError as exc:
            yield DriverHandle(
                driver_type="uinput-light-desktop",
                status="unsupported",
                reason=str(exc),
            )
            return

        stop_evt = threading.Event()
        lock = threading.Lock()
        state = {"nudges": 0, "events": 0, "errors": 0}
        interval = max(float(light_nudge_interval_s), 0.005)

        def _nudge_loop() -> None:
            idx = 0
            next_t = time.monotonic()
            while not stop_evt.is_set():
                dx = 1 if (idx % 2 == 0) else -1
                try:
                    dev.write_event(EV_REL, REL_X, dx)
                    dev.syn()
                    with lock:
                        state["nudges"] += 1
                        state["events"] += 2
                except OSError:
                    with lock:
                        state["errors"] += 1
                    break
                idx += 1
                next_t += interval
                wait_s = next_t - time.monotonic()
                if wait_s > 0:
                    stop_evt.wait(wait_s)
            # Restore cursor offset if we ended on an odd +1 nudge.
            if idx % 2 == 1:
                try:
                    dev.write_event(EV_REL, REL_X, -1)
                    dev.syn()
                except OSError:
                    pass

        worker = threading.Thread(target=_nudge_loop, daemon=True)
        worker.start()

        def _snap_light() -> dict[str, Any]:
            with lock:
                return dict(state)

        try:
            yield DriverHandle(
                driver_type="uinput-light-desktop",
                status="ok",
                metadata={"nudge_interval_s": interval, "nudge_px": 1},
                snapshot_fn=_snap_light,
            )
        finally:
            stop_evt.set()
            worker.join(timeout=3.0)
            dev.close()
        return

    if workload == "scroll":
        if scroll_hz <= 0:
            yield DriverHandle(
                driver_type="uinput-scroll",
                status="unsupported",
                reason=f"invalid --scroll-hz value: {scroll_hz}",
            )
            return
        try:
            dev = open_uinput_device(
                paths,
                name="rouge-pb-scroll",
                key_bits=(BTN_LEFT,),
                rel_bits=(REL_X, REL_Y, REL_WHEEL, REL_WHEEL_HI_RES),
            )
        except UInputUnavailableError as exc:
            yield DriverHandle(
                driver_type="uinput-scroll",
                status="unsupported",
                reason=str(exc),
            )
            return

        stop_evt = threading.Event()
        lock = threading.Lock()
        state = {"ticks": 0, "events": 0, "errors": 0}
        period = 1.0 / float(scroll_hz)
        flip_s = max(float(scroll_flip_interval_s), 0.02)

        def _scroll_loop() -> None:
            idx = 0
            next_t = time.monotonic()
            while not stop_evt.is_set():
                hi_res, wheel = compute_scroll_tick(
                    idx,
                    scroll_hz,
                    flip_interval_s=flip_s,
                    hi_res_step=DEFAULT_SCROLL_HI_RES_STEP,
                )
                try:
                    dev.write_event(EV_REL, REL_WHEEL_HI_RES, hi_res)
                    ev_cnt = 2
                    if wheel != 0:
                        dev.write_event(EV_REL, REL_WHEEL, wheel)
                        ev_cnt = 3
                    dev.syn()
                    with lock:
                        state["ticks"] += 1
                        state["events"] += ev_cnt
                except OSError:
                    with lock:
                        state["errors"] += 1
                    break
                idx += 1
                next_t += period
                wait_s = next_t - time.monotonic()
                if wait_s > 0:
                    stop_evt.wait(wait_s)

        worker = threading.Thread(target=_scroll_loop, daemon=True)
        worker.start()

        def _snap_scroll() -> dict[str, Any]:
            with lock:
                return dict(state)

        try:
            yield DriverHandle(
                driver_type="uinput-scroll",
                status="ok",
                metadata={
                    "scroll_hz": float(scroll_hz),
                    "flip_interval_s": flip_s,
                    "hi_res_step": DEFAULT_SCROLL_HI_RES_STEP,
                },
                snapshot_fn=_snap_scroll,
            )
        finally:
            stop_evt.set()
            worker.join(timeout=3.0)
            dev.close()
        return

    if workload == "windowed-video":
        # Check player availability before spending time generating synthetic video.
        if not paths.which("mpv") and not paths.which("gst-launch-1.0"):
            yield DriverHandle(
                driver_type="windowed-video",
                status="unsupported",
                reason="neither mpv nor gst-launch-1.0 is installed (install mpv or gstreamer, or pass --cmd)",
            )
            return

        with temporary_video_source(paths, video_file) as (vpath, verr, generated):
            if vpath is None:
                yield DriverHandle(
                    driver_type="windowed-video",
                    status="unsupported",
                    reason=verr or "no video source available",
                )
                return

            argv, pmeta, perr = select_video_player(paths, vpath)
            if argv is None:
                yield DriverHandle(
                    driver_type="windowed-video",
                    status="unsupported",
                    reason=perr or "no video player available",
                )
                return

            try:
                with _process_guard(argv) as proc:
                    yield DriverHandle(
                        driver_type="windowed-video",
                        status="ok",
                        proc=proc,
                        metadata={
                            **pmeta,
                            "video_source": "generated-1080p60" if generated else str(vpath),
                        },
                    )
            except OSError as exc:
                yield DriverHandle(
                    driver_type="windowed-video",
                    status="unsupported",
                    reason=f"failed to launch {pmeta.get('player', 'player')}: {exc}",
                )
        return

    if workload == "browser-video":
        resolved_browser, berr = select_browser(paths, browser_bin)
        if resolved_browser is None:
            yield DriverHandle(
                driver_type="browser-video",
                status="unsupported",
                reason=berr or "no supported browser installed",
            )
            return

        with temporary_video_source(paths, video_file) as (vpath, verr, generated):
            if vpath is None:
                yield DriverHandle(
                    driver_type="browser-video",
                    status="unsupported",
                    reason=verr or "no video source available",
                )
                return

            with LocalVideoHttpServer(vpath) as server:
                with tempfile.TemporaryDirectory(prefix="rouge-pb-browser-") as profile_tmp:
                    profile_dir = Path(profile_tmp)
                    argv = build_browser_command(resolved_browser, profile_dir, server.url)
                    try:
                        with _process_guard(argv) as proc:
                            yield DriverHandle(
                                driver_type="browser-video",
                                status="ok",
                                proc=proc,
                                metadata={
                                    "browser": Path(resolved_browser).name,
                                    "browser_bin": resolved_browser,
                                    "url": server.url,
                                    "video_source": (
                                        "generated-1080p60" if generated else str(vpath)
                                    ),
                                },
                            )
                    except OSError as exc:
                        yield DriverHandle(
                            driver_type="browser-video",
                            status="unsupported",
                            reason=f"failed to launch browser {resolved_browser}: {exc}",
                        )
        return

    yield DriverHandle(
        driver_type="passive",
        status="ok",
    )


def _build_unsupported_workload_result(
    workload: str,
    paths: SystemPaths,
    *,
    profile: str,
    reason: str,
    driver_info: dict[str, Any],
) -> dict[str, Any]:
    return {
        "workload": workload,
        "status": "unsupported",
        "reason": reason,
        "mode": "builtin",
        "profile": profile,
        "backlight_pct": read_backlight_pct(paths),
        "elapsed_s": 0.0,
        "samples": 0,
        "headline_rail": None,
        "headline_power_w": None,
        "battery": None,
        "hwmon": {
            "devices": [],
            "power_rails_w": {},
            "temp_summary_c": {
                "max_soc_temp_c": None,
                "max_temp_c": None,
                "sensors": {},
            },
        },
        "interrupts": {
            "gpu_irq_per_sec": 0.0,
            "dcp_irq_per_sec": 0.0,
            "mailbox_irq_per_sec": 0.0,
            "avd_irq_per_sec": 0.0,
            "matched_total_irq_per_sec": 0.0,
            "lines": [],
        },
        "processes": None,
        "cpu": None,
        "driver": driver_info,
        "notes": [reason],
    }


# ---------------------------------------------------------------------------
# Workload runners
# ---------------------------------------------------------------------------


def run_sampling_window(
    workload: str,
    paths: SystemPaths,
    *,
    settle_s: float,
    duration_s: float,
    interval_s: float,
    max_idle_wakes_per_min: float = DEFAULT_MAX_IDLE_WAKES_PER_MIN,
    top_procs: int = DEFAULT_TOP_PROCS,
    cmd: str | None = None,
    profile: str = "custom",
    video_file: Path | None = None,
    scroll_hz: float = DEFAULT_SCROLL_HZ,
    browser_bin: str | None = None,
    light_nudge_interval_s: float = DEFAULT_LIGHT_NUDGE_INTERVAL_S,
    scroll_flip_interval_s: float = DEFAULT_SCROLL_FLIP_INTERVAL_S,
    sleep_fn: Callable[[float], None] = time.sleep,
    monotonic_fn: Callable[[], float] = time.monotonic,
    on_sample_hook: Callable[[int], None] | None = None,
) -> dict[str, Any]:
    """Execute one timed sampling window with full telemetry capture."""
    notes: list[str] = []
    use_builtin = workload in COMMAND_WORKLOADS and not cmd
    if workload in COMMAND_WORKLOADS and cmd:
        mode = "command"
        effective_cmd: str | None = cmd
    elif use_builtin:
        mode = "builtin"
        effective_cmd = None
    else:
        mode = "passive"
        effective_cmd = None
        if cmd:
            notes.append(f"--cmd ignored for workload {workload}")

    driver_cm = (
        builtin_workload_driver(
            workload,
            paths,
            video_file=video_file,
            scroll_hz=scroll_hz,
            browser_bin=browser_bin,
            light_nudge_interval_s=light_nudge_interval_s,
            scroll_flip_interval_s=scroll_flip_interval_s,
        )
        if use_builtin
        else contextlib.nullcontext(None)
    )

    with driver_cm as driver_handle:
        if driver_handle is not None and driver_handle.status != "ok":
            reason = driver_handle.reason or f"built-in driver for {workload} unavailable"
            return _build_unsupported_workload_result(
                workload,
                paths,
                profile=profile,
                reason=reason,
                driver_info={
                    "type": driver_handle.driver_type,
                    "status": driver_handle.status,
                    "reason": reason,
                    **driver_handle.metadata,
                },
            )

        with external_command_guard(effective_cmd) as cmd_proc:
            active_proc = cmd_proc if cmd_proc is not None else (
                driver_handle.proc if driver_handle is not None else None
            )
            with (
                dpms_blank_guard(paths)
                if workload == "dpms-off"
                else contextlib.nullcontext((False, None))
            ) as (dpms_blanked, dpms_note):
                if dpms_note:
                    notes.append(dpms_note)

                backlight_pct = read_backlight_pct(paths)

                if settle_s > 0:
                    sleep_fn(settle_s)

                t_start = monotonic_fn()
                drv_start = (
                    driver_handle.snapshot_fn()
                    if driver_handle is not None and driver_handle.snapshot_fn is not None
                    else None
                )
                irq_start = read_interrupts_snapshot(paths)
                proc_start = read_processes_snapshot(paths)
                cpu_start = read_cpu_snapshot(paths)

                hwmon_snaps: list[dict[str, Any]] = []
                bat_snaps: list[dict[str, Any]] = []
                freq_samples: dict[str, list[float]] = {}

                step_interval = max(interval_s, 0.01)
                deadline = t_start + max(duration_s, 0.0)
                sample_idx = 0

                while True:
                    hwmon_snaps.append(read_hwmon_snapshot(paths))
                    bat = read_battery_snapshot(paths)
                    if bat is not None:
                        bat_snaps.append(bat)
                    for pname, mhz in read_cpu_cur_freqs_mhz(paths).items():
                        freq_samples.setdefault(pname, []).append(mhz)

                    if on_sample_hook is not None:
                        on_sample_hook(sample_idx)
                    sample_idx += 1

                    now = monotonic_fn()
                    remaining = deadline - now
                    if remaining <= 0:
                        break
                    sleep_fn(min(step_interval, remaining))

                t_end = monotonic_fn()
                elapsed_s = max(t_end - t_start, duration_s if t_end == t_start else 1e-6)
                drv_end = (
                    driver_handle.snapshot_fn()
                    if driver_handle is not None and driver_handle.snapshot_fn is not None
                    else None
                )

                irq_end = read_interrupts_snapshot(paths)
                proc_end = read_processes_snapshot(paths)
                cpu_end = read_cpu_snapshot(paths)

                if active_proc is not None and active_proc.poll() is not None:
                    notes.append(f"workload command exited early with code {active_proc.returncode}")

    hwmon_summary = summarize_hwmon(hwmon_snaps)
    prelim_headline_name, prelim_headline = select_headline_power(hwmon_summary, None)
    prelim_mean_w = prelim_headline["mean"] if prelim_headline else None
    battery_summary = summarize_battery(bat_snaps, prelim_mean_w)
    headline_name, headline_stats = select_headline_power(hwmon_summary, battery_summary)
    if battery_summary is not None and headline_stats is not None:
        # Refresh projected hours using final headline mean W.
        e_wh = battery_summary.get("energy_full_wh")
        if e_wh and headline_stats["mean"] > 0:
            battery_summary["projected_battery_hours"] = round(e_wh / headline_stats["mean"], 2)

    interrupts_summary = diff_interrupts(irq_start, irq_end, elapsed_s)
    processes_summary = diff_processes(
        proc_start,
        proc_end,
        elapsed_s,
        max_idle_wakes_per_min=max_idle_wakes_per_min,
        top_n=top_procs,
        clk_tck=paths.effective_clk_tck(),
    )
    cpu_summary = diff_cpu(cpu_start, cpu_end, elapsed_s, freq_samples=freq_samples)

    driver_info: dict[str, Any] | None = None
    if driver_handle is not None:
        driver_info = {
            "type": driver_handle.driver_type,
            "status": driver_handle.status,
            **driver_handle.metadata,
        }
        if drv_start is not None and drv_end is not None:
            if driver_handle.driver_type == "uinput-scroll":
                ticks_sent = max(0, int(drv_end.get("ticks", 0)) - int(drv_start.get("ticks", 0)))
                raw_ev = max(0, int(drv_end.get("events", 0)) - int(drv_start.get("events", 0)))
                driver_info["events_sent"] = ticks_sent
                driver_info["raw_input_events_sent"] = raw_ev
                driver_info["actual_events_per_sec"] = round(ticks_sent / max(elapsed_s, 1e-6), 2)
                if drv_end.get("errors", 0) > drv_start.get("errors", 0):
                    notes.append("uinput write error encountered during scroll window")
            elif driver_handle.driver_type == "uinput-light-desktop":
                nudges_sent = max(
                    0, int(drv_end.get("nudges", 0)) - int(drv_start.get("nudges", 0))
                )
                raw_ev = max(0, int(drv_end.get("events", 0)) - int(drv_start.get("events", 0)))
                driver_info["nudges_sent"] = nudges_sent
                driver_info["events_sent"] = raw_ev
                if drv_end.get("errors", 0) > drv_start.get("errors", 0):
                    notes.append("uinput write error encountered during light-desktop window")
        if driver_handle.driver_type in ("windowed-video", "browser-video"):
            driver_info["avd_irq_per_sec"] = interrupts_summary["avd_irq_per_sec"]
            driver_info["gpu_irq_per_sec"] = interrupts_summary["gpu_irq_per_sec"]

    result: dict[str, Any] = {
        "workload": workload,
        "status": "ok",
        "mode": mode,
        "profile": profile,
        "backlight_pct": backlight_pct,
        "elapsed_s": round(elapsed_s, 3),
        "samples": len(hwmon_snaps),
        "headline_rail": headline_name,
        "headline_power_w": headline_stats,
        "battery": battery_summary,
        "hwmon": hwmon_summary,
        "interrupts": interrupts_summary,
        "processes": processes_summary,
        "cpu": cpu_summary,
        "notes": notes,
    }
    if driver_info is not None:
        result["driver"] = driver_info
    if workload == "dpms-off":
        result["dpms_blanked"] = dpms_blanked
    return result


# ---------------------------------------------------------------------------
# WKDM vs zstd/lz4 bounded temporary zram microbenchmark
# ---------------------------------------------------------------------------


def parse_zram_comp_algorithms(raw: str | None) -> list[str]:
    if not raw:
        return []
    algos: list[str] = []
    for token in raw.split():
        cleaned = token.strip("[]")
        if cleaned and cleaned not in algos:
            algos.append(cleaned)
    return algos


def parse_zram_mm_stat(raw: str | None) -> dict[str, int]:
    """Parse Linux /sys/block/zramN/mm_stat fields."""
    if not raw:
        return {}
    tokens = raw.split()
    keys = (
        "orig_data_size",
        "compr_data_size",
        "mem_used_total",
        "mem_limit",
        "mem_used_max",
        "same_pages",
        "pages_compacted",
        "huge_pages",
        "huge_pages_since",
    )
    parsed: dict[str, int] = {}
    for key, tok in zip(keys, tokens):
        if tok.isdigit():
            parsed[key] = int(tok)
    return parsed


def generate_zram_corpus(pattern: str, num_pages: int, page_size: int = DEFAULT_ZRAM_PAGE_SIZE) -> bytes:
    """Generate deterministic 16 KiB page buffers for zero, heap_structs, text_code, or incompressible patterns."""
    if pattern == "zero":
        return b"\x00" * (num_pages * page_size)
    if pattern == "heap_structs":
        # Realistic 64-bit pointer/struct/zero-padded anonymous RAM pages where word-oriented
        # compressors such as hardware Apple WKdm achieve representative compression ratios.
        chunks: list[bytes] = []
        slots_per_page = page_size // 64
        for p in range(num_pages):
            row = bytearray(page_size)
            for s in range(slots_per_page):
                idx = p * slots_per_page + s
                struct.pack_into(
                    "<QQQIIQQ",
                    row,
                    s * 64,
                    0xFFFF800080000000 + (idx % 32) * 16,
                    0x0000AAAA00001000 + (idx % 16) * 8,
                    0,
                    idx % 256,
                    0x00000001 | ((p & 0xFFFF) << 8),
                    0,
                    0x0000FFFF80000000 + (idx % 8) * 32,
                )
            chunks.append(bytes(row))
        return b"".join(chunks)
    if pattern == "text_code":
        # Structured C/JSON/log-like compressible text varied deterministically per page
        # so pages compress realistically without collapsing into same-page deduplication.
        base_block = (
            b"struct page_frame { uint64_t pfn; uint32_t flags; uint32_t refcount; };\n"
            b"/* deterministic compressible workload page for zram benchmark */\n"
            b'{"subsystem":"memory","policy":"balanced","state":"active","entries":[1,2,3,4,5,6,7,8]}\n'
            b"static inline int clamp_range(int v, int lo, int hi) { return v < lo ? lo : (v > hi ? hi : v); }\n"
        )
        repeats = (page_size // len(base_block)) + 1
        template = (base_block * repeats)[:page_size]
        chunks: list[bytes] = []
        for idx in range(num_pages):
            tag = f"PAGE={idx:08x};HASH={idx * 2654435761 & 0xFFFFFFFF:08x};\n".encode("ascii")
            chunks.append(tag + template[len(tag) :])
        return b"".join(chunks)
    if pattern == "incompressible":
        # Fast, deterministic pseudo-random bytes via SHAKE-128 keyed per page.
        chunks = []
        for idx in range(num_pages):
            h = hashlib.shake_128(f"rouge-zram-incompressible-v1-{idx}".encode("ascii"))
            chunks.append(h.digest(page_size))
        return b"".join(chunks)
    raise ValueError(f"unknown zram corpus pattern: {pattern}")


@contextlib.contextmanager
def temporary_zram_device(paths: SystemPaths) -> Any:
    """
    Acquire an isolated temporary zram device without touching active swap devices.

    Prefers /sys/class/zram-control/hot_add (and hot_remove in finally). Falls
    back to an unused /sys/block/zram* with disksize == 0 (resetting in finally).
    """
    hot_add = paths.sys_root / "class" / "zram-control" / "hot_add"
    hot_remove = paths.sys_root / "class" / "zram-control" / "hot_remove"
    dev_index: int | None = None
    hot_added = False
    sys_dir: Path | None = None

    try:
        if hot_add.exists():
            raw_idx = _read_text(hot_add)
            if raw_idx is not None and raw_idx.isdigit():
                dev_index = int(raw_idx)
                hot_added = True
                sys_dir = paths.sys_root / "block" / f"zram{dev_index}"

        if sys_dir is None:
            block_root = paths.sys_root / "block"
            if block_root.is_dir():
                for cand in sorted(block_root.glob("zram*"), key=lambda p: _natural_key(p.name)):
                    suffix = cand.name[4:]
                    if not suffix.isdigit():
                        continue
                    disksize = _read_int(cand / "disksize")
                    if disksize == 0:
                        dev_index = int(suffix)
                        sys_dir = cand
                        break

        yield dev_index, sys_dir
    finally:
        if sys_dir is not None:
            try:
                reset_file = sys_dir / "reset"
                if reset_file.exists():
                    _write_text(reset_file, "1\n")
            except OSError:
                pass
        if hot_added and dev_index is not None and hot_remove.exists():
            try:
                _write_text(hot_remove, f"{dev_index}\n")
            except OSError:
                pass


def run_wkdm_zram_workload(
    paths: SystemPaths,
    *,
    pages_per_pattern: int = DEFAULT_ZRAM_PAGES_PER_PATTERN,
    page_size: int = DEFAULT_ZRAM_PAGE_SIZE,
    interval_s: float = DEFAULT_INTERVAL_S,
    max_mb: int = DEFAULT_ZRAM_MAX_MB,
    profile: str = "custom",
    monotonic_fn: Callable[[], float] = time.monotonic,
) -> dict[str, Any]:
    """
    Bounded temporary /dev/zram* microbenchmark comparing wkdm vs zstd (and lz4).

    Always resets and releases any temporary zram device in finally, and cleanly
    reports status='unsupported' when wkdm is not advertised in comp_algorithm.
    """
    max_pages = max(1, (max_mb * 1024 * 1024) // page_size)
    bounded_pages = max(1, min(pages_per_pattern, max_pages))
    bytes_per_run = bounded_pages * page_size
    notes: list[str] = []

    t_overall_start = monotonic_fn()
    hwmon_overall: list[dict[str, Any]] = [read_hwmon_snapshot(paths)]
    bat_overall: list[dict[str, Any]] = []
    b0 = read_battery_snapshot(paths)
    if b0 is not None:
        bat_overall.append(b0)
    irq_start = read_interrupts_snapshot(paths)
    proc_start = read_processes_snapshot(paths)
    cpu_start = read_cpu_snapshot(paths)

    wkdm_report: dict[str, Any] = {
        "status": "unsupported",
        "reason": None,
        "device": None,
        "page_size": page_size,
        "pages_per_pattern": bounded_pages,
        "available_algorithms": [],
        "wkdm_available": False,
        "benchmarks": {},
    }

    try:
        with temporary_zram_device(paths) as (dev_index, sys_dir):
            if dev_index is None or sys_dir is None or not sys_dir.is_dir():
                wkdm_report["status"] = "unsupported"
                wkdm_report["reason"] = "no unused zram device or zram-control available"
            else:
                dev_name = f"zram{dev_index}"
                dev_node = paths.dev_root / dev_name
                wkdm_report["device"] = dev_name
                available = parse_zram_comp_algorithms(_read_text(sys_dir / "comp_algorithm"))
                wkdm_report["available_algorithms"] = available
                wkdm_present = "wkdm" in available
                wkdm_report["wkdm_available"] = wkdm_present

                if not wkdm_present:
                    wkdm_report["status"] = "unsupported"
                    wkdm_report["reason"] = "wkdm not advertised in comp_algorithm"
                elif not dev_node.exists():
                    wkdm_report["status"] = "unsupported"
                    wkdm_report["reason"] = f"block device {dev_node} not present"
                else:
                    target_algos = [a for a in ("wkdm", "zstd", "lz4") if a in available]
                    patterns = ("zero", "heap_structs", "text_code", "incompressible")
                    corpora = {
                        pat: generate_zram_corpus(pat, bounded_pages, page_size)
                        for pat in patterns
                    }
                    expected_sha = {
                        pat: hashlib.sha256(buf).hexdigest() for pat, buf in corpora.items()
                    }
                    use_direct = hasattr(os, "O_DIRECT") and stat.S_ISBLK(os.stat(dev_node).st_mode)
                    benchmarks: dict[str, dict[str, Any]] = {}

                    for algo in target_algos:
                        benchmarks[algo] = {}
                        for pat in patterns:
                            payload = corpora[pat]
                            _write_text(sys_dir / "reset", "1\n")
                            _write_text(sys_dir / "comp_algorithm", f"{algo}\n")
                            _write_text(sys_dir / "disksize", f"{bytes_per_run}\n")

                            run_hwmon: list[dict[str, Any]] = [read_hwmon_snapshot(paths)]
                            stop_evt = threading.Event()

                            def _sampler() -> None:
                                while not stop_evt.wait(max(interval_s, 0.05)):
                                    run_hwmon.append(read_hwmon_snapshot(paths))

                            sampler_thread = threading.Thread(target=_sampler, daemon=True)
                            sampler_thread.start()
                            chunk_bytes = 1024 * 1024
                            t0 = monotonic_fn()
                            t1 = t0
                            t2 = t0
                            readback_ok = False
                            try:
                                if use_direct:
                                    wbuf = mmap.mmap(-1, len(payload))
                                    rbuf = mmap.mmap(-1, min(chunk_bytes, len(payload)))
                                    mv = memoryview(wbuf)
                                    fd = os.open(dev_node, os.O_RDWR | os.O_DIRECT)
                                    try:
                                        wbuf.write(payload)
                                        t0 = monotonic_fn()
                                        for off in range(0, len(payload), chunk_bytes):
                                            step = min(chunk_bytes, len(payload) - off)
                                            written = os.pwrite(fd, mv[off : off + step], off)
                                            if written != step:
                                                raise OSError(
                                                    f"short O_DIRECT write on {dev_node}: {written} != {step}"
                                                )
                                        t1 = monotonic_fn()
                                        h = hashlib.sha256()
                                        for off in range(0, len(payload), chunk_bytes):
                                            step = min(chunk_bytes, len(payload) - off)
                                            if step == len(rbuf):
                                                got = os.preadv(fd, [rbuf], off)
                                                if got != step:
                                                    raise OSError(
                                                        f"short O_DIRECT read on {dev_node}: {got} != {step}"
                                                    )
                                                h.update(rbuf)
                                            else:
                                                tail = mmap.mmap(-1, step)
                                                try:
                                                    got = os.preadv(fd, [tail], off)
                                                    if got != step:
                                                        raise OSError(
                                                            f"short O_DIRECT tail read on {dev_node}: {got} != {step}"
                                                        )
                                                    h.update(tail)
                                                finally:
                                                    tail.close()
                                        t2 = monotonic_fn()
                                        readback_ok = h.hexdigest() == expected_sha[pat]
                                    finally:
                                        os.close(fd)
                                        mv.release()
                                        wbuf.close()
                                        rbuf.close()
                                else:
                                    with open(dev_node, "r+b", buffering=0) as fdev:
                                        mv = memoryview(payload)
                                        for off in range(0, len(payload), chunk_bytes):
                                            fdev.write(mv[off : off + chunk_bytes])
                                        os.fsync(fdev.fileno())
                                        t1 = monotonic_fn()
                                        fdev.seek(0)
                                        h = hashlib.sha256()
                                        rem = len(payload)
                                        while rem > 0:
                                            data = fdev.read(min(chunk_bytes, rem))
                                            if not data:
                                                break
                                            h.update(data)
                                            rem -= len(data)
                                        t2 = monotonic_fn()
                                        readback_ok = rem == 0 and h.hexdigest() == expected_sha[pat]
                                if not readback_ok:
                                    raise OSError(
                                        f"SHA-256 readback mismatch on {dev_node} ({algo}/{pat})"
                                    )
                            finally:
                                stop_evt.set()
                                sampler_thread.join(timeout=2.0)
                                run_hwmon.append(read_hwmon_snapshot(paths))

                            hwmon_overall.extend(run_hwmon)
                            mm = parse_zram_mm_stat(_read_text(sys_dir / "mm_stat"))
                            elapsed = max(t1 - t0, 1e-6)
                            read_elapsed = max(t2 - t1, 1e-6)
                            orig = mm.get("orig_data_size", 0)
                            compr = mm.get("compr_data_size", 0)
                            mem_used = mm.get("mem_used_total", 0)
                            same_pages = mm.get("same_pages", 0)
                            huge_pages = mm.get("huge_pages", 0)

                            comp_ratio = round(orig / compr, 4) if orig > 0 and compr > 0 else None
                            eff_ratio = (
                                round(orig / mem_used, 4) if orig > 0 and mem_used > 0 else None
                            )
                            run_hwmon_summary = summarize_hwmon(run_hwmon)
                            _, run_headline = select_headline_power(run_hwmon_summary, None)

                            entry: dict[str, Any] = {
                                "pages": bounded_pages,
                                "elapsed_s": round(elapsed, 4),
                                "pages_per_sec": round(bounded_pages / elapsed, 2),
                                "read_elapsed_s": round(read_elapsed, 4),
                                "read_pages_per_sec": round(bounded_pages / read_elapsed, 2),
                                "readback_sha256_ok": readback_ok,
                                "direct_io": use_direct,
                                "throughput_mib_s": round(
                                    (bytes_per_run / (1024.0 * 1024.0)) / elapsed, 2
                                ),
                                "orig_data_size": orig,
                                "compr_data_size": compr,
                                "mem_used_total": mem_used,
                                "same_pages": same_pages,
                                "huge_pages": huge_pages,
                                "compression_ratio": comp_ratio,
                                "effective_ratio": eff_ratio,
                                "smc_power_w": run_headline,
                            }
                            if pat == "incompressible" and orig > 0:
                                entry["incompressible_store_ratio"] = round(compr / orig, 4)
                                entry["huge_page_fraction"] = round(
                                    huge_pages / max(bounded_pages, 1), 4
                                )
                            benchmarks[algo][pat] = entry

                    wkdm_report["status"] = "ok"
                    wkdm_report["benchmarks"] = benchmarks
    except OSError as exc:
        wkdm_report["status"] = "error"
        wkdm_report["reason"] = str(exc)
        notes.append(f"wkdm-zram failed: {exc}")

    hwmon_overall.append(read_hwmon_snapshot(paths))
    b1 = read_battery_snapshot(paths)
    if b1 is not None:
        bat_overall.append(b1)
    t_overall_end = monotonic_fn()
    elapsed_overall = max(t_overall_end - t_overall_start, 1e-6)
    irq_end = read_interrupts_snapshot(paths)
    proc_end = read_processes_snapshot(paths)
    cpu_end = read_cpu_snapshot(paths)

    hwmon_summary = summarize_hwmon(hwmon_overall)
    _, prelim_headline = select_headline_power(hwmon_summary, None)
    battery_summary = summarize_battery(
        bat_overall, prelim_headline["mean"] if prelim_headline else None
    )
    headline_name, headline_stats = select_headline_power(hwmon_summary, battery_summary)

    return {
        "workload": "wkdm-zram",
        "status": wkdm_report["status"],
        "mode": "microbenchmark",
        "profile": profile,
        "backlight_pct": read_backlight_pct(paths),
        "elapsed_s": round(elapsed_overall, 3),
        "samples": len(hwmon_overall),
        "headline_rail": headline_name,
        "headline_power_w": headline_stats,
        "battery": battery_summary,
        "hwmon": hwmon_summary,
        "interrupts": diff_interrupts(irq_start, irq_end, elapsed_overall),
        "processes": diff_processes(
            proc_start,
            proc_end,
            elapsed_overall,
            clk_tck=paths.effective_clk_tck(),
        ),
        "cpu": diff_cpu(cpu_start, cpu_end, elapsed_overall),
        "wkdm_zram": wkdm_report,
        "notes": notes,
    }


def run_measure(
    paths: SystemPaths,
    *,
    workloads: list[str],
    profile: str | None = None,
    settle_s: float | None = None,
    duration_s: float | None = None,
    interval_s: float = DEFAULT_INTERVAL_S,
    backlight_raw: int | None = None,
    kbd_backlight_raw: int | None = None,
    cmd: str | None = None,
    video_file: Path | None = None,
    scroll_hz: float = DEFAULT_SCROLL_HZ,
    browser_bin: str | None = None,
    light_nudge_interval_s: float = DEFAULT_LIGHT_NUDGE_INTERVAL_S,
    scroll_flip_interval_s: float = DEFAULT_SCROLL_FLIP_INTERVAL_S,
    max_idle_wakes_per_min: float = DEFAULT_MAX_IDLE_WAKES_PER_MIN,
    top_procs: int = DEFAULT_TOP_PROCS,
    zram_pages: int = DEFAULT_ZRAM_PAGES_PER_PATTERN,
    zram_max_mb: int = DEFAULT_ZRAM_MAX_MB,
    label: str | None = None,
    commit: str | None = None,
    sleep_fn: Callable[[float], None] = time.sleep,
    monotonic_fn: Callable[[], float] = time.monotonic,
    on_sample_hook: Callable[[int], None] | None = None,
) -> dict[str, Any]:
    """Run all requested workloads under guaranteed backlight restoration."""
    eff_profile, eff_duration_s, eff_settle_s = resolve_measure_timing(
        profile, duration_s, settle_s
    )
    workload_results: dict[str, Any] = {}
    guard_notes: list[str] = []

    with backlight_guard(paths, backlight_raw, kbd_backlight_raw) as bl_notes:
        guard_notes.extend(bl_notes)
        system_meta = collect_system_metadata(paths)
        for wl in workloads:
            if wl == "wkdm-zram":
                workload_results[wl] = run_wkdm_zram_workload(
                    paths,
                    pages_per_pattern=zram_pages,
                    interval_s=interval_s,
                    max_mb=zram_max_mb,
                    profile=eff_profile,
                    monotonic_fn=monotonic_fn,
                )
            else:
                workload_results[wl] = run_sampling_window(
                    wl,
                    paths,
                    settle_s=eff_settle_s,
                    duration_s=eff_duration_s,
                    interval_s=interval_s,
                    max_idle_wakes_per_min=max_idle_wakes_per_min,
                    top_procs=top_procs,
                    cmd=cmd,
                    profile=eff_profile,
                    video_file=video_file,
                    scroll_hz=scroll_hz,
                    browser_bin=browser_bin,
                    light_nudge_interval_s=light_nudge_interval_s,
                    scroll_flip_interval_s=scroll_flip_interval_s,
                    sleep_fn=sleep_fn,
                    monotonic_fn=monotonic_fn,
                    on_sample_hook=on_sample_hook,
                )

    return {
        "schema_version": SCHEMA_VERSION,
        "tool": TOOL_NAME,
        "timestamp_utc": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "label": label,
        "commit": commit,
        "system": system_meta,
        "config": {
            "workloads": workloads,
            "profile": eff_profile,
            "settle_s": eff_settle_s,
            "duration_s": eff_duration_s,
            "interval_s": interval_s,
            "backlight": backlight_raw,
            "kbd_backlight": kbd_backlight_raw,
            "max_idle_wakes_per_min": max_idle_wakes_per_min,
            "cmd": cmd,
            "video_file": str(video_file) if video_file is not None else None,
            "scroll_hz": scroll_hz,
            "browser_bin": browser_bin,
        },
        "notes": guard_notes,
        "workloads": workload_results,
    }


# ---------------------------------------------------------------------------
# Comparison & report formatting
# ---------------------------------------------------------------------------


def _projected_hours(wl_data: dict[str, Any]) -> tuple[float | None, str]:
    bat = wl_data.get("battery") or {}
    source = bat.get("power_source") or "unknown"
    proj = bat.get("projected_battery_hours")
    if proj is not None:
        return float(proj), source
    e_wh = bat.get("energy_full_wh")
    headline = wl_data.get("headline_power_w") or {}
    mean_w = headline.get("mean")
    if e_wh and mean_w and mean_w > 0:
        return round(float(e_wh) / float(mean_w), 2), source
    return None, source


def _top_wakers_brief(wl_data: dict[str, Any], limit: int = 3) -> list[dict[str, Any]]:
    procs = (wl_data.get("processes") or {}).get("top_wakers") or []
    return [
        {
            "comm": p.get("comm", "?"),
            "unit": p.get("unit", "-"),
            "wakes_per_min": p.get("wakes_per_min", 0.0),
        }
        for p in procs[:limit]
    ]


def parse_allow_daemons_arg(raw_items: list[str] | None) -> frozenset[str]:
    if not raw_items:
        return frozenset()
    allowed: set[str] = set()
    for item in raw_items:
        for part in item.split(","):
            tok = part.strip()
            if tok:
                allowed.add(tok)
    return frozenset(allowed)


def _iter_workload_processes(wl_data: dict[str, Any]) -> list[dict[str, Any]]:
    procs_block = wl_data.get("processes") or {}
    seen: set[tuple[Any, Any, Any]] = set()
    merged: list[dict[str, Any]] = []
    for key in ("flagged_daemons", "top_wakers"):
        for proc in procs_block.get(key) or []:
            sig = (proc.get("pid"), proc.get("comm"), proc.get("unit"))
            if sig not in seen:
                seen.add(sig)
                merged.append(proc)
    merged.sort(key=lambda r: (-float(r.get("wakes_per_min", 0.0)), str(r.get("comm", ""))))
    return merged


def _workload_backlight_pct(report: dict[str, Any], wl_data: dict[str, Any]) -> float | None:
    val = wl_data.get("backlight_pct")
    if isinstance(val, (int, float)):
        return float(val)
    sys_bl = (report.get("system") or {}).get("backlight") or {}
    sys_pct = sys_bl.get("pct")
    if isinstance(sys_pct, (int, float)):
        return float(sys_pct)
    return None


def compare_reports(
    before: dict[str, Any],
    after: dict[str, Any],
    fail_on_regression_pct: float | None = None,
    max_idle_wakes_per_min: float | None = None,
    max_gpu_irq_per_sec: float | None = None,
    allow_daemons: Iterable[str] | None = None,
    fail_on_brightness_mismatch: bool = False,
) -> dict[str, Any]:
    """Compare before/after JSON reports and enforce power, wakeup, GPU IRQ, and brightness gates."""
    b_wls: dict[str, Any] = before.get("workloads") or {}
    a_wls: dict[str, Any] = after.get("workloads") or {}
    allowed_set = frozenset(allow_daemons or ())

    common = [w for w in STANDARD_WORKLOADS if w in b_wls and w in a_wls]
    for w in sorted(set(b_wls) & set(a_wls)):
        if w not in common:
            common.append(w)

    only_before = sorted(set(b_wls) - set(a_wls))
    only_after = sorted(set(a_wls) - set(b_wls))

    rows: list[dict[str, Any]] = []
    regressions: list[dict[str, Any]] = []
    idle_wakeup_violations: list[dict[str, Any]] = []
    gpu_irq_violations: list[dict[str, Any]] = []
    brightness_mismatches: list[dict[str, Any]] = []
    warnings: list[str] = []

    for wl in common:
        bw = b_wls[wl]
        aw = a_wls[wl]
        b_pwr = bw.get("headline_power_w") or {}
        a_pwr = aw.get("headline_power_w") or {}
        b_med = b_pwr.get("median")
        a_med = a_pwr.get("median")
        a_min = a_pwr.get("min")

        delta_w: float | None = None
        delta_pct: float | None = None
        if isinstance(b_med, (int, float)) and isinstance(a_med, (int, float)):
            delta_w = round(a_med - b_med, 4)
            if b_med > 0:
                delta_pct = round(((a_med - b_med) / b_med) * 100.0, 2)

        b_hours, b_src = _projected_hours(bw)
        a_hours, a_src = _projected_hours(aw)

        b_gpu_irq = (bw.get("interrupts") or {}).get("gpu_irq_per_sec")
        a_gpu_irq = (aw.get("interrupts") or {}).get("gpu_irq_per_sec")

        b_bl_pct = _workload_backlight_pct(before, bw)
        a_bl_pct = _workload_backlight_pct(after, aw)
        bl_delta_pct: float | None = None
        if b_bl_pct is not None and a_bl_pct is not None:
            bl_delta_pct = round(a_bl_pct - b_bl_pct, 1)

        wl_brightness_mismatch = (
            wl in SCREEN_ON_WORKLOADS
            and b_bl_pct is not None
            and a_bl_pct is not None
            and abs(a_bl_pct - b_bl_pct) > BRIGHTNESS_MISMATCH_TOLERANCE_PCT
        )

        regressed = (
            fail_on_regression_pct is not None
            and delta_pct is not None
            and delta_pct > fail_on_regression_pct
        )

        row: dict[str, Any] = {
            "workload": wl,
            "before_rail": bw.get("headline_rail"),
            "after_rail": aw.get("headline_rail"),
            "before_median_w": b_med,
            "after_median_w": a_med,
            "after_min_w": a_min,
            "delta_w": delta_w,
            "delta_pct": delta_pct,
            "before_projected_hours": b_hours,
            "before_power_source": b_src,
            "after_projected_hours": a_hours,
            "after_power_source": a_src,
            "before_gpu_irq_per_sec": b_gpu_irq,
            "after_gpu_irq_per_sec": a_gpu_irq,
            "before_backlight_pct": b_bl_pct,
            "after_backlight_pct": a_bl_pct,
            "backlight_delta_pct": bl_delta_pct,
            "brightness_mismatch": wl_brightness_mismatch,
            "before_top_wakers": _top_wakers_brief(bw),
            "after_top_wakers": _top_wakers_brief(aw),
            "regressed": regressed,
        }
        rows.append(row)
        if regressed:
            regressions.append(
                {
                    "workload": wl,
                    "before_median_w": b_med,
                    "after_median_w": a_med,
                    "delta_pct": delta_pct,
                    "threshold_pct": fail_on_regression_pct,
                }
            )
        if wl_brightness_mismatch and b_bl_pct is not None and a_bl_pct is not None:
            diff_val = round(a_bl_pct - b_bl_pct, 1)
            msg = (
                f"{wl}: display backlight mismatch {b_bl_pct:.1f}% -> {a_bl_pct:.1f}% "
                f"({diff_val:+.1f}%, exceeds +/-{BRIGHTNESS_MISMATCH_TOLERANCE_PCT:.1f}%)"
            )
            brightness_mismatches.append(
                {
                    "workload": wl,
                    "before_backlight_pct": round(b_bl_pct, 1),
                    "after_backlight_pct": round(a_bl_pct, 1),
                    "delta_pct": diff_val,
                    "tolerance_pct": BRIGHTNESS_MISMATCH_TOLERANCE_PCT,
                    "message": msg,
                }
            )
            warnings.append(msg)

    # Check idle wakeup and idle GPU IRQ gates across idle workloads present in AFTER.
    for wl in IDLE_WORKLOADS:
        aw = a_wls.get(wl)
        if not isinstance(aw, dict):
            continue
        if max_idle_wakes_per_min is not None:
            for proc in _iter_workload_processes(aw):
                comm = str(proc.get("comm") or "?")
                unit = str(proc.get("unit") or "-")
                wpm = float(proc.get("wakes_per_min") or 0.0)
                if comm in allowed_set or unit in allowed_set:
                    continue
                if wpm > max_idle_wakes_per_min:
                    idle_wakeup_violations.append(
                        {
                            "workload": wl,
                            "pid": proc.get("pid"),
                            "comm": comm,
                            "unit": unit,
                            "wakes_per_min": round(wpm, 2),
                            "threshold_wakes_per_min": max_idle_wakes_per_min,
                        }
                    )
        if max_gpu_irq_per_sec is not None:
            a_gpu_irq = (aw.get("interrupts") or {}).get("gpu_irq_per_sec")
            if isinstance(a_gpu_irq, (int, float)) and float(a_gpu_irq) > max_gpu_irq_per_sec:
                gpu_irq_violations.append(
                    {
                        "workload": wl,
                        "gpu_irq_per_sec": round(float(a_gpu_irq), 3),
                        "threshold_gpu_irq_per_sec": max_gpu_irq_per_sec,
                    }
                )

    has_brightness_mismatch = len(brightness_mismatches) > 0
    passed = (
        len(regressions) == 0
        and len(idle_wakeup_violations) == 0
        and len(gpu_irq_violations) == 0
        and (not fail_on_brightness_mismatch or not has_brightness_mismatch)
    )

    return {
        "before": {
            "label": before.get("label"),
            "commit": before.get("commit"),
            "timestamp_utc": before.get("timestamp_utc"),
            "kernel_release": (before.get("system") or {}).get("kernel_release"),
        },
        "after": {
            "label": after.get("label"),
            "commit": after.get("commit"),
            "timestamp_utc": after.get("timestamp_utc"),
            "kernel_release": (after.get("system") or {}).get("kernel_release"),
        },
        "gates": {
            "fail_on_regression_pct": fail_on_regression_pct,
            "max_idle_wakes_per_min": max_idle_wakes_per_min,
            "max_gpu_irq_per_sec": max_gpu_irq_per_sec,
            "allow_daemons": sorted(allowed_set),
            "fail_on_brightness_mismatch": fail_on_brightness_mismatch,
        },
        "fail_on_regression_pct": fail_on_regression_pct,
        "brightness_mismatch": has_brightness_mismatch,
        "brightness_mismatches": brightness_mismatches,
        "warnings": warnings,
        "passed": passed,
        "regressions": regressions,
        "idle_wakeup_violations": idle_wakeup_violations,
        "gpu_irq_violations": gpu_irq_violations,
        "workloads": rows,
        "only_in_before": only_before,
        "only_in_after": only_after,
    }


def _fmt_num(val: float | None, digits: int = 2, signed: bool = False, suffix: str = "") -> str:
    if val is None:
        return "-"
    sign = "+" if signed and val > 0 else ""
    return f"{sign}{val:.{digits}f}{suffix}"


def _fmt_wakers_inline(wakers: list[dict[str, Any]]) -> str:
    if not wakers:
        return "-"
    return ", ".join(f"{w['comm']} ({w['wakes_per_min']:.1f}/m)" for w in wakers)


def render_compare_markdown(comp: dict[str, Any]) -> str:
    lines: list[str] = []
    b_meta = comp["before"]
    a_meta = comp["after"]
    lines.append("# Apple Silicon Power Comparison")
    lines.append("")
    b_tag = " @ ".join(p for p in (b_meta.get("label"), b_meta.get("commit")) if p)
    a_tag = " @ ".join(p for p in (a_meta.get("label"), a_meta.get("commit")) if p)
    lines.append(
        f"- **Before**: kernel `{b_meta.get('kernel_release') or 'unknown'}`"
        + (f" ({b_tag})" if b_tag else "")
    )
    lines.append(
        f"- **After**: kernel `{a_meta.get('kernel_release') or 'unknown'}`"
        + (f" ({a_tag})" if a_tag else "")
    )
    gates = comp.get("gates") or {}
    gate_parts: list[str] = []
    if gates.get("fail_on_regression_pct") is not None:
        gate_parts.append(f"power <= +{gates['fail_on_regression_pct']:.1f}%")
    if gates.get("max_idle_wakes_per_min") is not None:
        gate_parts.append(f"idle wakes <= {gates['max_idle_wakes_per_min']:.1f}/min")
    if gates.get("max_gpu_irq_per_sec") is not None:
        gate_parts.append(f"idle GPU IRQ <= {gates['max_gpu_irq_per_sec']:.1f}/s")
    if gates.get("fail_on_brightness_mismatch"):
        gate_parts.append(f"backlight delta <= +/-{BRIGHTNESS_MISMATCH_TOLERANCE_PCT:.1f}%")
    if gate_parts:
        status = "PASS" if comp["passed"] else "FAIL"
        lines.append(f"- **Regression gates** ({', '.join(gate_parts)}): **{status}**")
        if gates.get("allow_daemons"):
            lines.append(f"- **Allowed daemons**: {', '.join(gates['allow_daemons'])}")
    if comp.get("brightness_mismatch"):
        lines.append("")
        lines.append(
            f"> **WARNING: Display brightness mismatch detected** "
            f"(tolerance +/-{BRIGHTNESS_MISMATCH_TOLERANCE_PCT:.1f}%; wattage comparison may be invalid):"
        )
        for mm in comp.get("brightness_mismatches") or []:
            lines.append(
                f"> - `{mm['workload']}`: `{mm['before_backlight_pct']:.1f}% -> "
                f"{mm['after_backlight_pct']:.1f}%` ({mm['delta_pct']:+.1f}%)"
            )
    lines.append("")
    lines.append(
        "| Workload | Before median (W) | After median (W) | After min (W) | Delta (W) | Delta (%) | Projected battery | GPU IRQ/s | Top wakers (before -> after) |"
    )
    lines.append(
        "| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: | --- |"
    )

    for row in comp["workloads"]:
        bh = _fmt_num(row["before_projected_hours"], 1, suffix="h")
        ah = _fmt_num(row["after_projected_hours"], 1, suffix="h")
        bsrc = row["before_power_source"]
        asrc = row["after_power_source"]
        src_tag = bsrc if bsrc == asrc else f"{bsrc}->{asrc}"
        proj_cell = f"{bh} -> {ah} ({src_tag})"

        bgpu = _fmt_num(row["before_gpu_irq_per_sec"], 1)
        agpu = _fmt_num(row["after_gpu_irq_per_sec"], 1)
        gpu_cell = f"{bgpu} -> {agpu}"

        wakers_cell = (
            f"{_fmt_wakers_inline(row['before_top_wakers'])} -> "
            f"{_fmt_wakers_inline(row['after_top_wakers'])}"
        )
        tags: list[str] = []
        if row["regressed"]:
            tags.append("REGRESSED")
        if row.get("brightness_mismatch"):
            tags.append("BRIGHTNESS MISMATCH")
        wl_name = f"{row['workload']} [{', '.join(tags)}]" if tags else row["workload"]

        lines.append(
            f"| {wl_name} | {_fmt_num(row['before_median_w'], 3)} | "
            f"{_fmt_num(row['after_median_w'], 3)} | {_fmt_num(row['after_min_w'], 3)} | "
            f"{_fmt_num(row['delta_w'], 3, signed=True)} | "
            f"{_fmt_num(row['delta_pct'], 1, signed=True, suffix='%')} | "
            f"{proj_cell} | {gpu_cell} | {wakers_cell} |"
        )

    if comp["only_in_before"]:
        lines.append("")
        lines.append(f"Only in before: {', '.join(comp['only_in_before'])}")
    if comp["only_in_after"]:
        lines.append("")
        lines.append(f"Only in after: {', '.join(comp['only_in_after'])}")
    if comp["regressions"]:
        lines.append("")
        lines.append("## Power Regressions")
        for reg in comp["regressions"]:
            lines.append(
                f"- `{reg['workload']}`: {reg['before_median_w']:.3f} W -> "
                f"{reg['after_median_w']:.3f} W (+{reg['delta_pct']:.1f}% > "
                f"+{reg['threshold_pct']:.1f}%)"
            )
    if comp.get("brightness_mismatches"):
        lines.append("")
        lines.append("## Display Brightness Mismatch Warnings")
        for mm in comp["brightness_mismatches"]:
            lines.append(
                f"- `{mm['workload']}`: backlight {mm['before_backlight_pct']:.1f}% -> "
                f"{mm['after_backlight_pct']:.1f}% ({mm['delta_pct']:+.1f}%, "
                f"tolerance +/-{mm['tolerance_pct']:.1f}%)"
            )
    if comp.get("idle_wakeup_violations"):
        lines.append("")
        lines.append("## Idle Wakeup Violations")
        for vio in comp["idle_wakeup_violations"]:
            lines.append(
                f"- `{vio['workload']}`: daemon `{vio['comm']}` (unit `{vio['unit']}`, "
                f"pid {vio['pid']}) woke {vio['wakes_per_min']:.2f}/min > "
                f"{vio['threshold_wakes_per_min']:.2f}/min"
            )
    if comp.get("gpu_irq_violations"):
        lines.append("")
        lines.append("## Idle GPU IRQ Violations")
        for vio in comp["gpu_irq_violations"]:
            lines.append(
                f"- `{vio['workload']}`: GPU IRQ rate {vio['gpu_irq_per_sec']:.2f}/s > "
                f"{vio['threshold_gpu_irq_per_sec']:.2f}/s"
            )
    return "\n".join(lines) + "\n"


def render_idle_audit_markdown(report: dict[str, Any]) -> str:
    wl = (report.get("workloads") or {}).get("idle-audit")
    if wl is None:
        return "No idle-audit workload data available.\n"
    procs = wl.get("processes") or {}
    threshold = procs.get("max_idle_wakes_per_min", DEFAULT_MAX_IDLE_WAKES_PER_MIN)
    flagged = procs.get("flagged_daemons") or []
    top_wakers = procs.get("top_wakers") or []
    headline = wl.get("headline_power_w") or {}
    bat = wl.get("battery") or {}
    sys_meta = report.get("system") or {}

    lines: list[str] = [
        "# Idle Wakeup Audit",
        "",
        f"- **Kernel**: `{sys_meta.get('kernel_release') or 'unknown'}`",
        f"- **Window**: {procs.get('elapsed_s', wl.get('elapsed_s'))} s "
        f"(threshold: <= {threshold:.1f} wakes/min)",
        f"- **Headline power**: {_fmt_num(headline.get('median'), 3, suffix=' W')} "
        f"({wl.get('headline_rail') or 'n/a'}, source: {bat.get('power_source') or 'unknown'})",
        f"- **Flagged daemons**: {len(flagged)}",
        "",
        "| pid | comm | unit | wakes/min | cpu_ms/min | voluntary | nonvoluntary |",
        "| ---: | --- | --- | ---: | ---: | ---: | ---: |",
    ]
    for row in top_wakers:
        comm = f"{row['comm']} (!)" if row.get("flagged") else row["comm"]
        lines.append(
            f"| {row['pid']} | {comm} | {row['unit']} | "
            f"{row['wakes_per_min']:.2f} | {row['cpu_ms_per_min']:.2f} | "
            f"{row['voluntary']} | {row['nonvoluntary']} |"
        )
    if not top_wakers:
        lines.append("| - | (no waking processes observed) | - | 0.00 | 0.00 | 0 | 0 |")
    return "\n".join(lines) + "\n"


def render_measure_markdown(report: dict[str, Any]) -> str:
    sys_meta = report.get("system") or {}
    cfg = report.get("config") or {}
    lines: list[str] = [
        "# Apple Silicon Power Measurement",
        "",
        f"- **Kernel**: `{sys_meta.get('kernel_release') or 'unknown'}` "
        f"(page_size={sys_meta.get('page_size')}, tainted={sys_meta.get('tainted')})",
    ]
    if cfg.get("profile"):
        lines.append(
            f"- **Profile**: `{cfg['profile']}` "
            f"(duration={cfg.get('duration_s')} s, settle={cfg.get('settle_s')} s)"
        )
    if report.get("label"):
        lines.append(f"- **Label**: `{report['label']}`")
    if report.get("commit"):
        lines.append(f"- **Commit**: `{report['commit']}`")
    lines.append("")
    lines.append(
        "| Workload | Rail | Median (W) | Min (W) | P95 (W) | Backlight | Projected battery | GPU IRQ/s | Max SoC (C) | Flagged wakes |"
    )
    lines.append("| --- | --- | ---: | ---: | ---: | ---: | --- | ---: | ---: | ---: |")

    unsupported_notes: list[tuple[str, str]] = []
    for wl_name, wl in (report.get("workloads") or {}).items():
        pwr = wl.get("headline_power_w") or {}
        proj, src = _projected_hours(wl)
        proj_cell = f"{_fmt_num(proj, 1, suffix='h')} ({src})"
        gpu_irq = (wl.get("interrupts") or {}).get("gpu_irq_per_sec")
        soc_temp = ((wl.get("hwmon") or {}).get("temp_summary_c") or {}).get("max_soc_temp_c")
        flagged_cnt = (wl.get("processes") or {}).get("flagged_count", 0)
        bl_cell = _fmt_num(wl.get("backlight_pct"), 1, suffix="%")
        wl_label = f"{wl_name} [unsupported]" if wl.get("status") == "unsupported" else wl_name
        if wl.get("status") == "unsupported" and wl.get("reason"):
            unsupported_notes.append((wl_name, str(wl["reason"])))
        lines.append(
            f"| {wl_label} | {wl.get('headline_rail') or '-'} | "
            f"{_fmt_num(pwr.get('median'), 3)} | {_fmt_num(pwr.get('min'), 3)} | "
            f"{_fmt_num(pwr.get('p95'), 3)} | {bl_cell} | {proj_cell} | "
            f"{_fmt_num(gpu_irq, 1)} | {_fmt_num(soc_temp, 1)} | {flagged_cnt} |"
        )

    if unsupported_notes:
        lines.append("")
        lines.append("## Unsupported Workloads")
        for wl_name, reason in unsupported_notes:
            lines.append(f"- `{wl_name}`: {reason}")

    wkdm_wl = (report.get("workloads") or {}).get("wkdm-zram")
    if wkdm_wl and "wkdm_zram" in wkdm_wl:
        wz = wkdm_wl["wkdm_zram"]
        lines.append("")
        lines.append("## WKDM vs zram Microbenchmark")
        lines.append("")
        lines.append(
            f"- **Status**: `{wz.get('status')}`"
            + (f" ({wz['reason']})" if wz.get("reason") else "")
        )
        if wz.get("benchmarks"):
            lines.append("")
            lines.append(
                "| Algorithm | Pattern | Pages/s | Ratio (orig/compr) | Same pages | Huge pages | SMC median (W) |"
            )
            lines.append("| --- | --- | ---: | ---: | ---: | ---: | ---: |")
            for algo, pats in wz["benchmarks"].items():
                for pat, data in pats.items():
                    smc_med = (data.get("smc_power_w") or {}).get("median")
                    lines.append(
                        f"| {algo} | {pat} | {_fmt_num(data.get('pages_per_sec'), 1)} | "
                        f"{_fmt_num(data.get('compression_ratio'), 2)} | "
                        f"{data.get('same_pages', 0)} | {data.get('huge_pages', 0)} | "
                        f"{_fmt_num(smc_med, 3)} |"
                    )
    return "\n".join(lines) + "\n"


# ---------------------------------------------------------------------------
# Chronological JSONL history for load-creep tracking
# ---------------------------------------------------------------------------


def build_history_record(report: dict[str, Any]) -> dict[str, Any]:
    """Build one compact JSONL summary record from a measurement report."""
    sys_meta = report.get("system") or {}
    wl_entries: dict[str, Any] = {}
    for wl_name, wl in (report.get("workloads") or {}).items():
        pwr = wl.get("headline_power_w") or {}
        procs = wl.get("processes") or {}
        top_wakers = procs.get("top_wakers") or []
        top_waker = None
        if top_wakers:
            tw = top_wakers[0]
            top_waker = f"{tw.get('comm', '?')} ({float(tw.get('wakes_per_min', 0.0)):.1f}/m)"
        proj, src = _projected_hours(wl)
        wl_entries[wl_name] = {
            "status": wl.get("status", "ok"),
            "profile": wl.get("profile"),
            "backlight_pct": wl.get("backlight_pct"),
            "headline_rail": wl.get("headline_rail"),
            "median_w": pwr.get("median"),
            "min_w": pwr.get("min"),
            "mean_w": pwr.get("mean"),
            "gpu_irq_per_sec": (wl.get("interrupts") or {}).get("gpu_irq_per_sec"),
            "waking_daemons_count": int(procs.get("flagged_count") or 0),
            "active_wakers_count": len(top_wakers),
            "top_waker": top_waker,
            "power_source": src,
            "projected_battery_hours": proj,
        }

    return {
        "schema_version": SCHEMA_VERSION,
        "timestamp_utc": report.get("timestamp_utc")
        or datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "kernel_release": sys_meta.get("kernel_release"),
        "label": report.get("label"),
        "commit": report.get("commit"),
        "workloads": wl_entries,
    }


def append_history_jsonl(path: Path, report: dict[str, Any]) -> dict[str, Any]:
    """Append one compact summary record as a single JSON line to path."""
    record = build_history_record(report)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a", encoding="utf-8") as fh:
        fh.write(json.dumps(record, separators=(",", ":")) + "\n")
    return record


def load_history_jsonl(path: Path) -> list[dict[str, Any]]:
    records: list[dict[str, Any]] = []
    for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw.strip()
        if not line:
            continue
        try:
            obj = json.loads(line)
        except json.JSONDecodeError as exc:
            raise ValueError(f"{path}:{lineno}: invalid JSONL record: {exc}") from exc
        if not isinstance(obj, dict):
            raise ValueError(f"{path}:{lineno}: expected JSON object")
        records.append(obj)
    return records


def analyze_history(
    records: list[dict[str, Any]],
    workload_filter: str | None = None,
) -> dict[str, Any]:
    """Compute per-workload chronological deltas vs baseline and vs previous run."""
    all_wls: list[str] = []
    seen: set[str] = set()
    for wl in STANDARD_WORKLOADS:
        if any(wl in (rec.get("workloads") or {}) for rec in records):
            all_wls.append(wl)
            seen.add(wl)
    for rec in records:
        for wl in sorted((rec.get("workloads") or {}).keys()):
            if wl not in seen:
                all_wls.append(wl)
                seen.add(wl)

    if workload_filter:
        selected = [w for w in all_wls if w == workload_filter]
    else:
        selected = all_wls

    series: dict[str, list[dict[str, Any]]] = {}
    for wl in selected:
        rows: list[dict[str, Any]] = []
        baseline_med: float | None = None
        prev_med: float | None = None
        for rec in records:
            wdata = (rec.get("workloads") or {}).get(wl)
            if not isinstance(wdata, dict):
                continue
            med = wdata.get("median_w")
            med_f = float(med) if isinstance(med, (int, float)) else None

            delta_base_w: float | None = None
            delta_base_pct: float | None = None
            delta_prev_w: float | None = None
            delta_prev_pct: float | None = None

            if med_f is not None:
                if baseline_med is None:
                    baseline_med = med_f
                else:
                    delta_base_w = round(med_f - baseline_med, 4)
                    if baseline_med > 0:
                        delta_base_pct = round(((med_f - baseline_med) / baseline_med) * 100.0, 2)
                if prev_med is not None:
                    delta_prev_w = round(med_f - prev_med, 4)
                    if prev_med > 0:
                        delta_prev_pct = round(((med_f - prev_med) / prev_med) * 100.0, 2)
                prev_med = med_f

            rows.append(
                {
                    "timestamp_utc": rec.get("timestamp_utc"),
                    "label": rec.get("label"),
                    "commit": rec.get("commit"),
                    "kernel_release": rec.get("kernel_release"),
                    "median_w": med_f,
                    "min_w": wdata.get("min_w"),
                    "delta_vs_baseline_w": delta_base_w,
                    "delta_vs_baseline_pct": delta_base_pct,
                    "delta_vs_prev_w": delta_prev_w,
                    "delta_vs_prev_pct": delta_prev_pct,
                    "gpu_irq_per_sec": wdata.get("gpu_irq_per_sec"),
                    "waking_daemons_count": wdata.get("waking_daemons_count", 0),
                    "top_waker": wdata.get("top_waker"),
                    "power_source": wdata.get("power_source"),
                }
            )
        series[wl] = rows

    return {
        "total_runs": len(records),
        "workload_filter": workload_filter,
        "workloads": series,
    }


def _fmt_delta_cell(delta_w: float | None, delta_pct: float | None, fallback: str) -> str:
    if delta_w is None:
        return fallback
    pct_str = f" ({_fmt_num(delta_pct, 1, signed=True, suffix='%')})" if delta_pct is not None else ""
    return f"{_fmt_num(delta_w, 3, signed=True, suffix=' W')}{pct_str}"


def render_history_markdown(analysis: dict[str, Any]) -> str:
    lines: list[str] = [
        "# Apple Silicon Power History",
        "",
        f"- **Recorded runs**: {analysis['total_runs']}",
    ]
    if analysis.get("workload_filter"):
        lines.append(f"- **Workload filter**: `{analysis['workload_filter']}`")

    workloads: dict[str, list[dict[str, Any]]] = analysis.get("workloads") or {}
    if not workloads:
        lines.append("")
        lines.append("No matching workload records found.")
        return "\n".join(lines) + "\n"

    for wl_name, rows in workloads.items():
        lines.append("")
        lines.append(f"## {wl_name}")
        lines.append("")
        lines.append(
            "| Timestamp (UTC) | Tag | Kernel | Median (W) | Min (W) | vs Baseline | vs Prev | GPU IRQ/s | Waking daemons |"
        )
        lines.append("| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |")
        for idx, row in enumerate(rows):
            tag_parts = [p for p in (row.get("label"), row.get("commit")) if p]
            tag = " / ".join(tag_parts) if tag_parts else "-"
            vs_base = (
                "baseline"
                if idx == 0
                else _fmt_delta_cell(row["delta_vs_baseline_w"], row["delta_vs_baseline_pct"], "-")
            )
            vs_prev = _fmt_delta_cell(row["delta_vs_prev_w"], row["delta_vs_prev_pct"], "-")
            wakes_cnt = row.get("waking_daemons_count", 0)
            wakes_cell = str(wakes_cnt)
            if row.get("top_waker") and wakes_cnt:
                wakes_cell = f"{wakes_cnt} ({row['top_waker']})"
            lines.append(
                f"| {row.get('timestamp_utc') or '-'} | {tag} | "
                f"`{row.get('kernel_release') or 'unknown'}` | "
                f"{_fmt_num(row.get('median_w'), 3)} | {_fmt_num(row.get('min_w'), 3)} | "
                f"{vs_base} | {vs_prev} | {_fmt_num(row.get('gpu_irq_per_sec'), 1)} | "
                f"{wakes_cell} |"
            )

    return "\n".join(lines) + "\n"


# ---------------------------------------------------------------------------
# Remote SSH runner (zero persistent files on target)
# ---------------------------------------------------------------------------


def build_ssh_command(
    ssh_target: str,
    remote_args: list[str],
    ssh_key: str | None = None,
    ssh_port: int | None = None,
    ssh_opts: list[str] | None = None,
) -> list[str]:
    ssh_cmd = [
        "ssh",
        "-T",
        "-o",
        "ServerAliveInterval=15",
        "-o",
        "ServerAliveCountMax=4",
    ]
    for opt in ssh_opts or []:
        ssh_cmd.extend(["-o", opt])
    if ssh_key:
        ssh_cmd.extend(["-i", ssh_key])
    if ssh_port is not None:
        ssh_cmd.extend(["-p", str(ssh_port)])
    remote_shell_cmd = "python3 -IB - " + " ".join(shlex.quote(arg) for arg in remote_args)
    ssh_cmd.extend([ssh_target, remote_shell_cmd])
    return ssh_cmd


def _build_remote_args_for_measure(args: argparse.Namespace) -> list[str]:
    remote: list[str] = ["measure", "--format", "json"]
    for wl in args.workload or []:
        remote.extend(["--workload", wl])
    if getattr(args, "profile", None):
        remote.extend(["--profile", args.profile])
    if args.settle is not None:
        remote.extend(["--settle", str(args.settle)])
    if args.duration is not None:
        remote.extend(["--duration", str(args.duration)])
    remote.extend(["--interval", str(args.interval)])
    if args.backlight is not None:
        remote.extend(["--backlight", str(args.backlight)])
    if args.kbd_backlight is not None:
        remote.extend(["--kbd-backlight", str(args.kbd_backlight)])
    if args.cmd:
        remote.extend(["--cmd", args.cmd])
    if getattr(args, "video_file", None) is not None:
        remote.extend(["--video-file", str(args.video_file)])
    if getattr(args, "scroll_hz", None) is not None:
        remote.extend(["--scroll-hz", str(args.scroll_hz)])
    if getattr(args, "browser_bin", None):
        remote.extend(["--browser-bin", args.browser_bin])
    remote.extend(["--max-idle-wakes-per-min", str(args.max_idle_wakes_per_min)])
    remote.extend(["--top-procs", str(args.top_procs)])
    remote.extend(["--zram-pages", str(args.zram_pages)])
    remote.extend(["--zram-max-mb", str(args.zram_max_mb)])
    if args.label:
        remote.extend(["--label", args.label])
    if args.commit:
        remote.extend(["--commit", args.commit])
    return remote


def _build_remote_args_for_idle_audit(args: argparse.Namespace) -> list[str]:
    remote: list[str] = [
        "idle-audit",
        "--format",
        "json",
        "--settle",
        str(args.settle),
        "--duration",
        str(args.duration),
        "--interval",
        str(args.interval),
        "--max-idle-wakes-per-min",
        str(args.max_idle_wakes_per_min),
        "--top-procs",
        str(args.top_procs),
    ]
    if args.label:
        remote.extend(["--label", args.label])
    if args.commit:
        remote.extend(["--commit", args.commit])
    return remote


def run_remote_via_ssh(
    ssh_target: str,
    remote_args: list[str],
    *,
    ssh_key: str | None = None,
    ssh_port: int | None = None,
    ssh_opts: list[str] | None = None,
    script_source: str | None = None,
    runner: Callable[..., subprocess.CompletedProcess[str]] = subprocess.run,
) -> tuple[int, dict[str, Any] | None, str]:
    """Stream this script to `ssh ... python3 -IB - <remote_args>` and parse JSON stdout."""
    source = script_source if script_source is not None else Path(__file__).read_text(encoding="utf-8")
    ssh_cmd = build_ssh_command(
        ssh_target,
        remote_args,
        ssh_key=ssh_key,
        ssh_port=ssh_port,
        ssh_opts=ssh_opts,
    )
    proc = runner(ssh_cmd, input=source, text=True, capture_output=True)
    if proc.returncode != 0:
        return proc.returncode, None, proc.stderr
    try:
        payload = json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        return 1, None, f"failed to parse JSON from remote target: {exc}\n{proc.stderr}"
    return 0, payload, proc.stderr


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------


def parse_workloads_arg(raw_items: list[str] | None) -> list[str]:
    if not raw_items:
        return ["static-idle"]
    workloads: list[str] = []
    for item in raw_items:
        for part in item.split(","):
            name = part.strip()
            if not name:
                continue
            if name == "all":
                for std in STANDARD_WORKLOADS:
                    if std not in workloads:
                        workloads.append(std)
                continue
            if name not in STANDARD_WORKLOADS:
                raise argparse.ArgumentTypeError(
                    f"unknown workload '{name}'; valid choices: {', '.join(STANDARD_WORKLOADS)}"
                )
            if name not in workloads:
                workloads.append(name)
    return workloads or ["static-idle"]


def _add_ssh_arguments(parser: argparse.ArgumentParser, suppress_default: bool = False) -> None:
    kw: dict[str, Any] = {"default": argparse.SUPPRESS} if suppress_default else {}
    parser.add_argument(
        "--ssh",
        dest="ssh",
        metavar="USER@HOST",
        help="Execute remotely over SSH via `python3 -IB -` without installing files on target.",
        **kw,
    )
    parser.add_argument(
        "--ssh-key",
        dest="ssh_key",
        metavar="PATH",
        help="Optional SSH private key path when using --ssh.",
        **kw,
    )
    parser.add_argument(
        "--ssh-port",
        dest="ssh_port",
        type=int,
        metavar="PORT",
        help="Optional SSH port when using --ssh.",
        **kw,
    )
    parser.add_argument(
        "--ssh-opt",
        dest="ssh_opt",
        action="append",
        metavar="KEY=VAL",
        help="Optional repeatable ssh -o option (e.g. StrictHostKeyChecking=no for ephemeral lab targets).",
        **kw,
    )


def _add_root_override_arguments(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--sys-root", type=Path, default=Path("/sys"), help=argparse.SUPPRESS)
    parser.add_argument("--proc-root", type=Path, default=Path("/proc"), help=argparse.SUPPRESS)
    parser.add_argument("--dev-root", type=Path, default=Path("/dev"), help=argparse.SUPPRESS)


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="power-bench.py",
        description="Deterministic Apple Silicon power, battery, and idle-wakeup harness.",
    )
    _add_ssh_arguments(parser, suppress_default=False)
    subparsers = parser.add_subparsers(dest="subcommand", required=True)

    # measure
    p_measure = subparsers.add_parser(
        "measure",
        help="Run standardized workloads and collect full power/IRQ/wakeup telemetry.",
    )
    _add_ssh_arguments(p_measure, suppress_default=True)
    _add_root_override_arguments(p_measure)
    p_measure.add_argument(
        "--workload",
        action="append",
        help=(
            "Workload to run (repeatable or comma-separated; 'all' runs every workload). "
            f"Choices: {', '.join(STANDARD_WORKLOADS)}. Default: static-idle."
        ),
    )
    p_measure.add_argument(
        "--profile",
        choices=tuple(MEASUREMENT_PROFILES.keys()),
        default=None,
        help=(
            "Measurement duration preset: quick (15s/3s settle), standard (60s/5s settle), "
            "steady (300s/10s settle). Explicit --duration/--settle override preset values."
        ),
    )
    p_measure.add_argument(
        "--settle",
        type=float,
        default=None,
        help=f"Settle seconds before sampling (overrides --profile; default {DEFAULT_SETTLE_S}s).",
    )
    p_measure.add_argument(
        "--duration",
        type=float,
        default=None,
        help=f"Sampling duration in seconds (overrides --profile; default {DEFAULT_DURATION_S}s).",
    )
    p_measure.add_argument("--interval", type=float, default=DEFAULT_INTERVAL_S)
    p_measure.add_argument("--backlight", type=int, default=None)
    p_measure.add_argument("--kbd-backlight", type=int, default=None)
    p_measure.add_argument("--cmd", type=str, default=None)
    p_measure.add_argument(
        "--video-file",
        type=Path,
        default=None,
        metavar="PATH",
        help="Optional local MP4/video file for built-in windowed-video and browser-video drivers.",
    )
    p_measure.add_argument(
        "--scroll-hz",
        type=float,
        default=DEFAULT_SCROLL_HZ,
        help=f"Scroll rate in Hz for the built-in scroll driver (default {DEFAULT_SCROLL_HZ:g}, supports 120).",
    )
    p_measure.add_argument(
        "--browser-bin",
        type=str,
        default=None,
        metavar="BIN",
        help="Optional browser binary name or path for the built-in browser-video driver.",
    )
    p_measure.add_argument(
        "--max-idle-wakes-per-min", type=float, default=DEFAULT_MAX_IDLE_WAKES_PER_MIN
    )
    p_measure.add_argument("--top-procs", type=int, default=DEFAULT_TOP_PROCS)
    p_measure.add_argument("--zram-pages", type=int, default=DEFAULT_ZRAM_PAGES_PER_PATTERN)
    p_measure.add_argument("--zram-max-mb", type=int, default=DEFAULT_ZRAM_MAX_MB)
    p_measure.add_argument("--label", type=str, default=None)
    p_measure.add_argument("--commit", type=str, default=None)
    p_measure.add_argument("--out", type=Path, default=None)
    p_measure.add_argument(
        "--append-history",
        type=Path,
        default=None,
        metavar="PATH.jsonl",
        help="Append one compact JSONL summary record for longitudinal load-creep tracking.",
    )
    p_measure.add_argument("--format", choices=("markdown", "json"), default="markdown")

    # compare
    p_compare = subparsers.add_parser(
        "compare",
        help="Compare two JSON measurement artifacts and detect power/idle regressions.",
    )
    p_compare.add_argument("before", type=Path)
    p_compare.add_argument("after", type=Path)
    p_compare.add_argument("--format", choices=("markdown", "json"), default="markdown")
    p_compare.add_argument(
        "--fail-on-regression-pct",
        type=float,
        default=None,
        help="Exit non-zero if any common workload median power regressed beyond PCT%%.",
    )
    p_compare.add_argument(
        "--max-idle-wakes-per-min",
        type=float,
        default=None,
        help="Exit non-zero if any non-allowlisted daemon exceeds N wakes/min at idle.",
    )
    p_compare.add_argument(
        "--max-gpu-irq-per-sec",
        type=float,
        default=None,
        help="Exit non-zero if idle GPU IRQ/s exceeds N in static-idle/dpms-off/idle-audit.",
    )
    p_compare.add_argument(
        "--allow-daemon",
        action="append",
        default=None,
        metavar="NAME",
        help="Repeatable daemon comm or unit name exempt from --max-idle-wakes-per-min.",
    )
    p_compare.add_argument(
        "--fail-on-brightness-mismatch",
        action="store_true",
        help=(
            f"Exit non-zero if any screen-on workload differs in backlight_pct by more than "
            f"{BRIGHTNESS_MISMATCH_TOLERANCE_PCT:.1f}%% between before and after."
        ),
    )

    # idle-audit
    p_audit = subparsers.add_parser(
        "idle-audit",
        help="Run a dedicated 30 s idle daemon wakeup audit.",
    )
    _add_ssh_arguments(p_audit, suppress_default=True)
    _add_root_override_arguments(p_audit)
    p_audit.add_argument("--settle", type=float, default=DEFAULT_SETTLE_S)
    p_audit.add_argument("--duration", type=float, default=DEFAULT_IDLE_AUDIT_DURATION_S)
    p_audit.add_argument("--interval", type=float, default=DEFAULT_INTERVAL_S)
    p_audit.add_argument(
        "--max-idle-wakes-per-min", type=float, default=DEFAULT_MAX_IDLE_WAKES_PER_MIN
    )
    p_audit.add_argument("--top-procs", type=int, default=DEFAULT_TOP_PROCS)
    p_audit.add_argument("--label", type=str, default=None)
    p_audit.add_argument("--commit", type=str, default=None)
    p_audit.add_argument("--out", type=Path, default=None)
    p_audit.add_argument(
        "--append-history",
        type=Path,
        default=None,
        metavar="PATH.jsonl",
        help="Append one compact JSONL summary record for longitudinal load-creep tracking.",
    )
    p_audit.add_argument("--format", choices=("markdown", "json"), default="markdown")
    p_audit.add_argument(
        "--fail-on-flagged",
        action="store_true",
        help="Exit non-zero if any process exceeds --max-idle-wakes-per-min.",
    )

    # history
    p_history = subparsers.add_parser(
        "history",
        help="Render a chronological JSONL history table showing baseline and step deltas.",
    )
    p_history.add_argument("history_file", type=Path)
    p_history.add_argument(
        "--workload",
        type=str,
        default=None,
        help="Optional workload name to filter the chronological table.",
    )
    p_history.add_argument("--format", choices=("markdown", "json"), default="markdown")

    return parser


def _write_json_out(path: Path, payload: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, indent=2, sort_keys=False) + "\n", encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)

    if args.subcommand == "compare":
        try:
            before_data = json.loads(args.before.read_text(encoding="utf-8"))
            after_data = json.loads(args.after.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            sys.stderr.write(f"error reading comparison inputs: {exc}\n")
            return 2

        comp = compare_reports(
            before_data,
            after_data,
            fail_on_regression_pct=args.fail_on_regression_pct,
            max_idle_wakes_per_min=args.max_idle_wakes_per_min,
            max_gpu_irq_per_sec=args.max_gpu_irq_per_sec,
            allow_daemons=parse_allow_daemons_arg(args.allow_daemon),
            fail_on_brightness_mismatch=args.fail_on_brightness_mismatch,
        )
        if args.format == "json":
            sys.stdout.write(json.dumps(comp, indent=2) + "\n")
        else:
            sys.stdout.write(render_compare_markdown(comp))
        return 0 if comp["passed"] else 1

    if args.subcommand == "history":
        try:
            records = load_history_jsonl(args.history_file)
        except (OSError, ValueError) as exc:
            sys.stderr.write(f"error reading history file: {exc}\n")
            return 2
        analysis = analyze_history(records, workload_filter=args.workload)
        if args.format == "json":
            sys.stdout.write(json.dumps(analysis, indent=2) + "\n")
        else:
            sys.stdout.write(render_history_markdown(analysis))
        return 0

    if args.subcommand == "measure":
        try:
            workloads = parse_workloads_arg(args.workload)
        except argparse.ArgumentTypeError as exc:
            parser.error(str(exc))
        if args.scroll_hz <= 0:
            parser.error("--scroll-hz must be positive")

        if getattr(args, "ssh", None):
            remote_args = _build_remote_args_for_measure(args)
            rc, report, err = run_remote_via_ssh(
                args.ssh,
                remote_args,
                ssh_key=getattr(args, "ssh_key", None),
                ssh_port=getattr(args, "ssh_port", None),
                ssh_opts=getattr(args, "ssh_opt", None),
            )
            if err:
                sys.stderr.write(err)
            if rc != 0 or report is None:
                return rc or 1
        else:
            is_real_root = args.sys_root == Path("/sys") and args.proc_root == Path("/proc")
            paths = SystemPaths(
                sys_root=args.sys_root,
                proc_root=args.proc_root,
                dev_root=args.dev_root,
                allow_systemctl=is_real_root,
            )
            report = run_measure(
                paths,
                workloads=workloads,
                profile=args.profile,
                settle_s=args.settle,
                duration_s=args.duration,
                interval_s=args.interval,
                backlight_raw=args.backlight,
                kbd_backlight_raw=args.kbd_backlight,
                cmd=args.cmd,
                video_file=args.video_file,
                scroll_hz=args.scroll_hz,
                browser_bin=args.browser_bin,
                max_idle_wakes_per_min=args.max_idle_wakes_per_min,
                top_procs=args.top_procs,
                zram_pages=args.zram_pages,
                zram_max_mb=args.zram_max_mb,
                label=args.label,
                commit=args.commit,
            )

        if args.out is not None:
            _write_json_out(args.out, report)
        if args.append_history is not None:
            append_history_jsonl(args.append_history, report)
        if args.format == "json":
            sys.stdout.write(json.dumps(report, indent=2) + "\n")
        else:
            sys.stdout.write(render_measure_markdown(report))
        return 0

    if args.subcommand == "idle-audit":
        if getattr(args, "ssh", None):
            remote_args = _build_remote_args_for_idle_audit(args)
            rc, report, err = run_remote_via_ssh(
                args.ssh,
                remote_args,
                ssh_key=getattr(args, "ssh_key", None),
                ssh_port=getattr(args, "ssh_port", None),
                ssh_opts=getattr(args, "ssh_opt", None),
            )
            if err:
                sys.stderr.write(err)
            if rc != 0 or report is None:
                return rc or 1
        else:
            is_real_root = args.sys_root == Path("/sys") and args.proc_root == Path("/proc")
            paths = SystemPaths(
                sys_root=args.sys_root,
                proc_root=args.proc_root,
                dev_root=args.dev_root,
                allow_systemctl=is_real_root,
            )
            report = run_measure(
                paths,
                workloads=["idle-audit"],
                settle_s=args.settle,
                duration_s=args.duration,
                interval_s=args.interval,
                max_idle_wakes_per_min=args.max_idle_wakes_per_min,
                top_procs=args.top_procs,
                label=args.label,
                commit=args.commit,
            )

        if args.out is not None:
            _write_json_out(args.out, report)
        if args.append_history is not None:
            append_history_jsonl(args.append_history, report)
        if args.format == "json":
            sys.stdout.write(json.dumps(report, indent=2) + "\n")
        else:
            sys.stdout.write(render_idle_audit_markdown(report))

        if args.fail_on_flagged:
            wl = (report.get("workloads") or {}).get("idle-audit") or {}
            if not (wl.get("processes") or {}).get("idle_audit_passed", True):
                return 1
        return 0

    return 2


if __name__ == "__main__":
    raise SystemExit(main())
