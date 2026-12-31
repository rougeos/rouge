#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 The Rouge Authors
"""Offline unit tests for power-bench.py using purely synthetic sysfs/proc fixtures."""

from __future__ import annotations

import importlib.util
import json
import os
import socket
import stat
import struct
import subprocess
import sys
import tempfile
import time
import unittest
import urllib.request
from pathlib import Path
from typing import Any

HIL_DIR = Path(__file__).resolve().parent
SCRIPT_PATH = HIL_DIR / "power-bench.py"

SPEC = importlib.util.spec_from_file_location("power_bench", SCRIPT_PATH)
assert SPEC and SPEC.loader
pb = importlib.util.module_from_spec(SPEC)
sys.modules["power_bench"] = pb
SPEC.loader.exec_module(pb)


def _write(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def _make_proc_stat(pid: int, comm: str, utime: int, stime: int, starttime: int) -> str:
    # Fields: 1=pid 2=(comm) 3=state ... 14=utime 15=stime ... 22=starttime
    fields = ["S"] + ["0"] * 10 + [str(utime), str(stime)] + ["0"] * 6 + [str(starttime), "0"]
    return f"{pid} ({comm}) " + " ".join(fields) + "\n"


def _make_proc_status(vol: int, nonvol: int) -> str:
    return (
        "Name:\tsynthetic\n"
        f"voluntary_ctxt_switches:\t{vol}\n"
        f"nonvoluntary_ctxt_switches:\t{nonvol}\n"
    )


def create_synthetic_root(base: Path) -> pb.SystemPaths:
    """Create a complete synthetic /sys, /proc, /dev tree with deterministic values."""
    sys_root = base / "sys"
    proc_root = base / "proc"
    dev_root = base / "dev"
    dev_root.mkdir(parents=True, exist_ok=True)

    # Kernel metadata
    _write(proc_root / "sys/kernel/osrelease", "6.12.0-synthetic\n")
    _write(proc_root / "sys/kernel/tainted", "0\n")
    dt_compat = sys_root / "firmware/devicetree/base/compatible"
    dt_compat.parent.mkdir(parents=True, exist_ok=True)
    dt_compat.write_bytes(b"synthetic,laptop\x00synthetic,arm64\x00")

    # Battery + AC
    bat = sys_root / "class/power_supply/macsmc-battery"
    _write(bat / "type", "Battery\n")
    _write(bat / "status", "Discharging\n")
    _write(bat / "capacity", "80\n")
    _write(bat / "power_now", "-5000000\n")
    _write(bat / "voltage_now", "12000000\n")
    _write(bat / "current_now", "-416666\n")
    _write(bat / "energy_full", "50000000\n")
    _write(bat / "energy_full_design", "55000000\n")

    ac = sys_root / "class/power_supply/macsmc-ac"
    _write(ac / "type", "Mains\n")
    _write(ac / "online", "0\n")

    # macsmc hwmon + unrelated hwmon (must be ignored)
    hw0 = sys_root / "class/hwmon/hwmon0"
    _write(hw0 / "name", "nvme_temp\n")
    _write(hw0 / "power1_label", "Unrelated Rail\n")
    _write(hw0 / "power1_input", "99000000\n")

    hw1 = sys_root / "class/hwmon/hwmon1"
    _write(hw1 / "name", "macsmc_hwmon\n")
    _write(hw1 / "power1_label", "Total System Power\n")
    _write(hw1 / "power1_input", "5000000\n")
    _write(hw1 / "power2_label", "SoC Power\n")
    _write(hw1 / "power2_input", "1500000\n")
    _write(hw1 / "temp1_label", "SoC Die\n")
    _write(hw1 / "temp1_input", "41500\n")
    _write(hw1 / "temp2_label", "Battery Skin\n")
    _write(hw1 / "temp2_input", "31000\n")

    # Display, backlight, kbd backlight, zswap
    _write(sys_root / "class/graphics/fb0/blank", "0\n")
    _write(sys_root / "class/backlight/apple-panel-bl/brightness", "250\n")
    _write(sys_root / "class/backlight/apple-panel-bl/actual_brightness", "250\n")
    _write(sys_root / "class/backlight/apple-panel-bl/max_brightness", "500\n")
    _write(sys_root / "class/leds/kbd_backlight/brightness", "64\n")
    _write(sys_root / "class/leds/kbd_backlight/max_brightness", "255\n")
    _write(sys_root / "class/drm/card0-eDP-1/status", "connected\n")
    _write(sys_root / "class/drm/card0-eDP-1/enabled", "enabled\n")
    _write(sys_root / "class/drm/card0-eDP-1/dpms", "On\n")
    _write(sys_root / "class/drm/card0-eDP-1/modes", "2560x1600\n1920x1200\n")
    _write(sys_root / "module/zswap/parameters/enabled", "Y\n")
    _write(sys_root / "module/zswap/parameters/compressor", "zstd\n")
    _write(sys_root / "module/zswap/parameters/zpool", "zsmalloc\n")
    _write(sys_root / "module/zswap/parameters/max_pool_percent", "20\n")

    # CPU policies + cpuidle
    p0 = sys_root / "devices/system/cpu/cpufreq/policy0"
    _write(p0 / "related_cpus", "0 1\n")
    _write(p0 / "scaling_governor", "schedutil\n")
    _write(p0 / "scaling_cur_freq", "600000\n")
    _write(p0 / "cpuinfo_min_freq", "600000\n")
    _write(p0 / "cpuinfo_max_freq", "2064000\n")
    _write(p0 / "stats/time_in_state", "600000 1000\n2064000 100\n")

    p1 = sys_root / "devices/system/cpu/cpufreq/policy2"
    _write(p1 / "related_cpus", "2-3\n")
    _write(p1 / "scaling_governor", "schedutil\n")
    _write(p1 / "scaling_cur_freq", "700000\n")
    _write(p1 / "cpuinfo_min_freq", "700000\n")
    _write(p1 / "cpuinfo_max_freq", "3204000\n")
    _write(p1 / "stats/time_in_state", "700000 800\n3204000 50\n")

    for cpu_id in range(4):
        cdir = sys_root / f"devices/system/cpu/cpu{cpu_id}/cpuidle"
        _write(cdir / "state0/name", "WFI\n")
        _write(cdir / "state0/time", "100000\n")
        _write(cdir / "state0/usage", "10\n")
        _write(cdir / "state1/name", "deep-idle\n")
        _write(cdir / "state1/time", "5000000\n")
        _write(cdir / "state1/usage", "50\n")

    # /proc/interrupts
    _write(
        proc_root / "interrupts",
        "           CPU0       CPU1       CPU2       CPU3\n"
        " 42:        100          0          0          0  AIC  aurora-gpu\n"
        " 43:        200        100          0          0  AIC  apple-dcp\n"
        " 44:         50         50          0          0  AIC  apple-mbox-smc\n"
        " 45:         10          0          0          0  AIC  apple-avd\n"
        " 46:       5000       5000          0          0  AIC  nvme0q1\n",
    )

    # /proc/<pid>
    _write(proc_root / "101/stat", _make_proc_stat(101, "quiet-daemon", 10, 5, 1000))
    _write(proc_root / "101/status", _make_proc_status(100, 10))
    _write(proc_root / "101/cgroup", "0::/system.slice/quiet-daemon.service\n")

    return pb.SystemPaths(
        sys_root=sys_root,
        proc_root=proc_root,
        dev_root=dev_root,
        page_size=16384,
        clk_tck=100,
        exclude_pids=frozenset({99999}),
        allow_systemctl=False,
    )


def _run_cli(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, "-IB", str(SCRIPT_PATH), *args],
        text=True,
        capture_output=True,
    )


class TestHwmonAndBattery(unittest.TestCase):
    def test_hwmon_auto_discovery_and_summary_stats(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            p_sys = paths.sys_root / "class/hwmon/hwmon1/power1_input"
            p_soc = paths.sys_root / "class/hwmon/hwmon1/power2_input"
            t_soc = paths.sys_root / "class/hwmon/hwmon1/temp1_input"

            samples_sys_uw = [4_000_000, 5_000_000, 6_000_000, 8_000_000, 10_000_000]
            samples_soc_uw = [1_000_000, 1_500_000, 2_000_000, 2_500_000, 3_000_000]
            samples_temp_mc = [40_000, 41_000, 42_500, 44_000, 43_000]

            snaps = []
            for s_sys, s_soc, s_tmp in zip(samples_sys_uw, samples_soc_uw, samples_temp_mc):
                _write(p_sys, f"{s_sys}\n")
                _write(p_soc, f"{s_soc}\n")
                _write(t_soc, f"{s_tmp}\n")
                snaps.append(pb.read_hwmon_snapshot(paths))

            summary = pb.summarize_hwmon(snaps)
            self.assertEqual(summary["devices"], ["macsmc_hwmon"])
            self.assertNotIn("Unrelated Rail", summary["power_rails_w"])
            total = summary["power_rails_w"]["Total System Power"]
            self.assertEqual(total["count"], 5)
            self.assertAlmostEqual(total["median"], 6.0, places=4)
            self.assertAlmostEqual(total["mean"], 6.6, places=4)
            self.assertAlmostEqual(total["min"], 4.0, places=4)
            self.assertAlmostEqual(total["max"], 10.0, places=4)
            # Linear interpolation p95 on [4, 5, 6, 8, 10]: pos=3.8 -> 8*0.2 + 10*0.8 = 9.6
            self.assertAlmostEqual(total["p95"], 9.6, places=4)
            self.assertAlmostEqual(summary["temp_summary_c"]["max_soc_temp_c"], 44.0, places=2)

            rail_name, rail_stats = pb.select_headline_power(summary, None)
            self.assertEqual(rail_name, "Total System Power")
            assert rail_stats is not None
            self.assertAlmostEqual(rail_stats["median"], 6.0, places=4)

    def test_battery_wh_and_projected_hours_battery_and_ac(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            # Battery discharging: 50 Wh / 5.0 W = 10.0 h
            snap_bat = pb.read_battery_snapshot(paths)
            assert snap_bat is not None
            self.assertEqual(snap_bat["power_source"], "battery")
            self.assertAlmostEqual(snap_bat["energy_full_wh"], 50.0, places=4)
            summary_bat = pb.summarize_battery([snap_bat], headline_mean_w=5.0)
            assert summary_bat is not None
            self.assertEqual(summary_bat["power_source"], "battery")
            self.assertAlmostEqual(summary_bat["projected_battery_hours"], 10.0, places=2)

            # Switch to AC and test charge_full * voltage fallback when energy_full is absent
            bat = paths.sys_root / "class/power_supply/macsmc-battery"
            (bat / "energy_full").unlink()
            _write(bat / "status", "Charging\n")
            _write(bat / "charge_full", "4500000\n")  # 4.5 Ah
            _write(bat / "voltage_min_design", "11400000\n")  # 11.4 V -> 51.3 Wh
            _write(paths.sys_root / "class/power_supply/macsmc-ac/online", "1\n")

            snap_ac = pb.read_battery_snapshot(paths)
            assert snap_ac is not None
            self.assertEqual(snap_ac["power_source"], "ac")
            self.assertAlmostEqual(snap_ac["energy_full_wh"], 51.3, places=2)
            summary_ac = pb.summarize_battery([snap_ac], headline_mean_w=3.0)
            assert summary_ac is not None
            self.assertEqual(summary_ac["power_source"], "ac")
            self.assertAlmostEqual(summary_ac["projected_battery_hours"], 17.1, places=2)


class TestInterruptsProcessesAndCpu(unittest.TestCase):
    def test_irq_rate_calculation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            s0 = pb.read_interrupts_snapshot(paths)
            _write(
                paths.proc_root / "interrupts",
                "           CPU0       CPU1       CPU2       CPU3\n"
                " 42:        150         50          0          0  AIC  aurora-gpu\n"
                " 43:        500        400          0          0  AIC  apple-dcp\n"
                " 44:         60         60          0          0  AIC  apple-mbox-smc\n"
                " 45:         40          0          0          0  AIC  apple-avd\n"
                " 46:       9000       9000          0          0  AIC  nvme0q1\n",
            )
            s1 = pb.read_interrupts_snapshot(paths)
            diff = pb.diff_interrupts(s0, s1, elapsed_s=10.0)
            self.assertAlmostEqual(diff["gpu_irq_per_sec"], 10.0, places=3)
            self.assertAlmostEqual(diff["dcp_irq_per_sec"], 60.0, places=3)
            self.assertAlmostEqual(diff["mailbox_irq_per_sec"], 2.0, places=3)
            self.assertAlmostEqual(diff["avd_irq_per_sec"], 3.0, places=3)
            self.assertAlmostEqual(diff["matched_total_irq_per_sec"], 75.0, places=3)
            # nvme0q1 must not be included
            self.assertTrue(all("nvme" not in line["description"] for line in diff["lines"]))

    def test_process_wakeup_diff_vanished_pids_and_cgroup_extraction(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            # Add noisy daemon with spaces/parens in comm, a transient PID, and self PID
            _write(paths.proc_root / "202/stat", _make_proc_stat(202, "noisy (bg) d", 50, 10, 2000))
            _write(paths.proc_root / "202/status", _make_proc_status(1000, 100))
            _write(
                paths.proc_root / "202/cgroup",
                "0::/user.slice/user-1000.slice/user@1000.service/app.slice/noisy-bg.service\n",
            )
            _write(paths.proc_root / "303/stat", _make_proc_stat(303, "short-lived", 1, 0, 3000))
            _write(paths.proc_root / "303/status", _make_proc_status(5, 0))
            _write(paths.proc_root / "303/cgroup", "0::/system.slice/transient.scope\n")
            _write(paths.proc_root / "99999/stat", _make_proc_stat(99999, "self-sampler", 1, 0, 4000))
            _write(paths.proc_root / "99999/status", _make_proc_status(500, 0))

            s0 = pb.read_processes_snapshot(paths)
            self.assertNotIn(99999, s0)

            # Advance noisy daemon (+30 vol, +5 nonvol, +25 ticks = 250ms over 30s -> 70/min, 500ms/min)
            _write(paths.proc_root / "202/stat", _make_proc_stat(202, "noisy (bg) d", 70, 15, 2000))
            _write(paths.proc_root / "202/status", _make_proc_status(1030, 105))
            # Advance quiet daemon (+1 vol over 30s -> 2/min <= 5/min)
            _write(paths.proc_root / "101/status", _make_proc_status(101, 10))
            # Remove transient PID 303 and spawn new PID 404
            for child in (paths.proc_root / "303").iterdir():
                child.unlink()
            (paths.proc_root / "303").rmdir()
            _write(paths.proc_root / "404/stat", _make_proc_stat(404, "new-worker", 2, 0, 5000))
            _write(paths.proc_root / "404/status", _make_proc_status(3, 1))
            _write(paths.proc_root / "404/cgroup", "0::/system.slice/worker.service\n")

            s1 = pb.read_processes_snapshot(paths)
            diff = pb.diff_processes(s0, s1, elapsed_s=30.0, max_idle_wakes_per_min=5.0, clk_tck=100)

            self.assertEqual(diff["vanished_pids"], 1)
            self.assertEqual(diff["new_pids"], 1)
            self.assertFalse(diff["idle_audit_passed"])
            self.assertEqual(diff["flagged_count"], 1)
            top = diff["top_wakers"][0]
            self.assertEqual(top["pid"], 202)
            self.assertEqual(top["comm"], "noisy (bg) d")
            self.assertEqual(top["unit"], "noisy-bg.service")
            self.assertEqual(top["voluntary"], 30)
            self.assertEqual(top["nonvoluntary"], 5)
            self.assertAlmostEqual(top["wakes_per_min"], 70.0, places=2)
            self.assertAlmostEqual(top["cpu_ms_per_min"], 500.0, places=2)

            # Ensure quiet daemon is present and not flagged
            quiet = [r for r in diff["top_wakers"] if r["pid"] == 101][0]
            self.assertFalse(quiet["flagged"])
            self.assertEqual(quiet["unit"], "quiet-daemon.service")

    def test_cpu_freq_and_cpuidle_residency(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            c0 = pb.read_cpu_snapshot(paths)
            _write(
                paths.sys_root / "devices/system/cpu/cpufreq/policy0/stats/time_in_state",
                "600000 1900\n2064000 200\n",
            )
            for cpu_id in (0, 1):
                _write(
                    paths.sys_root / f"devices/system/cpu/cpu{cpu_id}/cpuidle/state1/time",
                    "13000000\n",
                )
                _write(
                    paths.sys_root / f"devices/system/cpu/cpu{cpu_id}/cpuidle/state1/usage",
                    "70\n",
                )
            c1 = pb.read_cpu_snapshot(paths)
            diff = pb.diff_cpu(c0, c1, elapsed_s=10.0)
            p0 = diff["policies"][0]
            p1 = diff["policies"][1]
            self.assertEqual(p0["cluster_hint"], "E-cluster")
            self.assertEqual(p1["cluster_hint"], "P-cluster")
            self.assertAlmostEqual(p0["time_in_state_pct"]["600.0MHz"], 90.0, places=2)
            self.assertAlmostEqual(p0["time_in_state_pct"]["2064.0MHz"], 10.0, places=2)
            # 2 CPUs * 8s deep-idle / (10s * 2 CPUs) = 80%
            self.assertAlmostEqual(p0["cpuidle"]["deep-idle"]["residency_pct"], 80.0, places=2)
            self.assertEqual(p0["cpuidle"]["deep-idle"]["entries"], 40)


class TestGuardsAndCleanup(unittest.TestCase):
    def test_dpms_off_and_backlights_restored_on_exception(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            blank_file = paths.sys_root / "class/graphics/fb0/blank"
            bl_file = paths.sys_root / "class/backlight/apple-panel-bl/brightness"
            kbd_file = paths.sys_root / "class/leds/kbd_backlight/brightness"
            observed_during_sample: dict[str, str] = {}

            def _explode_on_first_sample(idx: int) -> None:
                observed_during_sample["blank"] = blank_file.read_text(encoding="utf-8").strip()
                observed_during_sample["bl"] = bl_file.read_text(encoding="utf-8").strip()
                observed_during_sample["kbd"] = kbd_file.read_text(encoding="utf-8").strip()
                raise RuntimeError("injected mid-sample failure")

            with self.assertRaises(RuntimeError):
                pb.run_measure(
                    paths,
                    workloads=["dpms-off"],
                    settle_s=0.0,
                    duration_s=1.0,
                    interval_s=0.1,
                    backlight_raw=120,
                    kbd_backlight_raw=0,
                    sleep_fn=lambda _: None,
                    on_sample_hook=_explode_on_first_sample,
                )

            # During sampling, overrides were active.
            self.assertEqual(observed_during_sample, {"blank": "4", "bl": "120", "kbd": "0"})
            # After exception, all three hardware knobs MUST be restored.
            self.assertEqual(blank_file.read_text(encoding="utf-8").strip(), "0")
            self.assertEqual(bl_file.read_text(encoding="utf-8").strip(), "250")
            self.assertEqual(kbd_file.read_text(encoding="utf-8").strip(), "64")

    def test_external_command_guard_terminates_process_on_exception(self) -> None:
        pid_holder: list[int] = []
        with self.assertRaises(RuntimeError):
            with pb.external_command_guard("sleep 60") as proc:
                assert proc is not None
                pid_holder.append(proc.pid)
                self.assertIsNone(proc.poll())
                raise RuntimeError("abort workload")
        # Process must no longer exist.
        with self.assertRaises(ProcessLookupError):
            os.kill(pid_holder[0], 0)


class TestWkdmZram(unittest.TestCase):
    def test_graceful_unsupported_when_wkdm_absent_and_releases_zram(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            _write(paths.sys_root / "class/zram-control/hot_add", "2\n")
            hot_remove = _write(paths.sys_root / "class/zram-control/hot_remove", "")
            zdir = paths.sys_root / "block/zram2"
            _write(zdir / "comp_algorithm", "[zstd] lzo-rle lz4\n")
            reset_f = _write(zdir / "reset", "0\n")

            res = pb.run_wkdm_zram_workload(paths, pages_per_pattern=4)
            wz = res["wkdm_zram"]
            self.assertEqual(wz["status"], "unsupported")
            self.assertFalse(wz["wkdm_available"])
            self.assertEqual(wz["available_algorithms"], ["zstd", "lzo-rle", "lz4"])
            self.assertEqual(reset_f.read_text(encoding="utf-8").strip(), "1")
            self.assertEqual(hot_remove.read_text(encoding="utf-8").strip(), "2")

    def test_wkdm_zram_full_synthetic_benchmark_and_cleanup(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            _write(paths.sys_root / "class/zram-control/hot_add", "3\n")
            hot_remove = _write(paths.sys_root / "class/zram-control/hot_remove", "")
            zdir = paths.sys_root / "block/zram3"
            _write(zdir / "comp_algorithm", "[lzo-rle] lz4 zstd wkdm\n")
            reset_f = _write(zdir / "reset", "0\n")
            _write(zdir / "disksize", "0\n")
            # orig=65536, compr=16384, mem_used=20480, limit=0, max=20480, same=2, compact=0, huge=1
            _write(zdir / "mm_stat", "65536 16384 20480 0 20480 2 0 1 1\n")
            dev_file = paths.dev_root / "zram3"
            dev_file.write_bytes(b"\x00" * (4 * 16384))

            res = pb.run_wkdm_zram_workload(paths, pages_per_pattern=4, interval_s=0.05)
            wz = res["wkdm_zram"]
            self.assertEqual(wz["status"], "ok")
            self.assertTrue(wz["wkdm_available"])
            self.assertEqual(set(wz["benchmarks"].keys()), {"wkdm", "zstd", "lz4"})
            wkdm_heap = wz["benchmarks"]["wkdm"]["heap_structs"]
            self.assertEqual(wkdm_heap["pages"], 4)
            self.assertGreater(wkdm_heap["pages_per_sec"], 0.0)
            self.assertGreater(wkdm_heap["read_pages_per_sec"], 0.0)
            self.assertTrue(wkdm_heap["readback_sha256_ok"])
            wkdm_text = wz["benchmarks"]["wkdm"]["text_code"]
            self.assertEqual(wkdm_text["pages"], 4)
            self.assertGreater(wkdm_text["pages_per_sec"], 0.0)
            self.assertTrue(wkdm_text["readback_sha256_ok"])
            self.assertAlmostEqual(wkdm_text["compression_ratio"], 4.0, places=3)
            self.assertEqual(wkdm_text["same_pages"], 2)
            self.assertIsNotNone(wkdm_text["smc_power_w"])

            incomp = wz["benchmarks"]["wkdm"]["incompressible"]
            self.assertTrue(incomp["readback_sha256_ok"])
            self.assertIn("incompressible_store_ratio", incomp)
            self.assertIn("huge_page_fraction", incomp)

            # Cleanup must have run in finally.
            self.assertEqual(reset_f.read_text(encoding="utf-8").strip(), "1")
            self.assertEqual(hot_remove.read_text(encoding="utf-8").strip(), "3")

    def test_zram_fallback_never_touches_active_swap_device(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            # No zram-control/hot_add; zram0 is active (disksize > 0), zram1 is unused (disksize == 0).
            z0 = paths.sys_root / "block/zram0"
            z0_reset = _write(z0 / "reset", "0\n")
            _write(z0 / "disksize", "4294967296\n")
            _write(z0 / "comp_algorithm", "[zstd] wkdm\n")

            z1 = paths.sys_root / "block/zram1"
            z1_reset = _write(z1 / "reset", "0\n")
            _write(z1 / "disksize", "0\n")
            _write(z1 / "comp_algorithm", "[zstd] lzo-rle\n")

            res = pb.run_wkdm_zram_workload(paths, pages_per_pattern=4)
            self.assertEqual(res["wkdm_zram"]["device"], "zram1")
            self.assertEqual(res["wkdm_zram"]["status"], "unsupported")
            self.assertEqual(z0_reset.read_text(encoding="utf-8").strip(), "0")
            self.assertEqual(z1_reset.read_text(encoding="utf-8").strip(), "1")

    def test_zram_corpus_determinism(self) -> None:
        z1 = pb.generate_zram_corpus("zero", 2)
        self.assertEqual(len(z1), 2 * 16384)
        self.assertEqual(z1, b"\x00" * (2 * 16384))
        h1 = pb.generate_zram_corpus("heap_structs", 2)
        h2 = pb.generate_zram_corpus("heap_structs", 2)
        self.assertEqual(len(h1), 2 * 16384)
        self.assertEqual(h1, h2)
        self.assertNotEqual(h1[:16384], h1[16384:])

        t1 = pb.generate_zram_corpus("text_code", 2)
        t2 = pb.generate_zram_corpus("text_code", 2)
        self.assertEqual(t1, t2)
        self.assertNotEqual(t1[:16384], t1[16384:])

        r1 = pb.generate_zram_corpus("incompressible", 2)
        r2 = pb.generate_zram_corpus("incompressible", 2)
        self.assertEqual(r1, r2)
        self.assertNotEqual(r1[:16384], r1[16384:])


class TestCompareRegressionGatesAndHistory(unittest.TestCase):
    def _make_report(
        self,
        *,
        label: str,
        commit: str,
        timestamp: str,
        static_median_w: float,
        static_min_w: float,
        gpu_irq_s: float = 0.0,
        power_source: str = "battery",
        wakers: list[dict[str, Any]] | None = None,
    ) -> dict[str, Any]:
        wakers_list = wakers or []
        flagged = [w for w in wakers_list if w.get("wakes_per_min", 0.0) > 5.0]
        return {
            "schema_version": 1,
            "tool": "rouge-power-bench",
            "timestamp_utc": timestamp,
            "label": label,
            "commit": commit,
            "system": {"kernel_release": "6.12.0-synthetic", "page_size": 16384, "tainted": 0},
            "workloads": {
                "static-idle": {
                    "workload": "static-idle",
                    "elapsed_s": 15.0,
                    "samples": 30,
                    "headline_rail": "Total System Power",
                    "headline_power_w": {
                        "count": 30,
                        "median": static_median_w,
                        "mean": static_median_w,
                        "min": static_min_w,
                        "max": static_median_w + 0.2,
                        "p95": static_median_w + 0.15,
                    },
                    "battery": {
                        "device": "macsmc-battery",
                        "power_source": power_source,
                        "energy_full_wh": 50.0,
                        "projected_battery_hours": round(50.0 / static_median_w, 2),
                    },
                    "interrupts": {"gpu_irq_per_sec": gpu_irq_s},
                    "processes": {
                        "flagged_count": len(flagged),
                        "flagged_daemons": flagged,
                        "top_wakers": wakers_list,
                    },
                }
            },
        }

    def test_compare_markdown_json_and_all_three_regression_gates(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_p = Path(tmp)
            before = self._make_report(
                label="base",
                commit="aaa1111",
                timestamp="2026-12-27T01:00:00Z",
                static_median_w=4.0,
                static_min_w=3.8,
                gpu_irq_s=0.0,
            )
            after_good = self._make_report(
                label="opt",
                commit="bbb2222",
                timestamp="2026-12-27T02:00:00Z",
                static_median_w=3.6,
                static_min_w=3.4,
                gpu_irq_s=0.0,
                wakers=[
                    {
                        "pid": 500,
                        "comm": "rouge-updater",
                        "unit": "rouge-updater.service",
                        "wakes_per_min": 8.0,
                        "cpu_ms_per_min": 12.0,
                        "voluntary": 4,
                        "nonvoluntary": 0,
                    }
                ],
            )
            after_bad = self._make_report(
                label="regressed",
                commit="ccc3333",
                timestamp="2026-12-27T03:00:00Z",
                static_median_w=4.5,  # +12.5%
                static_min_w=4.3,
                gpu_irq_s=12.5,
                wakers=[
                    {
                        "pid": 601,
                        "comm": "rogue-poller",
                        "unit": "rogue-poller.service",
                        "wakes_per_min": 24.0,
                        "cpu_ms_per_min": 50.0,
                        "voluntary": 12,
                        "nonvoluntary": 0,
                    }
                ],
            )

            f_before = _write(tmp_p / "before.json", json.dumps(before))
            f_good = _write(tmp_p / "good.json", json.dumps(after_good))
            f_bad = _write(tmp_p / "bad.json", json.dumps(after_bad))

            # 1. Passing with allowlisted daemon (by unit name)
            r_pass = _run_cli(
                [
                    "compare",
                    str(f_before),
                    str(f_good),
                    "--fail-on-regression-pct",
                    "5.0",
                    "--max-idle-wakes-per-min",
                    "5.0",
                    "--max-gpu-irq-per-sec",
                    "1.0",
                    "--allow-daemon",
                    "rouge-updater.service",
                ]
            )
            self.assertEqual(r_pass.returncode, 0, msg=r_pass.stderr)
            self.assertIn("-10.0%", r_pass.stdout)
            self.assertIn("12.5h -> 13.9h (battery)", r_pass.stdout)
            self.assertIn("PASS", r_pass.stdout)

            # 1b. Allowing by comm name also passes
            r_pass_comm = _run_cli(
                [
                    "compare",
                    str(f_before),
                    str(f_good),
                    "--max-idle-wakes-per-min",
                    "5.0",
                    "--allow-daemon",
                    "rouge-updater",
                ]
            )
            self.assertEqual(r_pass_comm.returncode, 0, msg=r_pass_comm.stderr)

            # 2. Without allowlist, rouge-updater trips idle wakeup gate loudly
            r_wake_fail = _run_cli(
                [
                    "compare",
                    str(f_before),
                    str(f_good),
                    "--max-idle-wakes-per-min",
                    "5.0",
                ]
            )
            self.assertEqual(r_wake_fail.returncode, 1)
            self.assertIn("rouge-updater", r_wake_fail.stdout)
            self.assertIn("rouge-updater.service", r_wake_fail.stdout)

            # 3. All three gates (power %, idle wakeup, GPU IRQ/s) trip on after_bad in JSON mode
            r_all_fail = _run_cli(
                [
                    "compare",
                    str(f_before),
                    str(f_bad),
                    "--format",
                    "json",
                    "--fail-on-regression-pct",
                    "5.0",
                    "--max-idle-wakes-per-min",
                    "5.0",
                    "--max-gpu-irq-per-sec",
                    "2.0",
                ]
            )
            self.assertEqual(r_all_fail.returncode, 1)
            payload = json.loads(r_all_fail.stdout)
            self.assertFalse(payload["passed"])
            self.assertEqual(len(payload["regressions"]), 1)
            self.assertEqual(payload["regressions"][0]["delta_pct"], 12.5)
            self.assertEqual(len(payload["idle_wakeup_violations"]), 1)
            self.assertEqual(payload["idle_wakeup_violations"][0]["comm"], "rogue-poller")
            self.assertEqual(payload["idle_wakeup_violations"][0]["unit"], "rogue-poller.service")
            self.assertEqual(len(payload["gpu_irq_violations"]), 1)
            self.assertEqual(payload["gpu_irq_violations"][0]["gpu_irq_per_sec"], 12.5)

    def test_history_jsonl_append_and_chronological_creep_table(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            hist_path = Path(tmp) / "history.jsonl"
            r1 = self._make_report(
                label="rev6",
                commit="111aaaa",
                timestamp="2026-12-26T00:00:00Z",
                static_median_w=4.0,
                static_min_w=3.8,
                gpu_irq_s=0.0,
            )
            r2 = self._make_report(
                label="rev7",
                commit="222bbbb",
                timestamp="2026-12-27T00:00:00Z",
                static_median_w=4.2,
                static_min_w=4.0,
                gpu_irq_s=0.5,
            )
            r3 = self._make_report(
                label="rev8",
                commit="333cccc",
                timestamp="2026-12-28T00:00:00Z",
                static_median_w=4.6,
                static_min_w=4.4,
                gpu_irq_s=1.2,
                wakers=[
                    {
                        "pid": 88,
                        "comm": "creep-daemon",
                        "unit": "creep.service",
                        "wakes_per_min": 12.0,
                    }
                ],
            )
            for rep in (r1, r2, r3):
                pb.append_history_jsonl(hist_path, rep)

            lines = [ln for ln in hist_path.read_text(encoding="utf-8").splitlines() if ln.strip()]
            self.assertEqual(len(lines), 3)

            cli_json = _run_cli(
                ["history", str(hist_path), "--workload", "static-idle", "--format", "json"]
            )
            self.assertEqual(cli_json.returncode, 0, msg=cli_json.stderr)
            data = json.loads(cli_json.stdout)
            rows = data["workloads"]["static-idle"]
            self.assertEqual(len(rows), 3)
            self.assertIsNone(rows[0]["delta_vs_baseline_w"])
            self.assertAlmostEqual(rows[1]["delta_vs_baseline_w"], 0.2, places=3)
            self.assertAlmostEqual(rows[1]["delta_vs_baseline_pct"], 5.0, places=2)
            self.assertAlmostEqual(rows[2]["delta_vs_baseline_w"], 0.6, places=3)
            self.assertAlmostEqual(rows[2]["delta_vs_baseline_pct"], 15.0, places=2)
            self.assertAlmostEqual(rows[2]["delta_vs_prev_w"], 0.4, places=3)

            cli_md = _run_cli(["history", str(hist_path)])
            self.assertEqual(cli_md.returncode, 0, msg=cli_md.stderr)
            self.assertIn("## static-idle", cli_md.stdout)
            self.assertIn("baseline", cli_md.stdout)
            self.assertIn("+0.600 W (+15.0%)", cli_md.stdout)
            self.assertIn("creep-daemon", cli_md.stdout)


class TestSshAndCliEndToEnd(unittest.TestCase):
    def test_ssh_command_quotes_args_and_streams_stdin(self) -> None:
        cmd = pb.build_ssh_command(
            "root@example-target",
            ["measure", "--workload", "scroll", "--cmd", "run demo 'arg 1'", "--format", "json"],
            ssh_key="/tmp/fake-key",
            ssh_port=2222,
        )
        self.assertEqual(cmd[:2], ["ssh", "-T"])
        self.assertIn("-i", cmd)
        self.assertIn("/tmp/fake-key", cmd)
        self.assertIn("-p", cmd)
        self.assertIn("2222", cmd)
        self.assertIn("root@example-target", cmd)
        self.assertTrue(cmd[-1].startswith("python3 -IB - "))
        self.assertIn("'run demo '\"'\"'arg 1'\"'\"''", cmd[-1])

        captured: dict[str, Any] = {}

        def _fake_runner(argv: list[str], **kwargs: Any) -> subprocess.CompletedProcess[str]:
            captured["argv"] = argv
            captured["input_len"] = len(kwargs.get("input", ""))
            return subprocess.CompletedProcess(
                argv, 0, stdout=json.dumps({"schema_version": 1, "workloads": {}}), stderr=""
            )

        rc, payload, err = pb.run_remote_via_ssh(
            "root@example-target",
            ["measure", "--format", "json"],
            script_source="print('ok')\n",
            runner=_fake_runner,
        )
        self.assertEqual(rc, 0)
        self.assertEqual(err, "")
        self.assertEqual(captured["input_len"], len("print('ok')\n"))
        assert payload is not None
        self.assertEqual(payload["schema_version"], 1)

    def test_ssh_option_accepted_before_and_after_subcommand(self) -> None:
        parser = pb.build_parser()
        a1 = parser.parse_args(["--ssh", "root@host-a", "--ssh-key", "/k", "measure"])
        a2 = parser.parse_args(["measure", "--ssh", "root@host-b", "--ssh-port", "2200"])
        self.assertEqual(a1.ssh, "root@host-a")
        self.assertEqual(a1.ssh_key, "/k")
        self.assertEqual(a2.ssh, "root@host-b")
        self.assertEqual(a2.ssh_port, 2200)

    def test_public_repo_hygiene_in_power_bench_files(self) -> None:
        for path in (SCRIPT_PATH, Path(__file__)):
            text = path.read_text(encoding="utf-8")
            self.assertNotRegex(text, r"/(?:Users|home)/[A-Za-z0-9._-]+/")
            self.assertNotRegex(text, r"\b(?:10\.\d+\.\d+\.\d+|192\.168\.\d+\.\d+)\b")

    def test_cli_measure_and_idle_audit_end_to_end(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_p = Path(tmp)
            paths = create_synthetic_root(tmp_p / "root")
            out_json = tmp_p / "out" / "measure.json"
            hist_jsonl = tmp_p / "out" / "history.jsonl"

            res = _run_cli(
                [
                    "measure",
                    "--sys-root",
                    str(paths.sys_root),
                    "--proc-root",
                    str(paths.proc_root),
                    "--dev-root",
                    str(paths.dev_root),
                    "--workload",
                    "dpms-off,static-idle",
                    "--settle",
                    "0",
                    "--duration",
                    "0.05",
                    "--interval",
                    "0.02",
                    "--backlight",
                    "180",
                    "--label",
                    "ci-smoke",
                    "--commit",
                    "deadbee",
                    "--out",
                    str(out_json),
                    "--append-history",
                    str(hist_jsonl),
                ]
            )
            self.assertEqual(res.returncode, 0, msg=res.stderr)
            self.assertTrue(out_json.is_file())
            self.assertTrue(hist_jsonl.is_file())

            report = json.loads(out_json.read_text(encoding="utf-8"))
            self.assertEqual(report["label"], "ci-smoke")
            self.assertEqual(report["commit"], "deadbee")
            self.assertIn("dpms-off", report["workloads"])
            self.assertIn("static-idle", report["workloads"])
            self.assertEqual(
                (paths.sys_root / "class/backlight/apple-panel-bl/brightness")
                .read_text(encoding="utf-8")
                .strip(),
                "250",
            )
            self.assertEqual(
                (paths.sys_root / "class/graphics/fb0/blank").read_text(encoding="utf-8").strip(),
                "0",
            )

            # idle-audit shorthand CLI
            audit = _run_cli(
                [
                    "idle-audit",
                    "--sys-root",
                    str(paths.sys_root),
                    "--proc-root",
                    str(paths.proc_root),
                    "--dev-root",
                    str(paths.dev_root),
                    "--settle",
                    "0",
                    "--duration",
                    "0.02",
                    "--interval",
                    "0.02",
                ]
            )
            self.assertEqual(audit.returncode, 0, msg=audit.stderr)
            self.assertIn(
                "| pid | comm | unit | wakes/min | cpu_ms/min | voluntary | nonvoluntary |",
                audit.stdout,
            )

            # Unknown workload exits with code 2
            bad_wl = _run_cli(["measure", "--workload", "nonexistent-workload"])
            self.assertEqual(bad_wl.returncode, 2)

    def test_kernel_threads_filtered_and_multithreaded_task_switches_summed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "root"
            paths = create_synthetic_root(root)
            # Add a kernel thread (ppid=2, PF_KTHREAD=0x00200000) waking heavily
            kdir = paths.proc_root / "99"
            kdir.mkdir(parents=True)
            kfields = ["S", "2", "0", "0", "0", "0", str(0x00200000), "0", "0", "0", "0", "0", "0", "0", "0", "20", "0", "1", "0", "10"]
            (kdir / "stat").write_text("99 (kworker/u16:0) " + " ".join(kfields) + "\n", encoding="utf-8")
            (kdir / "status").write_text(
                "Name:\tkworker/u16:0\nvoluntary_ctxt_switches:\t100\nnonvoluntary_ctxt_switches:\t0\n",
                encoding="utf-8",
            )
            (kdir / "cgroup").write_text("0::/\n", encoding="utf-8")

            # Add a multi-threaded userspace daemon whose main thread is quiet
            # but worker thread wakes 20 times.
            mdir = paths.proc_root / "555"
            (mdir / "task" / "555").mkdir(parents=True)
            (mdir / "task" / "556").mkdir(parents=True)
            mfields = ["S", "1", "555", "555", "0", "-1", "0", "0", "0", "0", "0", "10", "5", "0", "0", "20", "0", "2", "0", "500"]
            (mdir / "stat").write_text("555 (rouge-mt) " + " ".join(mfields) + "\n", encoding="utf-8")
            (mdir / "status").write_text(
                "Name:\trouge-mt\nvoluntary_ctxt_switches:\t10\nnonvoluntary_ctxt_switches:\t0\n",
                encoding="utf-8",
            )
            (mdir / "task" / "555" / "status").write_text(
                "Name:\trouge-mt\nvoluntary_ctxt_switches:\t10\nnonvoluntary_ctxt_switches:\t0\n",
                encoding="utf-8",
            )
            (mdir / "task" / "556" / "status").write_text(
                "Name:\ttokio-worker\nvoluntary_ctxt_switches:\t50\nnonvoluntary_ctxt_switches:\t0\n",
                encoding="utf-8",
            )
            (mdir / "cgroup").write_text("0::/system.slice/rouge-mt.service\n", encoding="utf-8")

            s0 = pb.read_processes_snapshot(paths)
            # Advance kernel thread by 500 wakes and worker thread 556 by 20 wakes
            (kdir / "status").write_text(
                "Name:\tkworker/u16:0\nvoluntary_ctxt_switches:\t600\nnonvoluntary_ctxt_switches:\t0\n",
                encoding="utf-8",
            )
            (mdir / "task" / "556" / "status").write_text(
                "Name:\ttokio-worker\nvoluntary_ctxt_switches:\t70\nnonvoluntary_ctxt_switches:\t0\n",
                encoding="utf-8",
            )
            s1 = pb.read_processes_snapshot(paths)
            diff = pb.diff_processes(s0, s1, elapsed_s=30.0, max_idle_wakes_per_min=5.0)
            userspace_comms = {r["comm"]: r for r in diff["top_wakers"]}
            kernel_comms = {r["comm"]: r for r in diff["kernel_top_wakers"]}
            self.assertNotIn("kworker/u16:0", userspace_comms)
            self.assertIn("kworker/u16:0", kernel_comms)
            self.assertIn("rouge-mt", userspace_comms)
            self.assertEqual(userspace_comms["rouge-mt"]["total_wakes"], 20)
            self.assertAlmostEqual(userspace_comms["rouge-mt"]["wakes_per_min"], 40.0, places=1)
            self.assertTrue(userspace_comms["rouge-mt"]["flagged"])

    def test_ssh_opt_passthrough(self) -> None:
        cmd = pb.build_ssh_command(
            "root@example.test",
            ["idle-audit"],
            ssh_opts=["BatchMode=yes", "StrictHostKeyChecking=no"],
        )
        self.assertIn("BatchMode=yes", cmd)
        self.assertIn("StrictHostKeyChecking=no", cmd)


class _RecordingUInputDevice:
    """In-memory synthetic uinput device for unit tests."""

    def __init__(
        self,
        dev_path: Path,
        name: str,
        key_bits: tuple[int, ...],
        rel_bits: tuple[int, ...],
    ) -> None:
        self.dev_path = dev_path
        self.name = name
        self.key_bits = key_bits
        self.rel_bits = rel_bits
        self.events: list[tuple[int, int, int]] = []
        self.closed = False

    def write_event(self, ev_type: int, code: int, value: int) -> None:
        if self.closed:
            raise OSError("device closed")
        self.events.append((ev_type, code, value))

    def syn(self) -> None:
        self.write_event(pb.EV_SYN, pb.SYN_REPORT, 0)

    def close(self) -> None:
        self.closed = True


def _write_executable_py(path: Path, body: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    script = f"#!{sys.executable}\n{body}"
    path.write_text(script, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return path


class TestProfilesAndBrightnessGuard(unittest.TestCase):
    def test_profile_presets_and_explicit_overrides(self) -> None:
        self.assertEqual(pb.resolve_measure_timing("quick", None, None), ("quick", 15.0, 3.0))
        self.assertEqual(pb.resolve_measure_timing("standard", None, None), ("standard", 60.0, 5.0))
        self.assertEqual(pb.resolve_measure_timing("steady", None, None), ("steady", 300.0, 10.0))
        self.assertEqual(pb.resolve_measure_timing(None, None, None), ("custom", 15.0, 5.0))

        # Explicit --duration or --settle overrides the profile default.
        self.assertEqual(pb.resolve_measure_timing("steady", 42.0, None), ("steady", 42.0, 10.0))
        self.assertEqual(pb.resolve_measure_timing("standard", None, 2.5), ("standard", 60.0, 2.5))
        self.assertEqual(pb.resolve_measure_timing("quick", 9.0, 1.0), ("quick", 9.0, 1.0))

        with tempfile.TemporaryDirectory() as tmp:
            paths = create_synthetic_root(Path(tmp))
            res = _run_cli(
                [
                    "measure",
                    "--sys-root",
                    str(paths.sys_root),
                    "--proc-root",
                    str(paths.proc_root),
                    "--dev-root",
                    str(paths.dev_root),
                    "--profile",
                    "steady",
                    "--duration",
                    "0.02",
                    "--settle",
                    "0",
                    "--interval",
                    "0.02",
                    "--workload",
                    "static-idle",
                    "--backlight",
                    "180",
                    "--format",
                    "json",
                ]
            )
            self.assertEqual(res.returncode, 0, msg=res.stderr)
            report = json.loads(res.stdout)
            self.assertEqual(report["config"]["profile"], "steady")
            self.assertEqual(report["config"]["duration_s"], 0.02)
            self.assertEqual(report["config"]["settle_s"], 0.0)
            wl = report["workloads"]["static-idle"]
            self.assertEqual(wl["profile"], "steady")
            # 180 / 500 * 100 = 36.0% while backlight_guard is active.
            self.assertAlmostEqual(wl["backlight_pct"], 36.0, places=1)

    def test_remote_measure_args_forward_profile_and_driver_flags(self) -> None:
        parser = pb.build_parser()
        args = parser.parse_args(
            [
                "measure",
                "--profile",
                "standard",
                "--workload",
                "scroll,browser-video",
                "--scroll-hz",
                "120",
                "--video-file",
                "/tmp/clip.mp4",
                "--browser-bin",
                "chromium",
            ]
        )
        remote = pb._build_remote_args_for_measure(args)
        self.assertIn("--profile", remote)
        self.assertIn("standard", remote)
        self.assertIn("--scroll-hz", remote)
        self.assertIn("120.0", remote)
        self.assertIn("--video-file", remote)
        self.assertIn("/tmp/clip.mp4", remote)
        self.assertIn("--browser-bin", remote)
        self.assertIn("chromium", remote)
        # Unspecified --duration/--settle are not forced so remote resolves profile defaults.
        self.assertNotIn("--duration", remote)
        self.assertNotIn("--settle", remote)

    def _make_bl_report(
        self,
        *,
        workload: str,
        median_w: float,
        backlight_pct: float | None,
        system_bl_pct: float | None = None,
    ) -> dict[str, Any]:
        wl_entry: dict[str, Any] = {
            "workload": workload,
            "status": "ok",
            "profile": "standard",
            "elapsed_s": 60.0,
            "samples": 120,
            "headline_rail": "Total System Power",
            "headline_power_w": {
                "count": 120,
                "median": median_w,
                "mean": median_w,
                "min": median_w - 0.1,
                "max": median_w + 0.1,
                "p95": median_w + 0.08,
            },
            "battery": {
                "device": "macsmc-battery",
                "power_source": "battery",
                "energy_full_wh": 50.0,
                "projected_battery_hours": round(50.0 / median_w, 2),
            },
            "interrupts": {"gpu_irq_per_sec": 0.0},
            "processes": {"flagged_count": 0, "flagged_daemons": [], "top_wakers": []},
        }
        if backlight_pct is not None:
            wl_entry["backlight_pct"] = backlight_pct
        sys_meta: dict[str, Any] = {"kernel_release": "6.12.0-synthetic"}
        if system_bl_pct is not None:
            sys_meta["backlight"] = {"pct": system_bl_pct}
        return {
            "schema_version": 1,
            "tool": "rouge-power-bench",
            "timestamp_utc": "2026-12-28T00:00:00Z",
            "system": sys_meta,
            "workloads": {workload: wl_entry},
        }

    def test_compare_brightness_mismatch_warning_and_gate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_p = Path(tmp)
            b_50 = _write(
                tmp_p / "b50.json",
                json.dumps(self._make_bl_report(workload="static-idle", median_w=4.0, backlight_pct=50.0)),
            )
            a_52 = _write(
                tmp_p / "a52.json",
                json.dumps(self._make_bl_report(workload="static-idle", median_w=4.0, backlight_pct=52.0)),
            )
            a_75 = _write(
                tmp_p / "a75.json",
                json.dumps(self._make_bl_report(workload="static-idle", median_w=5.0, backlight_pct=75.0)),
            )

            # Within 2.0% tolerance: no mismatch, gate passes (exit 0).
            r_ok = _run_cli(
                [
                    "compare",
                    str(b_50),
                    str(a_52),
                    "--format",
                    "json",
                    "--fail-on-brightness-mismatch",
                ]
            )
            self.assertEqual(r_ok.returncode, 0, msg=r_ok.stderr)
            ok_data = json.loads(r_ok.stdout)
            self.assertTrue(ok_data["passed"])
            self.assertFalse(ok_data["brightness_mismatch"])
            self.assertEqual(ok_data["brightness_mismatches"], [])

            # Mismatch (>2.0%) WITHOUT opt-in gate: exit 0, prominent warning + brightness_mismatch=true.
            r_warn_md = _run_cli(["compare", str(b_50), str(a_75)])
            self.assertEqual(r_warn_md.returncode, 0, msg=r_warn_md.stderr)
            self.assertIn("WARNING: Display brightness mismatch", r_warn_md.stdout)
            self.assertIn("50.0% -> 75.0%", r_warn_md.stdout)
            self.assertIn("+25.0%", r_warn_md.stdout)

            r_warn_json = _run_cli(["compare", str(b_50), str(a_75), "--format", "json"])
            self.assertEqual(r_warn_json.returncode, 0, msg=r_warn_json.stderr)
            warn_data = json.loads(r_warn_json.stdout)
            self.assertTrue(warn_data["passed"])
            self.assertTrue(warn_data["brightness_mismatch"])
            self.assertEqual(len(warn_data["brightness_mismatches"]), 1)
            self.assertAlmostEqual(warn_data["brightness_mismatches"][0]["delta_pct"], 25.0, places=1)

            # Mismatch WITH --fail-on-brightness-mismatch: exit non-zero (1).
            r_fail = _run_cli(
                [
                    "compare",
                    str(b_50),
                    str(a_75),
                    "--format",
                    "json",
                    "--fail-on-brightness-mismatch",
                ]
            )
            self.assertEqual(r_fail.returncode, 1)
            fail_data = json.loads(r_fail.stdout)
            self.assertFalse(fail_data["passed"])
            self.assertTrue(fail_data["brightness_mismatch"])

            # Screen-off workload (dpms-off) does NOT trigger screen-on brightness mismatch.
            b_dpms = self._make_bl_report(workload="dpms-off", median_w=2.0, backlight_pct=10.0)
            a_dpms = self._make_bl_report(workload="dpms-off", median_w=2.0, backlight_pct=90.0)
            comp_dpms = pb.compare_reports(b_dpms, a_dpms, fail_on_brightness_mismatch=True)
            self.assertTrue(comp_dpms["passed"])
            self.assertFalse(comp_dpms["brightness_mismatch"])

            # Backward-compatible fallback to system.backlight.pct when workload backlight_pct absent.
            b_legacy = self._make_bl_report(
                workload="scroll", median_w=5.0, backlight_pct=None, system_bl_pct=20.0
            )
            a_legacy = self._make_bl_report(
                workload="scroll", median_w=5.0, backlight_pct=None, system_bl_pct=60.0
            )
            comp_legacy = pb.compare_reports(b_legacy, a_legacy, fail_on_brightness_mismatch=True)
            self.assertFalse(comp_legacy["passed"])
            self.assertTrue(comp_legacy["brightness_mismatch"])


class TestBuiltInWorkloadDrivers(unittest.TestCase):
    def test_uinput_structs_and_device_ioctl_lifecycle(self) -> None:
        packed = pb.pack_uinput_setup("rouge-pb-scroll")
        self.assertEqual(len(packed), 92)
        bustype, vendor, product, version, raw_name, ff_max = struct.unpack("<4H80sI", packed)
        self.assertEqual(bustype, pb.BUS_VIRTUAL)
        self.assertEqual(vendor, 0x1209)
        self.assertEqual(product, 0x7062)
        self.assertEqual(version, 1)
        self.assertTrue(raw_name.startswith(b"rouge-pb-scroll\x00"))
        self.assertEqual(ff_max, 0)

        ev_bytes = pb.pack_input_event(pb.EV_REL, pb.REL_WHEEL_HI_RES, -15, ts_s=12.5)
        self.assertEqual(len(ev_bytes), 24)
        sec, usec, ev_type, code, val = struct.unpack("<qqHHi", ev_bytes)
        self.assertEqual((sec, usec, ev_type, code, val), (12, 500000, pb.EV_REL, pb.REL_WHEEL_HI_RES, -15))

        ioctl_calls: list[tuple[int, Any]] = []
        writes: list[bytes] = []
        closed_fds: list[int] = []

        def _fake_open(path: Any, flags: int) -> int:
            return 77

        def _fake_ioctl(fd: int, req: int, arg: Any = 0) -> int:
            self.assertEqual(fd, 77)
            ioctl_calls.append((req, arg))
            return 0

        def _fake_write(fd: int, data: bytes) -> int:
            self.assertEqual(fd, 77)
            writes.append(data)
            return len(data)

        def _fake_close(fd: int) -> None:
            closed_fds.append(fd)

        with pb.UInputDevice(
            Path("/dev/uinput"),
            name="rouge-pb-test",
            key_bits=(pb.BTN_LEFT,),
            rel_bits=(pb.REL_X, pb.REL_WHEEL, pb.REL_WHEEL_HI_RES),
            open_fn=_fake_open,
            ioctl_fn=_fake_ioctl,
            write_fn=_fake_write,
            close_fn=_fake_close,
            settle_s=0.0,
        ) as dev:
            dev.write_event(pb.EV_REL, pb.REL_X, 1)
            dev.syn()

        reqs = [r for r, _ in ioctl_calls]
        self.assertIn(pb.UI_SET_EVBIT, reqs)
        self.assertIn(pb.UI_SET_KEYBIT, reqs)
        self.assertIn(pb.UI_SET_RELBIT, reqs)
        self.assertIn(pb.UI_DEV_SETUP, reqs)
        self.assertIn(pb.UI_DEV_CREATE, reqs)
        self.assertEqual(reqs[-1], pb.UI_DEV_DESTROY)
        setup_args = [arg for r, arg in ioctl_calls if r == pb.UI_DEV_SETUP]
        self.assertEqual(len(setup_args[0]), 92)
        self.assertEqual(len(writes), 2)
        self.assertEqual(closed_fds, [77])

    def test_scroll_tick_math_60hz_and_120hz_zero_net_drift(self) -> None:
        for hz in (60.0, 120.0):
            ticks_per_flip = int(round(hz * 2.0))
            cycle_ticks = 2 * ticks_per_flip
            hi_res_sum = 0
            wheel_sum = 0
            down_ticks = 0
            up_ticks = 0
            for idx in range(cycle_ticks):
                hi_res, wheel = pb.compute_scroll_tick(idx, hz, flip_interval_s=2.0)
                hi_res_sum += hi_res
                wheel_sum += wheel
                if idx < ticks_per_flip:
                    self.assertLess(hi_res, 0)
                    down_ticks += 1
                else:
                    self.assertGreater(hi_res, 0)
                    up_ticks += 1
            self.assertEqual(down_ticks, ticks_per_flip)
            self.assertEqual(up_ticks, ticks_per_flip)
            self.assertEqual(hi_res_sum, 0)
            self.assertEqual(wheel_sum, 0)

    def test_builtin_drivers_graceful_unsupported_when_prereqs_absent(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            base_paths = create_synthetic_root(Path(tmp))
            # No /dev/uinput and no binaries installed.
            paths = pb.SystemPaths(
                sys_root=base_paths.sys_root,
                proc_root=base_paths.proc_root,
                dev_root=base_paths.dev_root,
                page_size=base_paths.page_size,
                clk_tck=base_paths.clk_tck,
                exclude_pids=base_paths.exclude_pids,
                allow_systemctl=False,
                which_fn=lambda _name: None,
            )
            report = pb.run_measure(
                paths,
                workloads=["light-desktop", "scroll", "windowed-video", "browser-video"],
                profile="quick",
                settle_s=0.0,
                duration_s=0.02,
                interval_s=0.02,
            )
            for wl_name in ("light-desktop", "scroll", "windowed-video", "browser-video"):
                wl = report["workloads"][wl_name]
                self.assertEqual(wl["status"], "unsupported", msg=wl)
                self.assertEqual(wl["mode"], "builtin")
                self.assertEqual(wl["profile"], "quick")
                self.assertAlmostEqual(wl["backlight_pct"], 50.0, places=1)
                self.assertTrue(wl.get("reason"))

            # Permission-denied /dev/uinput also yields graceful unsupported.
            def _deny_uinput(*_args: Any) -> Any:
                raise PermissionError("EACCES")

            denied_paths = pb.SystemPaths(
                sys_root=base_paths.sys_root,
                proc_root=base_paths.proc_root,
                dev_root=base_paths.dev_root,
                allow_systemctl=False,
                uinput_factory=_deny_uinput,
            )
            denied_rep = pb.run_measure(
                denied_paths,
                workloads=["light-desktop", "scroll"],
                settle_s=0.0,
                duration_s=0.02,
            )
            self.assertEqual(denied_rep["workloads"]["light-desktop"]["status"], "unsupported")
            self.assertIn("permission denied", denied_rep["workloads"]["light-desktop"]["reason"].lower())
            self.assertEqual(denied_rep["workloads"]["scroll"]["status"], "unsupported")

            # Markdown renderer handles unsupported workloads without error.
            md = pb.render_measure_markdown(report)
            self.assertIn("## Unsupported Workloads", md)
            self.assertIn("windowed-video [unsupported]", md)

    def test_synthetic_uinput_light_desktop_and_scroll_drivers(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            base = create_synthetic_root(Path(tmp))
            created_devices: list[_RecordingUInputDevice] = []

            def _factory(
                dev_path: Path,
                name: str,
                key_bits: tuple[int, ...],
                rel_bits: tuple[int, ...],
            ) -> _RecordingUInputDevice:
                dev = _RecordingUInputDevice(dev_path, name, key_bits, rel_bits)
                created_devices.append(dev)
                return dev

            paths = pb.SystemPaths(
                sys_root=base.sys_root,
                proc_root=base.proc_root,
                dev_root=base.dev_root,
                page_size=base.page_size,
                clk_tck=base.clk_tck,
                exclude_pids=base.exclude_pids,
                allow_systemctl=False,
                uinput_factory=_factory,
            )

            report = pb.run_measure(
                paths,
                workloads=["light-desktop", "scroll"],
                profile="quick",
                settle_s=0.02,
                duration_s=0.12,
                interval_s=0.04,
                scroll_hz=120.0,
                light_nudge_interval_s=0.02,
                scroll_flip_interval_s=0.04,
            )

            self.assertEqual(len(created_devices), 2)
            light_dev, scroll_dev = created_devices
            self.assertTrue(light_dev.closed)
            self.assertTrue(scroll_dev.closed)

            light_wl = report["workloads"]["light-desktop"]
            self.assertEqual(light_wl["status"], "ok")
            self.assertEqual(light_wl["mode"], "builtin")
            self.assertEqual(light_wl["profile"], "quick")
            self.assertAlmostEqual(light_wl["backlight_pct"], 50.0, places=1)
            self.assertGreater(light_wl["driver"]["nudges_sent"], 0)
            rel_x_vals = [val for et, code, val in light_dev.events if et == pb.EV_REL and code == pb.REL_X]
            self.assertGreaterEqual(len(rel_x_vals), 2)
            self.assertIn(1, rel_x_vals)
            self.assertIn(-1, rel_x_vals)
            # Net cursor displacement restored to 0 on exit.
            self.assertEqual(sum(rel_x_vals), 0)

            scroll_wl = report["workloads"]["scroll"]
            self.assertEqual(scroll_wl["status"], "ok")
            self.assertEqual(scroll_wl["mode"], "builtin")
            self.assertEqual(scroll_wl["driver"]["scroll_hz"], 120.0)
            self.assertGreater(scroll_wl["driver"]["events_sent"], 0)
            self.assertGreater(scroll_wl["driver"]["actual_events_per_sec"], 0.0)
            hi_res_vals = [
                val for et, code, val in scroll_dev.events if et == pb.EV_REL and code == pb.REL_WHEEL_HI_RES
            ]
            self.assertTrue(any(v < 0 for v in hi_res_vals))
            self.assertTrue(any(v > 0 for v in hi_res_vals))

    def test_windowed_video_driver_mpv_vaapi_ffmpeg_and_gst_fallback(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_p = Path(tmp)
            base = create_synthetic_root(tmp_p / "root")
            # Create synthetic DRI render node so mpv prefers VA-API + gpu-next.
            _write(base.dev_root / "dri/renderD128", "")

            ffmpeg_log = tmp_p / "ffmpeg_args.json"
            mpv_log = tmp_p / "mpv_args.json"
            gst_log = tmp_p / "gst_args.json"

            fake_ffmpeg = _write_executable_py(
                tmp_p / "bin/ffmpeg",
                (
                    "import json, pathlib, sys\n"
                    f"pathlib.Path({str(ffmpeg_log)!r}).write_text(json.dumps(sys.argv[1:]))\n"
                    "pathlib.Path(sys.argv[-1]).write_bytes(b'FTYPMP4SYNTHETIC' * 128)\n"
                ),
            )
            fake_mpv = _write_executable_py(
                tmp_p / "bin/mpv",
                (
                    "import json, pathlib, signal, sys, time\n"
                    "signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))\n"
                    f"pathlib.Path({str(mpv_log)!r}).write_text(json.dumps(sys.argv[1:]))\n"
                    "time.sleep(30)\n"
                ),
            )
            fake_gst = _write_executable_py(
                tmp_p / "bin/gst-launch-1.0",
                (
                    "import json, pathlib, signal, sys, time\n"
                    "signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))\n"
                    f"pathlib.Path({str(gst_log)!r}).write_text(json.dumps(sys.argv[1:]))\n"
                    "time.sleep(30)\n"
                ),
            )

            def _wait_for_file(target: Path, timeout_s: float = 3.0) -> None:
                deadline = time.monotonic() + timeout_s
                while not target.is_file() and time.monotonic() < deadline:
                    time.sleep(0.01)

            # 1. mpv + generated video via ffmpeg (no --video-file); verify cleanup in finally.
            mpv_bins = {"ffmpeg": str(fake_ffmpeg), "mpv": str(fake_mpv)}
            paths_mpv = pb.SystemPaths(
                sys_root=base.sys_root,
                proc_root=base.proc_root,
                dev_root=base.dev_root,
                allow_systemctl=False,
                which_fn=mpv_bins.get,
            )
            rep_mpv = pb.run_measure(
                paths_mpv,
                workloads=["windowed-video"],
                profile="standard",
                settle_s=0.0,
                duration_s=0.02,
                interval_s=0.02,
                on_sample_hook=lambda idx: _wait_for_file(mpv_log) if idx == 0 else None,
            )
            wl_mpv = rep_mpv["workloads"]["windowed-video"]
            self.assertEqual(wl_mpv["status"], "ok")
            self.assertEqual(wl_mpv["mode"], "builtin")
            self.assertEqual(wl_mpv["driver"]["player"], "mpv")
            self.assertEqual(wl_mpv["driver"]["hwdec"], "vaapi")
            self.assertEqual(wl_mpv["driver"]["vo"], "gpu-next")
            self.assertEqual(wl_mpv["driver"]["video_source"], "generated-1080p60")
            self.assertIn("avd_irq_per_sec", wl_mpv["driver"])
            self.assertIn("gpu_irq_per_sec", wl_mpv["driver"])

            mpv_argv = json.loads(mpv_log.read_text(encoding="utf-8"))
            self.assertIn("--hwdec=vaapi", mpv_argv)
            self.assertIn("--vo=gpu-next", mpv_argv)
            generated_mp4_path = Path(mpv_argv[-1])
            # Temporary synthetic video must be removed in finally.
            self.assertFalse(generated_mp4_path.exists())

            # 2. mpv without /dev/dri/renderD* falls back to --hwdec=auto-safe.
            (base.dev_root / "dri/renderD128").unlink()
            old_libva = os.environ.pop("LIBVA_DRIVER_NAME", None)
            try:
                argv_fb, meta_fb, err_fb = pb.select_video_player(paths_mpv, tmp_p / "x.mp4")
            finally:
                if old_libva is not None:
                    os.environ["LIBVA_DRIVER_NAME"] = old_libva
            self.assertIsNone(err_fb)
            assert argv_fb is not None
            self.assertEqual(meta_fb["hwdec"], "auto-safe")
            self.assertIn("--hwdec=auto-safe", argv_fb)

            # 3. gst-launch-1.0 fallback with explicit --video-file (never deleted).
            explicit_video = tmp_p / "input.mp4"
            explicit_video.write_bytes(b"EXPLICIT_MP4_DATA" * 64)
            gst_bins = {"gst-launch-1.0": str(fake_gst)}
            paths_gst = pb.SystemPaths(
                sys_root=base.sys_root,
                proc_root=base.proc_root,
                dev_root=base.dev_root,
                allow_systemctl=False,
                which_fn=gst_bins.get,
            )
            rep_gst = pb.run_measure(
                paths_gst,
                workloads=["windowed-video"],
                video_file=explicit_video,
                settle_s=0.0,
                duration_s=0.02,
                interval_s=0.02,
                on_sample_hook=lambda idx: _wait_for_file(gst_log) if idx == 0 else None,
            )
            wl_gst = rep_gst["workloads"]["windowed-video"]
            self.assertEqual(wl_gst["status"], "ok")
            self.assertEqual(wl_gst["driver"]["player"], "gst-launch-1.0")
            self.assertTrue(gst_log.is_file())
            self.assertTrue(explicit_video.is_file())

    def test_browser_video_local_http_server_lifecycle_and_cleanup(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_p = Path(tmp)
            base = create_synthetic_root(tmp_p / "root")
            sample_mp4 = tmp_p / "sample.mp4"
            mp4_payload = b"0123456789ABCDEF" * 256
            sample_mp4.write_bytes(mp4_payload)

            # Direct LocalVideoHttpServer test: HTML page, full video, Range 206, and port close.
            with pb.LocalVideoHttpServer(sample_mp4) as srv:
                self.assertTrue(srv.url.startswith("http://127.0.0.1:"))
                port = srv.port
                with urllib.request.urlopen(srv.url, timeout=3) as resp:
                    self.assertEqual(resp.status, 200)
                    html = resp.read().decode("utf-8")
                    self.assertIn("<video", html)
                    self.assertIn("loop muted autoplay", html)
                    self.assertIn("/video.mp4", html)

                req_range = urllib.request.Request(
                    f"{srv.url}video.mp4",
                    headers={"Range": "bytes=0-15"},
                )
                with urllib.request.urlopen(req_range, timeout=3) as resp:
                    self.assertEqual(resp.status, 206)
                    self.assertEqual(resp.read(), mp4_payload[:16])

            # Server socket must be closed after exiting context manager.
            with self.assertRaises(OSError):
                with socket.create_connection(("127.0.0.1", port), timeout=1):
                    pass

            # Full browser-video driver run with a synthetic browser executable.
            browser_proof = tmp_p / "browser_proof.json"
            fake_chromium = _write_executable_py(
                tmp_p / "bin/chromium",
                (
                    "import json, pathlib, signal, sys, time, urllib.request\n"
                    "signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))\n"
                    "url = sys.argv[-1]\n"
                    "profile = [a.split('=', 1)[1] for a in sys.argv[1:] if a.startswith('--user-data-dir=')][0]\n"
                    "html = urllib.request.urlopen(url, timeout=3).read().decode('utf-8')\n"
                    "vid = urllib.request.urlopen(url + 'video.mp4', timeout=3).read()\n"
                    f"pathlib.Path({str(browser_proof)!r}).write_text(json.dumps({{\n"
                    "    'url': url, 'profile': profile, 'has_video': '<video' in html, 'vid_len': len(vid)\n"
                    "}))\n"
                    "time.sleep(30)\n"
                ),
            )
            paths = pb.SystemPaths(
                sys_root=base.sys_root,
                proc_root=base.proc_root,
                dev_root=base.dev_root,
                allow_systemctl=False,
                which_fn={"chromium": str(fake_chromium)}.get,
            )
            def _wait_browser_proof(idx: int) -> None:
                if idx != 0:
                    return
                deadline = time.monotonic() + 3.0
                while not browser_proof.is_file() and time.monotonic() < deadline:
                    time.sleep(0.01)

            rep = pb.run_measure(
                paths,
                workloads=["browser-video"],
                video_file=sample_mp4,
                settle_s=0.0,
                duration_s=0.02,
                interval_s=0.02,
                on_sample_hook=_wait_browser_proof,
            )
            wl = rep["workloads"]["browser-video"]
            self.assertEqual(wl["status"], "ok")
            self.assertEqual(wl["mode"], "builtin")
            self.assertEqual(wl["driver"]["browser"], "chromium")
            self.assertTrue(wl["driver"]["url"].startswith("http://127.0.0.1:"))

            proof = json.loads(browser_proof.read_text(encoding="utf-8"))
            self.assertTrue(proof["has_video"])
            self.assertEqual(proof["vid_len"], len(mp4_payload))
            # Temporary browser profile directory must be deleted in finally.
            self.assertFalse(Path(proof["profile"]).exists())

            # Verify explicit --browser-bin resolution and missing-video unsupported path.
            resolved_explicit, explicit_err = pb.select_browser(paths, str(fake_chromium))
            self.assertIsNone(explicit_err)
            self.assertEqual(resolved_explicit, str(fake_chromium))
            rep_no_video = pb.run_measure(
                paths,
                workloads=["browser-video"],
                settle_s=0.0,
                duration_s=0.02,
            )
            self.assertEqual(rep_no_video["workloads"]["browser-video"]["status"], "unsupported")
            self.assertIn("ffmpeg", rep_no_video["workloads"]["browser-video"]["reason"].lower())

            # Verify firefox argv builder uses --no-remote and --profile.
            ff_cmd = pb.build_browser_command("/usr/bin/firefox", Path("/tmp/p"), "http://127.0.0.1:9999/")
            self.assertIn("--no-remote", ff_cmd)
            self.assertIn("--profile", ff_cmd)

    def test_explicit_cmd_remains_backward_compatible_for_command_workloads(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            base = create_synthetic_root(Path(tmp))
            # Even when uinput/players/browsers are absent, --cmd runs identically as before.
            paths = pb.SystemPaths(
                sys_root=base.sys_root,
                proc_root=base.proc_root,
                dev_root=base.dev_root,
                allow_systemctl=False,
                which_fn=lambda _name: None,
            )
            rep = pb.run_measure(
                paths,
                workloads=["scroll"],
                cmd="sleep 10",
                settle_s=0.0,
                duration_s=0.03,
                interval_s=0.02,
            )
            wl = rep["workloads"]["scroll"]
            self.assertEqual(wl["status"], "ok")
            self.assertEqual(wl["mode"], "command")
            self.assertNotIn("driver", wl)


if __name__ == "__main__":
    unittest.main()
