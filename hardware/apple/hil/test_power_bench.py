#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 The Rouge Authors
"""Offline unit tests for power-bench.py using purely synthetic sysfs/proc fixtures."""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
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


if __name__ == "__main__":
    unittest.main()
