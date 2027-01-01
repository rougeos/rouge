#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Host-side unit tests for rouge-hil harness, baseline validator, and schema."""

from __future__ import annotations

import copy
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

HIL_DIR = Path(__file__).resolve().parent
SCRIPT_PATH = HIL_DIR / "rouge-hil.py"
SCHEMA_PATH = HIL_DIR / "baseline.schema.json"
MATRIX_DIR = HIL_DIR / "matrix"
SUPPORT_MD_PATH = HIL_DIR / "SUPPORT.md"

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


def _write_file(root: Path, rel: str, content: str = "") -> Path:
    p = root / rel.lstrip("/")
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(content, encoding="utf-8")
    return p


def _write_bytes(root: Path, rel: str, content: bytes) -> Path:
    p = root / rel.lstrip("/")
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_bytes(content)
    return p


def populate_full_synthetic_root(root: Path, dt_compat: bytes = b"apple,j813\x00apple,arm-platform\x00") -> rouge_hil.ProbeEnv:
    """Populate a purely synthetic sysfs/procfs/dev fixture where all 60 automated probes pass."""
    # Boot, CPU, SoC, crypto, MTE, SME, x86 compat
    _write_bytes(root, "/sys/firmware/devicetree/base/compatible", dt_compat)
    (root / "sys/firmware/devicetree/base/chosen").mkdir(parents=True, exist_ok=True)
    _write_file(root, "/sys/devices/system/cpu/online", "0-7\n")
    _write_file(root, "/proc/sys/kernel/tainted", "0\n")
    _write_file(root, "/proc/sys/kernel/user4k", "1\n")
    _write_file(root, "/usr/bin/FEXInterpreter", "")
    _write_file(
        root,
        "/proc/cpuinfo",
        "processor\t: 0\nFeatures\t: fp asimd aes pmull sha1 sha2 mte sme\n"
        "processor\t: 1\nFeatures\t: fp asimd aes pmull sha1 sha2 mte sme\n",
    )
    _write_file(root, "/sys/devices/system/cpu/cpufreq/policy0/scaling_governor", "schedutil\n")
    _write_file(root, "/sys/devices/system/cpu/cpufreq/policy0/scaling_available_governors", "schedutil performance\n")
    _write_file(root, "/sys/devices/system/cpu/cpufreq/policy4/scaling_governor", "schedutil\n")
    _write_file(root, "/sys/devices/system/cpu/cpu0/cpuidle/state0/name", "WFI\n")
    _write_file(root, "/sys/devices/system/cpu/cpu0/cpuidle/state1/name", "cpu-sleep\n")
    (root / "sys/bus/event_source/devices/apple_icestorm_pmu").mkdir(parents=True, exist_ok=True)
    _write_file(root, "/proc/crypto", "name : cbc(aes)\ndriver : apple-aes-cbc\n")
    _write_file(root, "/dev/accel/accel0", "")

    # NVRAM, secure boot, device security
    _write_file(root, "/sys/firmware/efi/efivars/BootOrder-0000", "0100")
    _write_file(root, "/sys/kernel/security/lockdown", "none [integrity] confidentiality\n")
    _write_file(root, "/sys/module/module/parameters/sig_enforce", "Y\n")

    # Display, external display, Display P3, notch, GPU
    _write_file(root, "/sys/class/drm/card0-eDP-1/status", "connected\n")
    _write_file(root, "/sys/class/drm/card0-eDP-1/modes", "2560x1600\n")
    _write_file(root, "/sys/class/drm/card0-eDP-1/notch", "1\n")
    _write_file(root, "/sys/class/drm/card0-eDP-1/colorspace", "Display P3\n")
    _write_file(root, "/usr/share/rouge/color/apple-display-p3.icc", "icc")
    _write_file(root, "/sys/class/backlight/apple-panel-bl/max_brightness", "500\n")
    _write_file(root, "/sys/class/drm/card0-DP-1/status", "connected\n")
    _write_file(root, "/sys/class/drm/card0-DP-1/modes", "3840x2160\n")
    _write_file(root, "/dev/dri/renderD128", "")
    _write_file(root, "/sys/class/drm/renderD128/device/driver", "aurora\n")

    # Networking (Wi-Fi, Wi-Fi 7, AWDL, Bluetooth, Thread)
    (root / "sys/class/net/wld0/wireless").mkdir(parents=True, exist_ok=True)
    _write_file(root, "/sys/class/net/wld0/device/driver", "brcmfmac\n")
    _write_file(root, "/run/rouge/firmware/brcm/synth.bin", "fw")
    _write_file(root, "/sys/class/ieee80211/phy0/eht_cap", "1\n")
    (root / "sys/class/net/awdl0").mkdir(parents=True, exist_ok=True)
    (root / "sys/class/bluetooth/hci0").mkdir(parents=True, exist_ok=True)
    _write_file(root, "/sys/class/bluetooth/hci0/device/driver", "btcentauri\n")
    (root / "sys/class/ieee802154/phy0").mkdir(parents=True, exist_ok=True)

    # Storage & I/O
    _write_file(root, "/sys/class/nvme/nvme0/model", "Synthetic Apple SSD\n")
    _write_file(root, "/sys/class/nvme/nvme0/device/driver", "nvme-apple\n")
    (root / "sys/bus/usb/devices/usb1").mkdir(parents=True, exist_ok=True)
    _write_file(root, "/sys/class/typec/port0/power_role", "[sink] source\n")
    (root / "sys/bus/thunderbolt/devices/domain0").mkdir(parents=True, exist_ok=True)

    # Input, haptics & keyboard backlight
    _write_file(
        root,
        "/proc/bus/input/devices",
        'N: Name="Apple SPI Keyboard"\n'
        'N: Name="Apple SPI Trackpad"\n'
        'N: Name="Apple SPI Trackpad Force Click"\n',
    )
    _write_file(root, "/sys/class/leds/kbd_backlight/max_brightness", "255\n")
    _write_file(root, "/sys/class/leds/kbd_backlight/brightness", "64\n")

    # Power & thermal (including idle-power, sleep wake stats, hibernation, calibrated ALS)
    _write_file(root, "/sys/class/power_supply/macsmc-battery/type", "Battery\n")
    _write_file(root, "/sys/class/power_supply/macsmc-battery/capacity", "85\n")
    _write_file(root, "/sys/class/power_supply/macsmc-battery/status", "Discharging\n")
    _write_file(root, "/sys/class/leds/macsmc-magsafe/brightness", "1\n")
    _write_file(root, "/sys/class/hwmon/hwmon0/name", "macsmc_hwmon\n")
    _write_file(root, "/sys/class/hwmon/hwmon0/power1_label", "Total System Power\n")
    _write_file(root, "/sys/class/hwmon/hwmon0/power1_input", "3200000\n")
    _write_file(root, "/sys/bus/platform/drivers/apple-dart/synthetic-iommu0/power/runtime_status", "suspended\n")
    _write_file(root, "/sys/kernel/debug/apple-pmgr-misc-0/state", "tier=idle\n")
    _write_file(root, "/sys/class/thermal/thermal_zone0/temp", "42000\n")
    _write_file(root, "/sys/firmware/acpi/platform_profile", "balanced\n")
    _write_file(root, "/sys/bus/iio/devices/iio:device0/name", "apple-aop-als\n")
    _write_file(root, "/sys/bus/iio/devices/iio:device0/in_illuminance_input", "420\n")
    _write_file(root, "/sys/power/mem_sleep", "s2idle [deep]\n")
    _write_file(root, "/sys/power/suspend_stats/success", "3\n")
    _write_file(root, "/sys/power/suspend_stats/fail", "0\n")
    _write_file(root, "/sys/power/state", "freeze mem disk\n")
    _write_file(
        root,
        "/proc/swaps",
        "Filename\t\tType\t\tSize\tUsed\tPriority\n"
        "/dev/nvme0n1p4\tpartition\t16777212\t0\t-2\n",
    )
    _write_file(root, "/sys/power/resume", "259:4\n")

    # Security / SEP / Touch ID / NFC
    _write_file(root, "/dev/sep-key", "")
    _write_file(root, "/dev/hwrng", "")
    _write_file(root, "/usr/libexec/rouge/variants/apple/machine-secret", "")
    _write_file(root, "/dev/sep-bio", "")
    (root / "sys/class/nfc/nfc0").mkdir(parents=True, exist_ok=True)

    # Audio & Phase 2 acoustic speaker DSP tuning
    _write_file(root, "/proc/asound/cards", " 0 [AppleAudio     ]: snd-soc-macaudio - Synthetic MacBook Air\n")
    _write_file(root, "/proc/asound/pcm", "00-00: Speakers : playback 1\n00-01: Built-in Mic : capture 1\n")
    _write_file(root, "/usr/share/rouge/audio-dsp/profiles/synthetic.toml", "[tuning]\nfilter = \"biquad\"\n")

    # Camera & media
    _write_file(root, "/sys/class/video4linux/video0/name", "apple-isp\n")
    _write_file(root, "/sys/class/video4linux/video1/name", "apple-avd decoder\n")
    _write_file(root, "/sys/class/video4linux/video2/name", "apple-ave encoder\n")
    _write_file(root, "/sys/class/video4linux/video3/name", "apple-prores\n")
    _write_file(root, "/sys/class/video4linux/video4/name", "apple-jpeg\n")
    _write_file(root, "/sys/class/video4linux/video5/name", "apple-scaler\n")
    _write_file(root, "/sys/class/drm/card0/capture_privacy_indicator", "0\n")
    _write_file(root, "/usr/lib64/dri/v4l2_request_drv_video.so", "")

    def mock_runner(cmd: list[str]) -> tuple[int, str, str]:
        if cmd == ["vulkaninfo", "--summary"]:
            return (0, "deviceName = Apple M5 (Synthetic)\n", "")
        if cmd == ["vulkaninfo"]:
            return (
                0,
                "VK_KHR_ray_tracing_pipeline\nVK_EXT_mesh_shader\nVK_KHR_cooperative_matrix\n",
                "",
            )
        if cmd == ["drm_info"]:
            return (0, "CRTC 0: CTM GAMMA_LUT\nConnector eDP-1: Colorspace=Display P3\n", "")
        if cmd == ["wayland-info"]:
            return (0, "interface: 'wp_color_manager_v1', version: 1\n", "")
        if cmd == ["systemctl", "is-active", "rouge-apple-biometrics.socket"]:
            return (0, "active\n", "")
        if cmd == ["systemctl", "is-active", "rouge-audio-dsp"]:
            return (0, "active\n", "")
        if cmd == ["systemctl", "is-active", "rouge-auto-brightness"]:
            return (0, "active\n", "")
        if cmd == ["systemctl", "is-active", "rouge-camera-pipeline"]:
            return (0, "active\n", "")
        if cmd == ["amixer", "controls"]:
            return (0, "numid=1,iface=CARD,name='Headphone Jack'\n", "")
        if cmd == ["vainfo"]:
            return (0, "VAProfileH264Main\nVAProfileHEVCMain\nVAProfileAV1Profile0\n", "")
        if len(cmd) == 2 and cmd[1] == "probe" and cmd[0].endswith("machine-secret"):
            return (0, "", "")
        return (127, "", "not mocked")

    return rouge_hil.ProbeEnv(
        root=root,
        uname_release="7.4.0-rouge-synthetic",
        command_runner=mock_runner,
    )


class TestMatrixIntegrity(unittest.TestCase):
    def test_repo_matrix_validates_with_zero_errors(self) -> None:
        errors = rouge_hil.validate_matrix(MATRIX_DIR)
        self.assertEqual(errors, [])

    def test_exact_m1_and_m5_feature_counts_and_membership(self) -> None:
        features_data, boards_data, statuses = rouge_hil.load_matrix(MATRIX_DIR)
        self.assertEqual(len(features_data["categories"]), 11)
        self.assertEqual(len(features_data["features"]), 69)

        manual_feats = [f["id"] for f in features_data["features"] if f["probe"] == "manual"]
        auto_feats = [f["id"] for f in features_data["features"] if f["probe"] != "manual"]
        self.assertEqual(len(auto_feats), 60)
        self.assertEqual(len(manual_feats), 9)
        self.assertEqual(len(rouge_hil.MATRIX_PROBES), 60)

        boards_by_id = {b["id"]: b for b in boards_data["boards"]}
        self.assertIn("j313", boards_by_id)
        self.assertIn("j813", boards_by_id)

        j313_feats = set(boards_by_id["j313"]["features"])
        j813_feats = set(boards_by_id["j813"]["features"])
        self.assertEqual(len(j313_feats), 58)
        self.assertEqual(len(j813_feats), 69)
        self.assertTrue(j313_feats.issubset(j813_feats))

        m5_only = j813_feats - j313_feats
        self.assertEqual(
            m5_only,
            {
                "av1",
                "center-stage",
                "gpu-neural",
                "gpu-rt-mesh",
                "magsafe",
                "mte",
                "notch",
                "prores",
                "sme",
                "thread",
                "wifi7",
            },
        )
        self.assertEqual(set(statuses["j313"]["features"].keys()), j313_feats)
        self.assertEqual(set(statuses["j813"]["features"].keys()), j813_feats)

    def test_every_registered_probe_is_used_and_all_feature_probes_exist(self) -> None:
        features_data, _, _ = rouge_hil.load_matrix(MATRIX_DIR)
        referenced = {f["probe"] for f in features_data["features"] if f["probe"] != "manual"}
        registered = set(rouge_hil.MATRIX_PROBES.keys())
        self.assertEqual(referenced, registered)

    def test_status_files_contain_no_local_paths_or_private_ips(self) -> None:
        for path in sorted((MATRIX_DIR / "status").glob("*.json")):
            text = path.read_text(encoding="utf-8")
            self.assertNotIn("/Users/", text)
            self.assertNotIn("/home/", text)
            self.assertIsNone(re.search(r"\b\d{1,3}(?:\.\d{1,3}){3}\b", text))

    def test_rendered_support_md_matches_matrix_deterministically(self) -> None:
        self.assertTrue(SUPPORT_MD_PATH.is_file())
        rendered = rouge_hil.render_support_markdown(MATRIX_DIR)
        self.assertEqual(SUPPORT_MD_PATH.read_text(encoding="utf-8"), rendered)

    def test_validate_matrix_rejects_broken_entries(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp_matrix = Path(tmpdir) / "matrix"
            shutil.copytree(MATRIX_DIR, tmp_matrix)

            # Corrupt a feature probe name, a board feature reference, and a status state.
            feat_path = tmp_matrix / "features.json"
            feats = json.loads(feat_path.read_text(encoding="utf-8"))
            feats["features"][0]["probe"] = "nonexistent_probe"
            feat_path.write_text(json.dumps(feats), encoding="utf-8")

            board_path = tmp_matrix / "boards.json"
            boards = json.loads(board_path.read_text(encoding="utf-8"))
            boards["boards"][0]["features"].append("unknown-feature")
            board_path.write_text(json.dumps(boards), encoding="utf-8")

            st_path = tmp_matrix / "status" / "j313.json"
            st = json.loads(st_path.read_text(encoding="utf-8"))
            st["features"]["boot"]["state"] = "bogus"
            st_path.write_text(json.dumps(st), encoding="utf-8")

            errors = rouge_hil.validate_matrix(tmp_matrix)
            self.assertTrue(any("nonexistent_probe" in e for e in errors), errors)
            self.assertTrue(any("unknown-feature" in e for e in errors), errors)
            self.assertTrue(any("invalid state 'bogus'" in e for e in errors), errors)


class TestMatrixProbes(unittest.TestCase):
    def test_all_60_probes_pass_against_full_synthetic_fixture(self) -> None:
        self.assertEqual(len(rouge_hil.MATRIX_PROBES), 60)
        with tempfile.TemporaryDirectory() as tmpdir:
            env = populate_full_synthetic_root(Path(tmpdir))
            for probe_name, probe_fn in sorted(rouge_hil.MATRIX_PROBES.items()):
                with self.subTest(probe=probe_name):
                    outcome = probe_fn(env)
                    self.assertEqual(
                        outcome.state,
                        "pass",
                        f"Probe {probe_name!r} expected pass, got {outcome.state}: {outcome.evidence}",
                    )
                    self.assertTrue(outcome.evidence.strip())

    def test_all_60_probes_fail_against_empty_synthetic_root(self) -> None:
        self.assertEqual(len(rouge_hil.MATRIX_PROBES), 60)
        with tempfile.TemporaryDirectory() as tmpdir:
            env = rouge_hil.ProbeEnv(
                root=Path(tmpdir),
                uname_release="7.4.0-empty",
                command_runner=lambda cmd: (127, "", "unavailable"),
            )
            for probe_name, probe_fn in sorted(rouge_hil.MATRIX_PROBES.items()):
                with self.subTest(probe=probe_name):
                    outcome = probe_fn(env)
                    self.assertEqual(
                        outcome.state,
                        "fail",
                        f"Probe {probe_name!r} expected fail on empty root, got {outcome.state}: {outcome.evidence}",
                    )

    def test_tightened_probes_reject_sysfs_presence_only(self) -> None:
        # 1) sensors_aop: iio device present without readable numeric channel -> partial
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["sensors_aop"](env).state, "fail")

            _write_file(root, "/sys/bus/iio/devices/iio:device0/name", "aop-sensors-als\n")
            _write_file(root, "/sys/bus/iio/devices/iio:device0/in_illuminance_input", "")
            partial_res = rouge_hil.MATRIX_PROBES["sensors_aop"](env)
            self.assertEqual(partial_res.state, "partial")
            self.assertEqual(
                partial_res.evidence,
                "iio device present (aop-sensors-als) but channels unreadable/ENODATA — calibration missing",
            )

            # Non-numeric garbage still returns partial
            _write_file(root, "/sys/bus/iio/devices/iio:device0/in_illuminance_input", "ENODATA\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["sensors_aop"](env).state, "partial")

            # Valid numeric in_intensity_*_raw passes
            _write_file(root, "/sys/bus/iio/devices/iio:device0/in_intensity_both_raw", "1234\n")
            pass_int = rouge_hil.MATRIX_PROBES["sensors_aop"](env)
            self.assertEqual(pass_int.state, "pass")
            self.assertIn("in_intensity_both_raw=1234", pass_int.evidence)

            # Valid numeric in_illuminance_input passes
            _write_file(root, "/sys/bus/iio/devices/iio:device0/in_illuminance_input", "87.5\n")
            pass_lux = rouge_hil.MATRIX_PROBES["sensors_aop"](env)
            self.assertEqual(pass_lux.state, "pass")
            self.assertIn("in_illuminance_input=87.5", pass_lux.evidence)

        # 2) s2idle & deep_sleep: require suspend_stats/success >= 1 with fail == 0
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["s2idle"](env).state, "fail")
            self.assertEqual(rouge_hil.MATRIX_PROBES["deep_sleep"](env).state, "fail")

            # Advertised in mem_sleep with no suspend_stats -> partial
            _write_file(root, "/sys/power/mem_sleep", "s2idle [deep]\n")
            for name in ("s2idle", "deep_sleep"):
                res = rouge_hil.MATRIX_PROBES[name](env)
                self.assertEqual(res.state, "partial")
                self.assertIn("advertised in mem_sleep, no verified wake cycle on this boot", res.evidence)

            # suspend_stats/success == 0 -> partial
            _write_file(root, "/sys/power/suspend_stats/success", "0\n")
            _write_file(root, "/sys/power/suspend_stats/fail", "0\n")
            for name in ("s2idle", "deep_sleep"):
                res = rouge_hil.MATRIX_PROBES[name](env)
                self.assertEqual(res.state, "partial")
                self.assertIn("advertised in mem_sleep, no verified wake cycle on this boot", res.evidence)

            # suspend_stats/success >= 1 but fail > 0 -> partial
            _write_file(root, "/sys/power/suspend_stats/success", "2\n")
            _write_file(root, "/sys/power/suspend_stats/fail", "1\n")
            for name in ("s2idle", "deep_sleep"):
                self.assertEqual(rouge_hil.MATRIX_PROBES[name](env).state, "partial")

            # suspend_stats/success >= 1 and fail == 0 -> pass
            _write_file(root, "/sys/power/suspend_stats/fail", "0\n")
            for name in ("s2idle", "deep_sleep"):
                self.assertEqual(rouge_hil.MATRIX_PROBES[name](env).state, "pass")

        # 2b) power_profiles: rouge-power-modes active + platform-profile class -> pass
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            _write_file(root, "/sys/class/platform-profile/platform-profile-0/profile", "balanced\n")
            env = rouge_hil.ProbeEnv(
                root=root,
                command_runner=lambda cmd: (0, "active\n", "") if cmd == ["systemctl", "is-active", "rouge-power-modes.service"] else (127, "", ""),
            )
            res = rouge_hil.MATRIX_PROBES["power_profiles"](env)
            self.assertEqual(res.state, "pass")
            self.assertEqual(res.evidence, "rouge-power-modes=active, platform_profile=balanced")

        # 3) kbd_backlight remains hardware LED check
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["kbd_backlight"](env).state, "fail")
            _write_file(root, "/sys/class/leds/kbd_backlight/max_brightness", "0\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["kbd_backlight"](env).state, "fail")
            _write_file(root, "/sys/class/leds/kbd_backlight/max_brightness", "255\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["kbd_backlight"](env).state, "pass")

    def test_nine_new_rouge_native_probes_pass_partial_fail(self) -> None:
        # 1) idle_power
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["idle_power"](env).state, "fail")
            _write_file(root, "/sys/class/hwmon/hwmon0/name", "macsmc_hwmon\n")
            _write_file(root, "/sys/class/hwmon/hwmon0/power1_input", "3500000\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["idle_power"](env).state, "partial")
            _write_file(root, "/sys/bus/platform/drivers/apple-dart/dart0/power/runtime_status", "suspended\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["idle_power"](env).state, "pass")

        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            _write_file(root, "/sys/class/hwmon/hwmon0/name", "macsmc_hwmon\n")
            _write_file(root, "/sys/class/hwmon/hwmon0/power1_input", "2900000\n")
            _write_file(root, "/sys/kernel/debug/apple-pmgr-misc-0/state", "tier=idle\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["idle_power"](env).state, "pass")

        # 2) hibernation
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            _write_file(root, "/sys/power/state", "freeze mem\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["hibernation"](env).state, "fail")
            _write_file(root, "/sys/power/state", "freeze mem disk\n")
            _write_file(root, "/proc/swaps", "Filename\t\tType\t\tSize\tUsed\tPriority\n")
            _write_file(root, "/sys/power/resume", "0:0\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["hibernation"](env).state, "partial")
            _write_file(root, "/proc/cmdline", "quiet resume=/dev/nvme0n1p4\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["hibernation"](env).state, "pass")

        # 3) display_p3
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["display_p3"](env).state, "fail")
            _write_file(root, "/sys/class/drm/card0-eDP-1/status", "connected\n")
            _write_file(root, "/sys/class/drm/card0-eDP-1/modes", "2560x1600\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["display_p3"](env).state, "partial")
            cm_env = rouge_hil.ProbeEnv(
                root=root,
                command_runner=lambda cmd: (0, "CTM\nGAMMA_LUT\n", "")
                if cmd == ["drm_info"]
                else ((0, "wp_color_manager_v1\n", "") if cmd == ["wayland-info"] else (127, "", "")),
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["display_p3"](cm_env).state, "pass")

        # 4) auto_brightness
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            inactive_env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (3, "inactive\n", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["auto_brightness"](inactive_env).state, "fail")
            _write_file(root, "/sys/class/leds/kbd_backlight/max_brightness", "255\n")
            _write_file(root, "/sys/bus/iio/devices/iio:device0/name", "aop-sensors-als\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["auto_brightness"](inactive_env).state, "partial")

            active_env = rouge_hil.ProbeEnv(
                root=root,
                command_runner=lambda cmd: (0, "active\n", "")
                if cmd == ["systemctl", "is-active", "rouge-kbd-light"]
                else (3, "inactive\n", ""),
            )
            # Active service but ALS unreadable -> still partial
            self.assertEqual(rouge_hil.MATRIX_PROBES["auto_brightness"](active_env).state, "partial")
            _write_file(root, "/sys/bus/iio/devices/iio:device0/in_illuminance_input", "310\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["auto_brightness"](active_env).state, "pass")

        # 5) speaker_dsp_tuning
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            inactive_env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (3, "inactive\n", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["speaker_dsp_tuning"](inactive_env).state, "fail")
            _write_file(root, "/proc/asound/cards", " 0 [AppleAudio]: snd-soc-macaudio\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["speaker_dsp_tuning"](inactive_env).state, "partial")

            active_env = rouge_hil.ProbeEnv(
                root=root,
                command_runner=lambda cmd: (0, "active\n", "")
                if cmd == ["systemctl", "is-active", "rouge-audio-dsp"]
                else (127, "", ""),
            )
            # Stock PipeWire example filter-chain (e.g. demonic.conf) must NOT false-positive
            _write_file(root, "/usr/share/pipewire/filter-chain/demonic.conf", "filter-chain biquad example\n")
            res_stock = rouge_hil.MATRIX_PROBES["speaker_dsp_tuning"](active_env)
            self.assertEqual(res_stock.state, "partial")
            self.assertNotIn("demonic.conf", res_stock.evidence)
            # Active safety-only Stage 1 JSON profile (no acoustic EQ/FIR tuning) -> partial
            _write_file(
                root,
                "/usr/share/rouge/variants/apple/audio-dsp/j313.json",
                '{"kernel_guard":{"crossover_control":"Speaker Protection Crossover"}}\n',
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["speaker_dsp_tuning"](active_env).state, "partial")
            # Phase 2 acoustic JSON profile with biquad/FIR tuning -> pass
            _write_file(
                root,
                "/usr/share/rouge/variants/apple/audio-dsp/j313.json",
                '{"tuning":{"biquad":[{"f0":120}]}}\n',
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["speaker_dsp_tuning"](active_env).state, "pass")
            # Phase 2 rouge-audio-dsp JSON profile with top-level dsp block -> pass
            _write_file(
                root,
                "/usr/share/rouge/variants/apple/audio-dsp/j313.json",
                '{"dsp":{"excursion_hp_hz":140,"eq":[{"kind":"peaking","freq_hz":250,"q":1.2,"gain_db":-2.0}]}}\n',
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["speaker_dsp_tuning"](active_env).state, "pass")
            # Real shipped j313.json (limiter.dsp schema) -> pass
            shipped_j313 = (
                Path(__file__).resolve().parents[3]
                / "os"
                / "files"
                / "variants"
                / "apple"
                / "audio-dsp"
                / "j313.json"
            ).read_text(encoding="utf-8")
            _write_file(
                root,
                "/usr/share/rouge/variants/apple/audio-dsp/j313.json",
                shipped_j313,
            )
            res_shipped = rouge_hil.MATRIX_PROBES["speaker_dsp_tuning"](active_env)
            self.assertEqual(res_shipped.state, "pass")
            self.assertIn("profile=j313.json", res_shipped.evidence)

        # 6) webcam_pipeline
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            inactive_env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (3, "inactive\n", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["webcam_pipeline"](inactive_env).state, "fail")
            _write_file(root, "/sys/class/video4linux/video0/name", "apple-isp\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["webcam_pipeline"](inactive_env).state, "partial")
            active_env = rouge_hil.ProbeEnv(
                root=root,
                command_runner=lambda cmd: (0, "active\n", "")
                if cmd == ["systemctl", "is-active", "rouge-camera-pipeline"]
                else (127, "", ""),
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["webcam_pipeline"](active_env).state, "pass")
            isp_fw_env = rouge_hil.ProbeEnv(
                root=root,
                command_runner=lambda cmd: (0, "active\n", "")
                if cmd == ["systemctl", "is-active", "rouge-apple-fwextract-isp.service"]
                else (3, "inactive\n", ""),
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["webcam_pipeline"](isp_fw_env).state, "partial")
            _write_file(root, "/run/rouge-apple-firmware/firmware/apple/isp_1820_01XX.dat", "tuned\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["webcam_pipeline"](isp_fw_env).state, "pass")

        # 7) haptics_palm
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["haptics_palm"](env).state, "fail")
            _write_file(root, "/proc/bus/input/devices", 'N: Name="Apple SPI Trackpad"\n')
            self.assertEqual(rouge_hil.MATRIX_PROBES["haptics_palm"](env).state, "partial")
            (root / "sys/module/hid_apple_mtp_haptic").mkdir(parents=True, exist_ok=True)
            self.assertEqual(rouge_hil.MATRIX_PROBES["haptics_palm"](env).state, "pass")

        # 8) awdl
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["awdl"](env).state, "fail")
            (root / "sys/class/net/wld0/wireless").mkdir(parents=True, exist_ok=True)
            _write_file(root, "/sys/class/net/wld0/device/driver", "brcmfmac\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["awdl"](env).state, "partial")
            _write_file(root, "/sys/module/brcmfmac/parameters/awdl", "1\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["awdl"](env).state, "pass")

        # 9) x86_compat
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            self.assertEqual(rouge_hil.MATRIX_PROBES["x86_compat"](env).state, "fail")
            _write_file(root, "/proc/sys/kernel/user4k", "1\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["x86_compat"](env).state, "partial")
            _write_file(root, "/usr/bin/FEXInterpreter", "")
            self.assertEqual(rouge_hil.MATRIX_PROBES["x86_compat"](env).state, "pass")

        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(root=root, command_runner=lambda cmd: (127, "", ""))
            _write_file(root, "/usr/bin/FEXInterpreter", "")
            self.assertEqual(rouge_hil.MATRIX_PROBES["x86_compat"](env).state, "partial")
            _write_file(root, "/proc/cmdline", "quiet user4k=1\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["x86_compat"](env).state, "pass")

    def test_partial_and_untested_probe_states(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            env = rouge_hil.ProbeEnv(
                root=root,
                uname_release="7.4.0-partial",
                command_runner=lambda cmd: (3, "inactive\n", ""),
            )

            # Non-allowlisted taint (4096 = OOT) -> partial; bit 2 (4 = CPU_OUT_OF_SPEC) -> pass
            _write_file(root, "/sys/devices/system/cpu/online", "0-7\n")
            _write_file(root, "/proc/sys/kernel/tainted", "4096\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["boot"](env).state, "partial")
            self.assertEqual(rouge_hil.MATRIX_PROBES["device_security"](env).state, "fail")
            _write_file(root, "/proc/sys/kernel/tainted", "4\n")
            _write_file(root, "/sys/kernel/security/lockdown", "none [integrity] confidentiality\n")
            _write_file(root, "/sys/module/module/parameters/sig_enforce", "Y\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["boot"](env).state, "pass")
            self.assertEqual(rouge_hil.MATRIX_PROBES["device_security"](env).state, "pass")

            # Direct-boot nvmem/mtd NVRAM, idle dwc3-apple USB, UDC gadget USB, and jack input headphones -> pass
            (root / "sys/bus/nvmem/devices/mtd0").mkdir(parents=True, exist_ok=True)
            self.assertEqual(rouge_hil.MATRIX_PROBES["nvram"](env).state, "pass")
            # Control files alone under dwc3-apple must NOT count as a bound USB controller
            _write_file(root, "/sys/bus/platform/drivers/dwc3-apple/bind", "")
            _write_file(root, "/sys/bus/platform/drivers/dwc3-apple/uevent", "")
            self.assertEqual(rouge_hil.MATRIX_PROBES["usb"](env).state, "fail")
            (root / "sys/bus/platform/drivers/dwc3-apple/382280000.usb").mkdir(parents=True, exist_ok=True)
            usb_idle = rouge_hil.MATRIX_PROBES["usb"](env)
            self.assertEqual(usb_idle.state, "pass")
            self.assertIn("dwc3-apple", usb_idle.evidence.lower().replace("apple dwc3", "dwc3-apple"))
            (root / "sys/class/udc/382280000.usb").mkdir(parents=True, exist_ok=True)
            self.assertEqual(rouge_hil.MATRIX_PROBES["usb"](env).state, "pass")
            _write_file(
                root,
                "/proc/asound/cards",
                " 0 [AppleJ313Mic]: aop_audio - Microphones\n 1 [AppleJ313]: macaudio - MacBook Air\n",
            )
            _write_file(root, "/sys/class/input/event4/device/name", "MacBook Air J313 Headphone Jack\n")
            hp = rouge_hil.MATRIX_PROBES["headphones"](env)
            self.assertEqual(hp.state, "pass")
            self.assertIn("macaudio", hp.evidence)

            # Display without backlight -> partial
            _write_file(root, "/sys/class/drm/card0-eDP-1/status", "connected\n")
            _write_file(root, "/sys/class/drm/card0-eDP-1/modes", "2560x1600\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["display"](env).state, "partial")

            # External connector present but disconnected -> untested
            _write_file(root, "/sys/class/drm/card0-DP-1/status", "disconnected\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["ext_display"](env).state, "untested")

            # Software llvmpipe GPU -> partial
            _write_file(root, "/dev/dri/renderD128", "")
            sw_env = rouge_hil.ProbeEnv(
                root=root,
                uname_release="7.4.0-partial",
                command_runner=lambda cmd: (0, "deviceName = llvmpipe (LLVM)\n", "")
                if cmd == ["vulkaninfo", "--summary"]
                else (127, "", ""),
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["gpu"](sw_env).state, "partial")

            # Input with keyboard only -> partial
            _write_file(root, "/proc/bus/input/devices", 'N: Name="Apple SPI Keyboard"\n')
            self.assertEqual(rouge_hil.MATRIX_PROBES["input"](env).state, "partial")

            # Touch ID device present without active Varlink socket -> partial; with socket -> pass
            _write_file(root, "/dev/sep-bio", "")
            self.assertEqual(rouge_hil.MATRIX_PROBES["touchid_internal"](env).state, "partial")
            bio_env = rouge_hil.ProbeEnv(
                root=root,
                command_runner=lambda cmd: (0, "active\n", "")
                if cmd == ["systemctl", "is-active", "rouge-apple-biometrics.socket"]
                else (3, "inactive\n", ""),
            )
            self.assertEqual(rouge_hil.MATRIX_PROBES["touchid_internal"](bio_env).state, "pass")

            # Speakers card present without active rouge-audio-dsp -> partial
            _write_file(root, "/proc/asound/cards", " 0 [AppleAudio]: snd-soc-macaudio\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["speakers"](env).state, "partial")

            # Video decoder present without VA-API driver -> partial
            _write_file(root, "/sys/class/video4linux/video0/name", "apple-avd\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["video"](env).state, "partial")

            # cpufreq with performance governor -> partial; 1 cpuidle state -> partial
            _write_file(root, "/sys/devices/system/cpu/cpufreq/policy0/scaling_governor", "performance\n")
            _write_file(root, "/sys/devices/system/cpu/cpu0/cpuidle/state0/name", "WFI\n")
            self.assertEqual(rouge_hil.MATRIX_PROBES["cpufreq"](env).state, "partial")
            self.assertEqual(rouge_hil.MATRIX_PROBES["cpuidle"](env).state, "partial")


class TestMatrixWorkflowAndCli(unittest.TestCase):
    def test_dt_board_auto_detection(self) -> None:
        _, boards_data, _ = rouge_hil.load_matrix(MATRIX_DIR)
        with tempfile.TemporaryDirectory() as tmpdir:
            root = Path(tmpdir)
            _write_bytes(root, "/sys/firmware/devicetree/base/compatible", b"apple,j313\x00apple,t8103\x00")
            self.assertEqual(rouge_hil.detect_board_from_dt(rouge_hil.ProbeEnv(root=root), boards_data), "j313")

            _write_bytes(root, "/sys/firmware/devicetree/base/compatible", b"apple,j813\x00apple,arm-platform\x00")
            self.assertEqual(rouge_hil.detect_board_from_dt(rouge_hil.ProbeEnv(root=root), boards_data), "j813")

            _write_bytes(root, "/sys/firmware/devicetree/base/compatible", b"vendor,unknown-board\x00")
            self.assertIsNone(rouge_hil.detect_board_from_dt(rouge_hil.ProbeEnv(root=root), boards_data))

    def test_sweep_update_status_and_deterministic_support_render(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)
            tmp_matrix = tmp / "matrix"
            shutil.copytree(MATRIX_DIR, tmp_matrix)

            # Reset synthetic copy of j313 status to untested so test is independent of live repo progress.
            j313_path = tmp_matrix / "status" / "j313.json"
            j313_reset = json.loads(j313_path.read_text(encoding="utf-8"))
            for feat in j313_reset["features"].values():
                feat["state"] = "untested"
                feat["evidence"] = None
            j313_path.write_text(json.dumps(j313_reset, indent=2) + "\n", encoding="utf-8")

            sysfs_root = tmp / "sysroot"
            env = populate_full_synthetic_root(sysfs_root, dt_compat=b"apple,j313\x00apple,t8103\x00")

            receipt = rouge_hil.run_matrix_sweep(
                env=env,
                matrix_dir=tmp_matrix,
                board=None,
                image_commit="abc1234",
                timestamp_utc="2026-12-23T05:00:00Z",
            )
            self.assertEqual(receipt["board"], "j313")
            self.assertEqual(receipt["summary"]["applicable"], 58)
            self.assertEqual(receipt["summary"]["probed"], 49)
            self.assertEqual(receipt["summary"]["manual"], 9)
            self.assertEqual(receipt["summary"]["pass"], 49)
            self.assertEqual(receipt["summary"]["fail"], 0)

            rouge_hil.apply_receipt_to_status(tmp_matrix, receipt)

            # Manual features must remain untested after automated sweep.
            status_j313 = json.loads((tmp_matrix / "status" / "j313.json").read_text(encoding="utf-8"))
            self.assertEqual(status_j313["features"]["boot"]["state"], "pass")
            self.assertIsNone(status_j313["features"]["boot"]["task"])
            self.assertEqual(status_j313["features"]["reboot"]["state"], "untested")

            # Manually mark reboot pass via update_feature_status.
            rouge_hil.update_feature_status(
                matrix_dir=tmp_matrix,
                board="j313",
                feature_id="reboot",
                state="pass",
                evidence="Clean SMC reboot verified on bare-metal M1.",
            )

            md1 = rouge_hil.render_support_markdown(tmp_matrix)
            md2 = rouge_hil.render_support_markdown(tmp_matrix)
            self.assertEqual(md1, md2)
            self.assertIn("50 / 58", md1)
            self.assertIn("86.2%", md1)
            self.assertIn("`7.4.0-rouge-synthetic` (`abc1234`)", md1)
            self.assertIn("### `j313` — MacBook Air 13\" (M1) (8 remaining)", md1)
            self.assertEqual(rouge_hil.validate_matrix(tmp_matrix), [])

    def test_matrix_cli_subcommands_end_to_end(self) -> None:
        proc_val = run_cli(["validate-matrix"])
        self.assertEqual(proc_val.returncode, 0, proc_val.stderr)
        self.assertIn("69 features", proc_val.stdout)

        proc_chk = run_cli(["render-support", "--check"])
        self.assertEqual(proc_chk.returncode, 0, proc_chk.stderr)

        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)
            tmp_matrix = tmp / "matrix"
            shutil.copytree(MATRIX_DIR, tmp_matrix)

            # Reset synthetic copy of j313 status to untested so test is independent of live repo progress.
            j313_path = tmp_matrix / "status" / "j313.json"
            j313_reset = json.loads(j313_path.read_text(encoding="utf-8"))
            for feat in j313_reset["features"].values():
                feat["state"] = "untested"
                feat["evidence"] = None
            j313_path.write_text(json.dumps(j313_reset, indent=2) + "\n", encoding="utf-8")
            sysfs_root = tmp / "sysroot"
            populate_full_synthetic_root(sysfs_root, dt_compat=b"apple,j313\x00")
            receipt_path = tmp / "receipt.json"
            support_out = tmp / "SUPPORT.md"

            # Exercise `--matrix` alias as well as `matrix-update` and `render-support --check`.
            proc_sweep = run_cli([
                "--matrix",
                "--matrix-dir", str(tmp_matrix),
                "--root", str(sysfs_root),
                "--kernel-release", "7.4.0-test",
                "--receipt", str(receipt_path),
                "--json",
            ])
            self.assertEqual(proc_sweep.returncode, 0, proc_sweep.stderr)
            parsed = json.loads(proc_sweep.stdout)
            self.assertEqual(parsed["board"], "j313")
            self.assertTrue(receipt_path.is_file())

            proc_upd = run_cli([
                "matrix-update",
                "--matrix-dir", str(tmp_matrix),
                "--receipt", str(receipt_path),
                "--image-commit", "deadbee",
                "--render-support", str(support_out),
            ])
            self.assertEqual(proc_upd.returncode, 0, proc_upd.stderr)
            self.assertTrue(support_out.is_file())
            self.assertIn("deadbee", support_out.read_text(encoding="utf-8"))

            proc_verify = run_cli([
                "render-support",
                "--matrix-dir", str(tmp_matrix),
                "--output", str(support_out),
                "--check",
            ])
            self.assertEqual(proc_verify.returncode, 0, proc_verify.stderr)


if __name__ == "__main__":
    unittest.main()
