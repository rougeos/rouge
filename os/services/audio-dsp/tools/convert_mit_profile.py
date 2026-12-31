#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Deterministic clean-room converter from pinned MIT 2.0.2 speaker thermal .conf
files into rouge-audio-dsp Stage 2b `limiter.thermal_sense` JSON (`T2921`).

Zero third-party dependencies (Python 3 standard library only).
Accepts ONLY pre-verified MIT-licensed upstream data files from tag `2.0.2`
(`8c519e9594b6635d8a5e134d36dcb8ab5ea4a00f`) matched by exact SHA-256 digest.
"""

import argparse
import configparser
import hashlib
import json
import os
import re
import sys

UPSTREAM_REPO = "https://github.com/AsahiLinux/speakersafetyd"
UPSTREAM_TAG = "2.0.2"
UPSTREAM_COMMIT = "8c519e9594b6635d8a5e134d36dcb8ab5ea4a00f"
UPSTREAM_LICENSE_SHA256 = "b8ccaf94cb87451dfdbc96343ef0b47cdefe83f7b71bd3b9e6c3debd544e434f"
MIN_CEILING_CDB = -9600
MAX_CEILING_CDB = 0
CDB_RE = re.compile(r"^(-?)(0|[1-9][0-9]*)(?:\.([0-9]{1,2}))?$")

# Strict SHA-256 allowlist of pre-verified MIT 2.0.2 upstream data files.
VERIFIED_MIT_2_0_2_FILES = {
    "j313.conf": {
        "upstream_path": "conf/apple/j313.conf",
        "sha256": "cb778800e3423c6c9f7ac92a90a89981a82b01b6334c797777baa53f480f2a5e",
        # Derived from public tas2770.c / macaudio.c fixed amp gain (16.0 dBV -> 8.92 Vpeak).
        "expected_v_full_scale_v": 8.92,
        "playback_chan_map": {
            "Speaker/Left": 0,
            "Speaker/Right": 1,
        },
    },
}


def read_bytes_and_sha256(path: str) -> tuple[bytes, str]:
    """Read a file ONCE into memory and compute its SHA-256 digest (zero double-open TOCTOU)."""
    with open(path, "rb") as fh:
        data = fh.read()
    return data, hashlib.sha256(data).hexdigest()


def parse_cdb_strict(raw: object, field_name: str) -> int:
    """Strictly validate a decimal dB string/number to integer centi-dB in [-9600, 0]."""
    text = str(raw) if isinstance(raw, (int, float)) and not isinstance(raw, bool) else raw
    if not isinstance(text, str):
        raise ValueError(f"{field_name}: expected decimal dB string, got {type(raw).__name__}")
    m = CDB_RE.match(text)
    if not m:
        raise ValueError(f"{field_name}: invalid decimal dB format {text!r}")
    sign_str, whole_str, frac_str = m.groups()
    whole = int(whole_str)
    frac = int(frac_str.ljust(2, "0")) if frac_str is not None else 0
    mag = whole * 100 + frac
    cdb = -mag if sign_str == "-" else mag
    if cdb < MIN_CEILING_CDB or cdb > MAX_CEILING_CDB:
        raise ValueError(
            f"{field_name}: {text!r} ({cdb} cdB) outside allowed range {MIN_CEILING_CDB}..={MAX_CEILING_CDB} cdB"
        )
    return cdb


def convert_conf_to_thermal_sense(
    conf_path: str,
    *,
    max_rms_db: str = "-15.00",
    sense_hp_hz: int = 400,
    min_sense_current_a: float = 0.02,
    r_tolerance_margin_c: float = 8.0,
    r_min_ratio: float = 0.60,
    r_max_ratio: float = 2.50,
    v_match_min_ratio: float = 0.65,
    v_match_max_ratio: float = 1.50,
    max_sense_stall_periods: int = 4,
) -> tuple[dict, str, str]:
    parse_cdb_strict(max_rms_db, "--max-rms-db")
    basename = os.path.basename(conf_path)
    if basename not in VERIFIED_MIT_2_0_2_FILES:
        raise ValueError(
            f"unverified input file {basename!r}: not in MIT {UPSTREAM_TAG} allowlist "
            f"({sorted(VERIFIED_MIT_2_0_2_FILES)})"
        )
    meta = VERIFIED_MIT_2_0_2_FILES[basename]
    raw_bytes, actual_sha = read_bytes_and_sha256(conf_path)
    if actual_sha != meta["sha256"]:
        raise ValueError(
            f"SHA-256 mismatch for {basename!r}: got {actual_sha}, "
            f"expected verified MIT {UPSTREAM_TAG} digest {meta['sha256']}"
        )

    cp = configparser.ConfigParser(interpolation=None)
    cp.read_string(raw_bytes.decode("utf-8"), source=basename)

    if "Globals" not in cp:
        raise ValueError(f"{basename!r}: missing [Globals] section")
    g = cp["Globals"]
    sense_pcm_device = int(g["visense_pcm"])
    sense_channels = int(g["channels"])
    t_ambient_c = float(g["t_ambient"])
    t_hysteresis_c = float(g["t_hysteresis"])

    chan_map = meta["playback_chan_map"]
    speakers: list[dict] = []
    for section in cp.sections():
        if not section.startswith("Speaker/"):
            continue
        if section not in chan_map:
            raise ValueError(f"{basename!r}: unmapped speaker section {section!r}")
        s = cp[section]
        speakers.append(
            {
                "tr_coil_k_per_w": round(float(s["tr_coil"]), 4),
                "tr_magnet_k_per_w": round(float(s["tr_magnet"]), 4),
                "tau_coil_s": round(float(s["tau_coil"]), 4),
                "tau_magnet_s": round(float(s["tau_magnet"]), 4),
                "t_limit_c": round(float(s["t_limit"]), 4),
                "t_headroom_c": round(float(s["t_headroom"]), 4),
                "z_nominal_ohm": round(float(s["z_nominal"]), 4),
                "alpha_t_20c": round(float(s["a_t_20c"]), 6),
                "is_scale_a": round(float(s["is_scale"]), 4),
                "vs_scale_v": round(float(s["vs_scale"]), 4),
                "is_chan": int(s["is_chan"]),
                "vs_chan": int(s["vs_chan"]),
                "playback_chan": int(chan_map[section]),
            }
        )

    if len(speakers) != len(chan_map):
        raise ValueError(
            f"{basename!r}: found {len(speakers)} speakers, expected {len(chan_map)}"
        )
    speakers.sort(key=lambda item: item["playback_chan"])

    thermal_sense = {
        "sense_pcm_device": sense_pcm_device,
        "sense_channels": sense_channels,
        "max_rms_db": max_rms_db,
        "t_ambient_c": round(t_ambient_c, 4),
        "t_hysteresis_c": round(t_hysteresis_c, 4),
        "sense_hp_hz": sense_hp_hz,
        "min_sense_current_a": round(min_sense_current_a, 4),
        "r_tolerance_margin_c": round(r_tolerance_margin_c, 4),
        "r_min_ratio": round(r_min_ratio, 4),
        "r_max_ratio": round(r_max_ratio, 4),
        "expected_v_full_scale_v": round(float(meta["expected_v_full_scale_v"]), 4),
        "v_match_min_ratio": round(v_match_min_ratio, 4),
        "v_match_max_ratio": round(v_match_max_ratio, 4),
        "max_sense_stall_periods": max_sense_stall_periods,
        "speakers": speakers,
    }
    return thermal_sense, meta["upstream_path"], actual_sha


def render_notice(license_path: str) -> str:
    raw_bytes, actual_lic_sha = read_bytes_and_sha256(license_path)
    if actual_lic_sha != UPSTREAM_LICENSE_SHA256:
        raise ValueError(
            f"LICENSE SHA-256 mismatch: got {actual_lic_sha}, expected {UPSTREAM_LICENSE_SHA256}"
        )
    license_text = raw_bytes.decode("utf-8").rstrip()

    j313_meta = VERIFIED_MIT_2_0_2_FILES["j313.conf"]
    lines = [
        "Third-Party Data Notice — Rouge Apple Audio DSP Profiles",
        "========================================================",
        "",
        "Upstream project: AsahiLinux/speakersafetyd",
        f"Upstream repository: {UPSTREAM_REPO}",
        f"Upstream tag: {UPSTREAM_TAG}",
        f"Upstream commit: {UPSTREAM_COMMIT}",
        f"Upstream LICENSE SHA-256: {UPSTREAM_LICENSE_SHA256}",
        "",
        "Converted data provenance:",
        f"- Source file: {j313_meta['upstream_path']}",
        f"  SHA-256: {j313_meta['sha256']}",
        "  Status: converted by us into the `limiter.thermal_sense` Stage 2b schema",
        "  for `j313.json` using `os/services/audio-dsp/tools/convert_mit_profile.py`.",
        "",
        "Upstream MIT License (verbatim):",
        "--------------------------------",
        license_text,
        "",
    ]
    return "\n".join(lines)


def main() -> int:
    ap = argparse.ArgumentParser(
        description="Convert verified MIT 2.0.2 speaker .conf into Stage 2b thermal_sense JSON."
    )
    ap.add_argument("--conf", help="Path to local verified MIT 2.0.2 .conf file (e.g. j313.conf)")
    ap.add_argument(
        "--base-profile",
        help="Optional base profile JSON to merge `limiter.thermal_sense` into (keeps ceiling unchanged)",
    )
    ap.add_argument(
        "--max-rms-db",
        default="-15.00",
        help="Stage 2b max_rms_db value (default: -15.00)",
    )
    ap.add_argument("--output", help="Output JSON path (defaults to stdout)")
    ap.add_argument(
        "--license",
        help="Path to local verified MIT 2.0.2 LICENSE file (required for --check-notice / --write-notice)",
    )
    ap.add_argument("--check-notice", help="Verify an existing NOTICE file matches exact provenance")
    ap.add_argument("--write-notice", help="Write deterministic NOTICE file to this path")
    args = ap.parse_args()

    if args.check_notice or args.write_notice:
        if not args.license:
            print("error: --license is required with --check-notice / --write-notice", file=sys.stderr)
            return 2
        expected_notice = render_notice(args.license)
        if args.write_notice:
            with open(args.write_notice, "w", encoding="utf-8") as fh:
                fh.write(expected_notice)
            return 0
        with open(args.check_notice, "r", encoding="utf-8") as fh:
            actual_notice = fh.read()
        if actual_notice != expected_notice:
            print(f"error: NOTICE mismatch at {args.check_notice}", file=sys.stderr)
            return 1
        print(f"NOTICE verified: {args.check_notice}")
        return 0

    if not args.conf:
        print("error: --conf is required", file=sys.stderr)
        return 2

    try:
        max_rms_cdb = parse_cdb_strict(args.max_rms_db, "--max-rms-db")
        thermal_sense, upstream_path, actual_sha = convert_conf_to_thermal_sense(
            args.conf, max_rms_db=args.max_rms_db
        )
    except ValueError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2

    if args.base_profile:
        with open(args.base_profile, "r", encoding="utf-8") as fh:
            out_obj = json.load(fh)
        limiter = out_obj.get("limiter")
        if not isinstance(limiter, dict):
            print(
                "error: --base-profile is missing required 'limiter' object",
                file=sys.stderr,
            )
            return 2
        prot = limiter.get("protection")
        if not isinstance(prot, dict) or "rms_ceiling_db" not in prot:
            print(
                "error: --base-profile requires 'limiter.protection' with 'rms_ceiling_db' "
                "(Stage 2a floor) before adding 'limiter.thermal_sense'",
                file=sys.stderr,
            )
            return 2
        if "ceiling_db" not in limiter:
            print(
                "error: --base-profile is missing required 'limiter.ceiling_db'",
                file=sys.stderr,
            )
            return 2
        try:
            ceiling_cdb = parse_cdb_strict(limiter["ceiling_db"], "limiter.ceiling_db")
            prot_rms_cdb = parse_cdb_strict(
                prot["rms_ceiling_db"], "limiter.protection.rms_ceiling_db"
            )
        except ValueError as exc:
            print(f"error: {exc}", file=sys.stderr)
            return 2
        if not (prot_rms_cdb <= max_rms_cdb <= ceiling_cdb):
            print(
                f"error: --max-rms-db {args.max_rms_db!r} ({max_rms_cdb} cdB) must lie within "
                f"protection.rms_ceiling_db ({prot['rms_ceiling_db']!r}) ..= "
                f"limiter.ceiling_db ({limiter['ceiling_db']!r})",
                file=sys.stderr,
            )
            return 2
        limiter["thermal_sense"] = thermal_sense
    else:
        out_obj = {
            "source": {
                "repo": UPSTREAM_REPO,
                "tag": UPSTREAM_TAG,
                "commit": UPSTREAM_COMMIT,
                "file": upstream_path,
                "sha256": actual_sha,
            },
            "thermal_sense": thermal_sense,
        }

    rendered = json.dumps(out_obj, indent=2) + "\n"
    if args.output:
        with open(args.output, "w", encoding="utf-8") as fh:
            fh.write(rendered)
    else:
        sys.stdout.write(rendered)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
