#!/usr/bin/python3 -IB
# SPDX-License-Identifier: GPL-3.0-only
"""CLI entrypoint for Rouge Apple Silicon per-machine vendor firmware extractor."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import signal
import sys
from typing import NoReturn

sys.dont_write_bytecode = True

_HERE = os.path.dirname(os.path.realpath(__file__))
_INSTALLED_LIB = "/usr/lib/rouge/variants/apple/fwextract"
if os.path.isfile(os.path.join(_HERE, "fwextract.py")):
    sys.path.insert(0, _HERE)
elif os.path.isdir(_INSTALLED_LIB):
    sys.path.insert(0, _INSTALLED_LIB)

from apfs import APFSError
from fwextract import (
    DEFAULT_ALS_CAL_SOURCE,
    DEFAULT_ALS_MANIFEST_PATH,
    DEFAULT_DEV_ROOT,
    DEFAULT_DT_ROOT,
    DEFAULT_MANIFEST_PATH,
    DEFAULT_OUTPUT_DIR,
    DEFAULT_SEALED_FIRMWARE_DIR,
    DEFAULT_SYS_ROOT,
    EXIT_ERROR,
    EXIT_OK,
    EXIT_PARTIAL,
    EXIT_USAGE,
    EXTRACTABLE_SUBSYSTEMS,
    ExtractError,
    TerminationRequested,
    VALID_SOURCES,
    run_extraction,
    stage_als_calibration,
)
from img4 import DERError


class _FwExtractArgumentParser(argparse.ArgumentParser):
    """ArgumentParser that exits with EXIT_USAGE (64) instead of 2 (EXIT_PARTIAL)."""

    def error(self, message: str) -> NoReturn:
        self.print_usage(sys.stderr)
        self.exit(EXIT_USAGE, f"{self.prog}: error: {message}\n")


def _parse_subsystem_list(parser: argparse.ArgumentParser, raw: str, flag: str) -> frozenset[str]:
    names = [part.strip() for part in raw.split(",") if part.strip()]
    if not names:
        parser.error(f"{flag} requires at least one subsystem name")
    unknown = [n for n in names if n not in EXTRACTABLE_SUBSYSTEMS]
    if unknown:
        valid = ", ".join(EXTRACTABLE_SUBSYSTEMS)
        parser.error(f"{flag}: unknown subsystem(s) {', '.join(unknown)} (valid: {valid})")
    return frozenset(names)


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = _FwExtractArgumentParser(
        prog="rouge-apple-fwextract",
        description=(
            "Read-only per-machine vendor firmware extractor for Apple Silicon Macs. "
            "Never writes to any block device; stages strictly allowlisted files into "
            "/run/rouge-apple-firmware/firmware."
        ),
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Inspect device tree and NVMe partitions read-only without writing files.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Run full read-only extraction and validation without writing to --output-dir.",
    )
    parser.add_argument(
        "--stage-als-cal",
        action="store_true",
        help=(
            "Stage per-machine ALS calibration from --als-cal-source into "
            "--output-dir/apple/aop-als-cal.bin without touching other subsystems."
        ),
    )
    parser.add_argument(
        "--als-cal-source",
        type=Path,
        default=DEFAULT_ALS_CAL_SOURCE,
        help=(
            "Path to per-machine ALS calibration file staged by --stage-als-cal "
            f"(default: {DEFAULT_ALS_CAL_SOURCE})."
        ),
    )
    sel_group = parser.add_mutually_exclusive_group()
    sel_group.add_argument(
        "--only",
        type=str,
        default=None,
        help=(
            "Comma-separated subset of subsystems to extract and merge into --output-dir "
            f"without touching other subsystems' files (valid: {', '.join(EXTRACTABLE_SUBSYSTEMS)})."
        ),
    )
    sel_group.add_argument(
        "--exclude",
        type=str,
        default=None,
        help=(
            "Comma-separated subsystems to exclude from extraction "
            f"(valid: {', '.join(EXTRACTABLE_SUBSYSTEMS)})."
        ),
    )
    parser.add_argument(
        "--output-dir",
        "--output",
        dest="output_dir",
        type=str,
        default=str(DEFAULT_OUTPUT_DIR),
        help=f"Staging directory for firmware_class.path (default: {DEFAULT_OUTPUT_DIR}).",
    )
    parser.add_argument(
        "--manifest",
        type=str,
        default=None,
        help=(
            f"Path outside --output-dir for the SHA-256 JSON manifest "
            f"(default: {DEFAULT_MANIFEST_PATH}, or {DEFAULT_ALS_MANIFEST_PATH} "
            f"with --stage-als-cal; pass '' to disable)."
        ),
    )
    parser.add_argument(
        "--sealed-firmware-dir",
        type=Path,
        default=DEFAULT_SEALED_FIRMWARE_DIR,
        help=(
            f"Sealed OS firmware directory checked to prevent shadowing "
            f"(default: {DEFAULT_SEALED_FIRMWARE_DIR})."
        ),
    )
    parser.add_argument(
        "--dt-root",
        type=Path,
        default=DEFAULT_DT_ROOT,
        help=f"Device-tree root directory (default: {DEFAULT_DT_ROOT}).",
    )
    parser.add_argument(
        "--sys-root",
        type=Path,
        default=DEFAULT_SYS_ROOT,
        help=f"Sysfs root directory (default: {DEFAULT_SYS_ROOT}).",
    )
    parser.add_argument(
        "--dev-root",
        type=Path,
        default=DEFAULT_DEV_ROOT,
        help=f"Device node root directory (default: {DEFAULT_DEV_ROOT}).",
    )
    parser.add_argument(
        "--source",
        choices=VALID_SOURCES,
        default=None,
        help=(
            "Firmware source policy for Wi-Fi, Bluetooth, and camera tuning: "
            "auto (macOS if present, else Recovery), macos, or recovery (default: auto)."
        ),
    )
    parser.add_argument(
        "--isc-image",
        type=Path,
        default=None,
        help="Explicit read-only path to iBootSystemContainer image or block device.",
    )
    parser.add_argument(
        "--macos-image",
        type=Path,
        default=None,
        help="Explicit read-only path to macOS APFS container image or block device.",
    )
    parser.add_argument(
        "--recovery-image",
        type=Path,
        default=None,
        help="Explicit read-only path to Apple Recovery APFS container image or block device.",
    )
    parser.add_argument(
        "--no-verify-preboot",
        action="store_true",
        help="Disable /chosen/apfs-preboot-uuid binding check (offline testing only).",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="Emit machine-readable JSON summary on stdout.",
    )
    args = parser.parse_args(argv)
    if args.stage_als_cal:
        conflicts: list[str] = []
        if args.only is not None:
            conflicts.append("--only")
        if args.exclude is not None:
            conflicts.append("--exclude")
        if args.source is not None:
            conflicts.append("--source")
        if args.isc_image is not None:
            conflicts.append("--isc-image")
        if args.macos_image is not None:
            conflicts.append("--macos-image")
        if args.recovery_image is not None:
            conflicts.append("--recovery-image")
        if args.check:
            conflicts.append("--check")
        if conflicts:
            parser.error(
                f"--stage-als-cal cannot be combined with {', '.join(conflicts)}"
            )
    if args.source is None:
        args.source = "auto"
    if args.source == "macos" and args.recovery_image is not None:
        parser.error("--source macos cannot be combined with --recovery-image")
    if args.source == "recovery" and args.macos_image is not None:
        parser.error("--source recovery cannot be combined with --macos-image")
    if args.manifest is None:
        args.manifest = (
            str(DEFAULT_ALS_MANIFEST_PATH)
            if args.stage_als_cal
            else str(DEFAULT_MANIFEST_PATH)
        )
    if args.only is not None:
        args.selected_subsystems = _parse_subsystem_list(parser, args.only, "--only")
        args.merge_output = True
    elif args.exclude is not None:
        excluded = _parse_subsystem_list(parser, args.exclude, "--exclude")
        remaining = frozenset(EXTRACTABLE_SUBSYSTEMS) - excluded
        if not remaining:
            parser.error("--exclude cannot exclude every extractable subsystem")
        args.selected_subsystems = remaining
        args.merge_output = False
    else:
        args.selected_subsystems = frozenset(EXTRACTABLE_SUBSYSTEMS)
        args.merge_output = False
    return args


def _format_human(data: dict) -> str:
    lines: list[str] = []
    mode = "dry-run" if data["dry_run"] else "staged"
    lines.append(
        f"rouge-apple-fwextract ({mode}) -> {data['output_dir']} "
        f"[{data['elapsed_ms']:.1f} ms]"
    )
    m = data["machine"]
    src = data.get("selected_source") or data.get("source_policy", "auto")
    lines.append(
        f"  machine: apple={m['is_apple']} source={src} wifi={m['wifi_board_type']} "
        f"sku={m['wifi_antenna_sku']} bt={m['bt_board_type']} "
        f"touchid={m['touchid_cal_fw']}"
    )
    for name, info in data["subsystems"].items():
        lines.append(f"  [{name}] {info['status']}: {info['detail']}")
    if data["staged"]:
        lines.append(f"  files ({len(data['staged'])}):")
        for item in data["staged"]:
            lines.append(
                f"    {item['mode']} {item['size']:>8}  {item['sha256'][:12]}  {item['path']}"
            )
    return "\n".join(lines)


def _format_als_human(data: dict) -> str:
    lines: list[str] = []
    mode = "dry-run" if data["dry_run"] else data["status"]
    lines.append(
        f"rouge-apple-fwextract --stage-als-cal ({mode}) -> {data['output_dir']} "
        f"[{data['elapsed_ms']:.1f} ms]"
    )
    lines.append(f"  [als] {data['status']}: {data['detail']}")
    if data["staged"]:
        lines.append(f"  files ({len(data['staged'])}):")
        for item in data["staged"]:
            lines.append(
                f"    {item['mode']} {item['size']:>8}  {item['sha256'][:12]}  {item['path']}"
            )
    return "\n".join(lines)


def _handle_sigterm(_signum: int, _frame: object) -> None:
    raise TerminationRequested("terminated by SIGTERM")


def main(argv: list[str] | None = None) -> int:
    try:
        args = parse_args(argv)
    except SystemExit as exc:
        return exc.code if isinstance(exc.code, int) else EXIT_ERROR
    manifest_raw = args.manifest.strip()
    manifest_path = None if not manifest_raw else Path(manifest_raw)
    prev_sigterm = signal.getsignal(signal.SIGTERM)
    signal.signal(signal.SIGTERM, _handle_sigterm)
    try:
        if args.stage_als_cal:
            als_payload = stage_als_calibration(
                source_path=args.als_cal_source,
                output_dir=args.output_dir,
                manifest_path=manifest_path,
                sealed_firmware_dir=args.sealed_firmware_dir,
                dry_run=args.dry_run,
            )
        else:
            report = run_extraction(
                dt_root=args.dt_root,
                sys_root=args.sys_root,
                dev_root=args.dev_root,
                output_dir=args.output_dir,
                manifest_path=manifest_path,
                sealed_firmware_dir=args.sealed_firmware_dir,
                isc_path=args.isc_image,
                macos_path=args.macos_image,
                recovery_path=args.recovery_image,
                source=args.source,
                verify_preboot=not args.no_verify_preboot,
                selected_subsystems=args.selected_subsystems,
                merge_output=args.merge_output,
                dry_run=args.dry_run,
                check_only=args.check,
            )
    except TerminationRequested as exc:
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        reason = " ".join(str(exc).splitlines()).strip()
        print(f"rouge-apple-fwextract: error: {reason}", file=sys.stderr)
        return EXIT_ERROR
    except (ExtractError, APFSError, DERError, OSError) as exc:
        reason = " ".join(str(exc).splitlines()).strip()
        print(f"rouge-apple-fwextract: error: {reason}", file=sys.stderr)
        return EXIT_ERROR
    finally:
        signal.signal(signal.SIGTERM, prev_sigterm)

    if args.stage_als_cal:
        if args.json:
            print(json.dumps(als_payload, indent=2, sort_keys=True))
        else:
            print(_format_als_human(als_payload))
        return int(als_payload["exit_code"])

    payload = report.to_dict()
    exit_code = report.exit_code
    hard_errors = [
        name
        for name in EXTRACTABLE_SUBSYSTEMS
        if payload["subsystems"].get(name, {}).get("status") == "error"
    ]
    if exit_code == EXIT_ERROR:
        if args.json:
            print(json.dumps(payload, indent=2, sort_keys=True))
        parts = [
            f"{name}: {' '.join(str(payload['subsystems'][name].get('detail', '')).splitlines()).strip()}"
            for name in hard_errors
        ]
        print(f"rouge-apple-fwextract: failed: {'; '.join(parts)}", file=sys.stderr)
        return EXIT_ERROR

    if args.json:
        print(json.dumps(payload, indent=2, sort_keys=True))
    else:
        print(_format_human(payload))

    if exit_code == EXIT_PARTIAL:
        parts = [
            f"{name}: {' '.join(str(payload['subsystems'][name].get('detail', '')).splitlines()).strip()}"
            for name in hard_errors
        ]
        print(f"rouge-apple-fwextract: partial: {'; '.join(parts)}", file=sys.stderr)
        return EXIT_PARTIAL

    return EXIT_OK


if __name__ == "__main__":
    raise SystemExit(main())
