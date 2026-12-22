#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Host-side unit tests for rouge-hil harness, baseline validator, and schema."""

from __future__ import annotations

import copy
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
SCRIPT_PATH = HIL_DIR / "rouge-hil.py"
SCHEMA_PATH = HIL_DIR / "baseline.schema.json"

SPEC = importlib.util.spec_from_file_location("rouge_hil", SCRIPT_PATH)
assert SPEC and SPEC.loader
rouge_hil = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(rouge_hil)


def make_synthetic_baseline() -> dict[str, Any]:
    """Return a purely synthetic baseline fixture with no real hardware data."""
    return {
        "board": "synthetic-arm64",
        "soc": "synthetic-soc",
        "dtb": "dtbs/synthetic/synthetic-arm64.dtb",
        "min_kernel_prefix": "6.12.0-synthetic",
        "expected_cpus_online": "0-7",
        "native_panel_mode": "1920x1080",
        "bootargs": "console=tty0 apple_sep.keystore_only=1 apple_sep.xart_guard=1",
        "usb_gadget_max_boot_s": 30.0,
        "power_budget_w": {
            "display_on_system_max": 10.0,
            "display_on_soc_max": 5.0,
            "dpms_off_system_max": 4.0,
            "dpms_off_soc_max": 2.0,
        },
        "must_suspend_darts": ["synthetic-iommu0"],
        "must_be_off_domains": ["synthetic-media-pd"],
        "expected_pci_ids": ["1234:5678"],
        "expected_input_devices": ["Synthetic Keyboard", "Synthetic Trackpad"],
        "expected_asound_cards": ["SyntheticAudio"],
        "expect_dwc3_int_ep_quirk": False,
        "min_usb4_domains": 1,
        "expect_pmgr_misc_idle": True,
    }


def run_cli(args: list[str], env_overrides: dict[str, str | None] | None = None) -> subprocess.CompletedProcess[str]:
    env = os.environ.copy()
    for var in (
        "ROUGE_HIL_BASELINES_DIR",
        "ROUGE_HIL_AURA_BIN",
        "ROUGE_HIL_PROXY_PYTHON",
        "ROUGE_HIL_AURA_TOOLS",
    ):
        env.pop(var, None)
    if env_overrides:
        for k, v in env_overrides.items():
            if v is None:
                env.pop(k, None)
            else:
                env[k] = v
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT_PATH), *args],
        text=True,
        capture_output=True,
        env=env,
    )


class TestParseKv(unittest.TestCase):
    def test_parses_kv_and_filters_prompts_and_continuations(self) -> None:
        sample = """
        el2-synthetic# echo KERNEL=6.12.0-synthetic
        # IGNORED_COMMENT=1
        echo IGNORED_ECHO=2
        > IGNORED_CONTINUATION=3
        KERNEL=6.12.0-synthetic
        TAINT=0
        PWR_OFF_Total_System_Power=123456
        COMPOSITE=a=b=c
        """
        kv = rouge_hil.parse_kv(sample)
        self.assertEqual(kv["KERNEL"], "6.12.0-synthetic")
        self.assertEqual(kv["TAINT"], "0")
        self.assertEqual(kv["PWR_OFF_Total_System_Power"], "123456")
        self.assertEqual(kv["COMPOSITE"], "a=b=c")
        self.assertNotIn("IGNORED_COMMENT", kv)
        self.assertNotIn("# IGNORED_COMMENT", kv)
        self.assertNotIn("echo IGNORED_ECHO", kv)
        self.assertNotIn("IGNORED_CONTINUATION", kv)
        self.assertNotIn("> IGNORED_CONTINUATION", kv)


class TestValidateBaseline(unittest.TestCase):
    def test_accepts_synthetic_fixture(self) -> None:
        fixture = make_synthetic_baseline()
        self.assertEqual(rouge_hil.validate_baseline(fixture), [])

    def test_rejects_non_object_root(self) -> None:
        errors = rouge_hil.validate_baseline(["not", "a", "dict"])
        self.assertTrue(errors)

    def test_rejects_missing_required_keys(self) -> None:
        for key in rouge_hil.REQUIRED_BASELINE_KEYS:
            with self.subTest(missing_key=key):
                fixture = make_synthetic_baseline()
                del fixture[key]
                errors = rouge_hil.validate_baseline(fixture)
                self.assertTrue(any(key in e for e in errors), f"Expected error for {key}, got {errors}")

        for pkey in rouge_hil.REQUIRED_POWER_BUDGET_KEYS:
            with self.subTest(missing_power_key=pkey):
                fixture = make_synthetic_baseline()
                del fixture["power_budget_w"][pkey]
                errors = rouge_hil.validate_baseline(fixture)
                self.assertTrue(any(pkey in e for e in errors), f"Expected error for {pkey}, got {errors}")

    def test_rejects_destructive_bootargs(self) -> None:
        for bad_bootargs in (
            "console=tty0 apple_sep.xart_guard=1",
            "console=tty0 apple_sep.keystore_only=1",
            "console=tty0 apple_sep.keystore_only=0 apple_sep.xart_guard=1",
            "console=tty0 apple_sep.keystore_only=10 apple_sep.xart_guard=1",
        ):
            with self.subTest(bootargs=bad_bootargs):
                fixture = make_synthetic_baseline()
                fixture["bootargs"] = bad_bootargs
                errors = rouge_hil.validate_baseline(fixture)
                self.assertTrue(errors, f"Expected error for destructive bootargs {bad_bootargs!r}")

    def test_rejects_inverted_power_budgets(self) -> None:
        equal_sys = make_synthetic_baseline()
        equal_sys["power_budget_w"]["dpms_off_system_max"] = equal_sys["power_budget_w"]["display_on_system_max"]
        self.assertTrue(rouge_hil.validate_baseline(equal_sys))

        higher_sys = make_synthetic_baseline()
        higher_sys["power_budget_w"]["dpms_off_system_max"] = 12.0
        self.assertTrue(rouge_hil.validate_baseline(higher_sys))

        higher_soc = make_synthetic_baseline()
        higher_soc["power_budget_w"]["dpms_off_soc_max"] = 6.0
        self.assertTrue(rouge_hil.validate_baseline(higher_soc))

        soc_exceeds_sys = make_synthetic_baseline()
        soc_exceeds_sys["power_budget_w"]["display_on_soc_max"] = 11.0
        self.assertTrue(rouge_hil.validate_baseline(soc_exceeds_sys))

    def test_rejects_non_positive_limits_and_bad_types(self) -> None:
        zero_timeout = make_synthetic_baseline()
        zero_timeout["usb_gadget_max_boot_s"] = 0
        self.assertTrue(rouge_hil.validate_baseline(zero_timeout))

        neg_timeout = make_synthetic_baseline()
        neg_timeout["usb_gadget_max_boot_s"] = -5.0
        self.assertTrue(rouge_hil.validate_baseline(neg_timeout))

        bool_timeout = make_synthetic_baseline()
        bool_timeout["usb_gadget_max_boot_s"] = True
        self.assertTrue(rouge_hil.validate_baseline(bool_timeout))

        neg_power = make_synthetic_baseline()
        neg_power["power_budget_w"]["dpms_off_soc_max"] = 0.0
        self.assertTrue(rouge_hil.validate_baseline(neg_power))

        bad_dtb = make_synthetic_baseline()
        bad_dtb["dtb"] = "/abs/path.dtb"
        self.assertTrue(rouge_hil.validate_baseline(bad_dtb))

        traversal_dtb = make_synthetic_baseline()
        traversal_dtb["dtb"] = "../escape.dtb"
        self.assertTrue(rouge_hil.validate_baseline(traversal_dtb))

        neg_domains = make_synthetic_baseline()
        neg_domains["min_usb4_domains"] = -1
        self.assertTrue(rouge_hil.validate_baseline(neg_domains))

        bad_bool = make_synthetic_baseline()
        bad_bool["expect_pmgr_misc_idle"] = "yes"
        self.assertTrue(rouge_hil.validate_baseline(bad_bool))

        bad_list = make_synthetic_baseline()
        bad_list["expected_pci_ids"] = "1234:5678"
        self.assertTrue(rouge_hil.validate_baseline(bad_list))


class TestCli(unittest.TestCase):
    def test_validate_baseline_cli_passes_on_synthetic_fixture(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            path = Path(tmpdir) / "synthetic-arm64.json"
            path.write_text(json.dumps(make_synthetic_baseline()), encoding="utf-8")
            proc = run_cli(["--validate-baseline", str(path)])
            self.assertEqual(proc.returncode, 0, proc.stderr)
            self.assertIn("Baseline OK", proc.stdout)
            self.assertIn("synthetic-arm64", proc.stdout)

    def test_validate_baseline_cli_fails_on_invalid_fixture(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bad = copy.deepcopy(make_synthetic_baseline())
            bad["bootargs"] = "console=tty0"
            bad["power_budget_w"]["dpms_off_system_max"] = 20.0
            path = Path(tmpdir) / "invalid.json"
            path.write_text(json.dumps(bad), encoding="utf-8")
            proc = run_cli(["--validate-baseline", str(path)])
            self.assertEqual(proc.returncode, 1)
            self.assertIn("apple_sep.keystore_only=1", proc.stderr)
            self.assertIn("dpms_off_system_max", proc.stderr)

    def test_cli_exits_2_when_no_baseline_supplied(self) -> None:
        proc = run_cli([])
        self.assertEqual(proc.returncode, 2)
        self.assertIn("--baseline", proc.stderr)
        self.assertIn("--baselines-dir", proc.stderr)
        self.assertIn("ROUGE_HIL_BASELINES_DIR", proc.stderr)

    def test_cli_exits_2_when_baselines_dir_given_without_board(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            proc = run_cli(["--baselines-dir", tmpdir])
            self.assertEqual(proc.returncode, 2)
            self.assertIn("--board", proc.stderr)

    def test_cli_exits_2_on_unknown_gate(self) -> None:
        proc = run_cli(["--gates", "boot,nonexistent_gate"])
        self.assertEqual(proc.returncode, 2)
        self.assertIn("unknown gate", proc.stderr)


class TestBaselineSchema(unittest.TestCase):
    def test_schema_is_valid_json_and_matches_validator_required_fields(self) -> None:
        schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
        self.assertEqual(schema["$schema"], "https://json-schema.org/draft/2020-12/schema")
        self.assertEqual(schema["type"], "object")
        self.assertEqual(set(schema["required"]), set(rouge_hil.REQUIRED_BASELINE_KEYS))

        pb_schema = schema["properties"]["power_budget_w"]
        self.assertEqual(pb_schema["type"], "object")
        self.assertEqual(set(pb_schema["required"]), set(rouge_hil.REQUIRED_POWER_BUDGET_KEYS))

        fixture = make_synthetic_baseline()
        for key in fixture:
            self.assertIn(key, schema["properties"], f"Schema missing property {key!r}")


if __name__ == "__main__":
    unittest.main()
