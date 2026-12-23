#!/usr/bin/python3 -IB
# SPDX-License-Identifier: MIT
"""CLI entrypoint for Rouge Apple Silicon per-machine vendor firmware extractor."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import signal
import sys

sys.dont_write_bytecode = True

_HERE = os.path.dirname(os.path.realpath(__file__))
_INSTALLED_LIB = "/usr/lib/rouge/variants/apple/fwextract"
if os.path.isfile(os.path.join(_HERE, "fwextract.py")):
    sys.path.insert(0, _HERE)
elif os.path.isdir(_INSTALLED_LIB):
    sys.path.insert(0, _INSTALLED_LIB)

from apfs import APFSError
from fwextract import (
    DEFAULT_DEV_ROOT,
    DEFAULT_DT_ROOT,
    DEFAULT_MANIFEST_PATH,
    DEFAULT_OUTPUT_DIR,
    DEFAULT_SEALED_FIRMWARE_DIR,
    DEFAULT_SYS_ROOT,
    EXIT_ERROR,
    EXIT_OK,
    EXIT_PARTIAL,
    EXTRACTABLE_SUBSYSTEMS,
    ExtractError,
    run_extraction,
)
from img4 import DERError


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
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
        "--output-dir",
        "--output",
        dest="output_dir",
        type=Path,
        default=DEFAULT_OUTPUT_DIR,
        help=f"Staging directory for firmware_class.path (default: {DEFAULT_OUTPUT_DIR}).",
    )
    parser.add_argument(
        "--manifest",
        type=str,
        default=str(DEFAULT_MANIFEST_PATH),
        help=(
            f"Path outside --output-dir for the SHA-256 JSON manifest "
            f"(default: {DEFAULT_MANIFEST_PATH}; pass '' to disable)."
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
        "--no-verify-preboot",
        action="store_true",
        help="Disable /chosen/apfs-preboot-uuid binding check (offline testing only).",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="Emit machine-readable JSON summary on stdout.",
    )
    return parser.parse_args(argv)


def _format_human(data: dict) -> str:
    lines: list[str] = []
    mode = "dry-run" if data["dry_run"] else "staged"
    lines.append(
        f"rouge-apple-fwextract ({mode}) -> {data['output_dir']} "
        f"[{data['elapsed_ms']:.1f} ms]"
    )
    m = data["machine"]
    lines.append(
        f"  machine: apple={m['is_apple']} wifi={m['wifi_board_type']} "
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


def _handle_sigterm(_signum: int, _frame: object) -> None:
    raise ExtractError("terminated by SIGTERM")


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    manifest_raw = args.manifest.strip()
    manifest_path = None if not manifest_raw else Path(manifest_raw)
    prev_sigterm = signal.getsignal(signal.SIGTERM)
    signal.signal(signal.SIGTERM, _handle_sigterm)
    try:
        report = run_extraction(
            dt_root=args.dt_root,
            sys_root=args.sys_root,
            dev_root=args.dev_root,
            output_dir=args.output_dir,
            manifest_path=manifest_path,
            sealed_firmware_dir=args.sealed_firmware_dir,
            isc_path=args.isc_image,
            macos_path=args.macos_image,
            verify_preboot=not args.no_verify_preboot,
            dry_run=args.dry_run,
            check_only=args.check,
        )
    except (ExtractError, APFSError, DERError, OSError) as exc:
        reason = " ".join(str(exc).splitlines()).strip()
        print(f"rouge-apple-fwextract: error: {reason}", file=sys.stderr)
        return EXIT_ERROR
    finally:
        signal.signal(signal.SIGTERM, prev_sigterm)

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
