# SPDX-License-Identifier: GPL-3.0-only
"""Read-only per-machine vendor firmware extractor for Apple Silicon Macs.

Stages strictly allowlisted per-machine vendor firmware from internal NVMe APFS
containers into a fresh runtime directory (default /run/rouge-apple-firmware/firmware)
on every boot, without writing to any block device and without bundling vendor
firmware in the OS image or repository.
"""

from __future__ import annotations

import contextlib
from dataclasses import dataclass, field
import errno
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import signal
import stat
import struct
import time
from typing import Any, Collection, Iterator, Optional

from apfs import (
    APFS_VOL_ROLE_HARDWARE,
    APFS_VOL_ROLE_NONE,
    APFS_VOL_ROLE_PREBOOT,
    APFS_VOL_ROLE_RECOVERY,
    APFS_VOL_ROLE_SYSTEM,
    APFSContainer,
    APFSError,
    APFSRefusal,
    BytesMedia,
    DT_DIR,
    DT_LNK,
    DT_REG,
    Decmpfs8Media,
    DirEntry,
    MAX_CANDIDATE_VOLUMES,
    MAX_GPT_TRAILING_PAD_BYTES,
    Media,
    ROOT_DIR_INO,
    ReadOnlyFileMedia,
    RunBudget,
    SliceMedia,
    VolumeInfo,
    parse_gpt_single_apfs_partition,
)
from img4 import (
    DERError,
    build_combined_record,
    iter_children,
    parse_whole_sequence,
    select_verified_trust_bundle,
    validate_combined_record,
    validate_im4m,
)


DEFAULT_OUTPUT_DIR = Path("/run/rouge-apple-firmware/firmware")
DEFAULT_MANIFEST_PATH = Path("/run/rouge-apple-firmware/manifest.json")
DEFAULT_ALS_CAL_SOURCE = Path(
    "/var/lib/rouge/area/services/rouge-apple-fwextract/aop-als-cal.bin"
)
DEFAULT_ALS_MANIFEST_PATH = Path("/run/rouge-apple-firmware/manifest-als.json")
ALS_CAL_RELPATH = "apple/aop-als-cal.bin"
DEFAULT_SEALED_FIRMWARE_DIR = Path("/usr/lib/firmware")
DEFAULT_DT_ROOT = Path("/sys/firmware/devicetree/base")
DEFAULT_SYS_ROOT = Path("/sys")
DEFAULT_DEV_ROOT = Path("/dev")
DEFAULT_UDEV_DATA_ROOT = Path("/run/udev/data")
DEFAULT_UDEV_WAIT_SECS = 5.0
DEFAULT_UDEV_POLL_SECS = 0.025

ANS_DRIVER_NAME = "nvme-apple"
ISC_PARTITION_NAME = "iBootSystemContainer"
RECOVERY_PARTITION_NAME = "RecoveryOSContainer"
APPLE_ISC_GPT_TYPE = "69646961-6700-11aa-aa11-00306543ecac"
APPLE_APFS_GPT_TYPE = "7c3457ef-0000-11aa-aa11-00306543ecac"
APPLE_RECOVERY_GPT_TYPE = "52637672-7900-11aa-aa11-00306543ecac"
VALID_SOURCES: tuple[str, ...] = ("auto", "macos", "recovery")
RECOVERY_UUID_DIR_RE = re.compile(
    r"^[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}$"
)
RECOVERY_HASH_DIR_RE = re.compile(r"^[0-9A-Fa-f]{8,128}$")
RECOVERY_BASESYSTEM_RELPATH = ["usr", "standalone", "firmware", "arm64eBaseSystem.dmg"]
MAX_RECOVERY_ACTIVE_BYTES = 256
FACTORY_DATA_PATH = [
    "FactoryData",
    "System",
    "Library",
    "Caches",
    "com.apple.factorydata",
]
MACOS_WIFI_PATH = ["usr", "share", "firmware", "wifi"]
MACOS_BT_PATH = ["usr", "share", "firmware", "bluetooth"]
MACOS_ISP_DAEMON_DIR = ["usr", "sbin"]
ISP_H13_DAEMON = "appleh13camerad"
ISP_H16_DAEMON = "appleh16camerad"

# Per-file and aggregate caps.
MAX_WIFI_FILE_BYTES = 8 * 1024 * 1024
MAX_BT_FILE_BYTES = 4 * 1024 * 1024
MAX_ISP_DAEMON_BYTES = 20 * 1024 * 1024
MAX_TOUCHID_RECORD_BYTES = 1 * 1024 * 1024
MAX_ALS_CAL_BYTES = 65536
MAX_TRUST_OBJECTS = 16
MAX_STAGED_FILES = 64
MAX_TOTAL_STAGED_BYTES = 32 * 1024 * 1024
MAX_DT_NODES = 4096
MAX_DT_WALK_DEPTH = 16

# Single source of truth for extractable subsystems and process exit codes
# shared by ExtractionReport, run_extraction(), and the CLI entrypoint.
EXTRACTABLE_SUBSYSTEMS: tuple[str, ...] = ("wifi", "bluetooth", "touchid", "isp")
EXIT_OK = 0
EXIT_ERROR = 1
EXIT_PARTIAL = 2
EXIT_USAGE = 64

# Per-subsystem resource allowances so a failing subsystem cannot exhaust the
# run budget of subsequent subsystems.
SUBSYSTEM_BUDGET_LIMITS: dict[str, dict[str, int]] = {
    "wifi": {
        "max_node_visits": 2500,
        "max_bytes_read": 24 * 1024 * 1024,
        "max_bytes_inflated": 16 * 1024 * 1024,
        "max_decompressed_chunks": 256,
        "max_staged_files": 32,
    },
    "bluetooth": {
        "max_node_visits": 1500,
        "max_bytes_read": 16 * 1024 * 1024,
        "max_bytes_inflated": 10 * 1024 * 1024,
        "max_decompressed_chunks": 160,
        "max_staged_files": 16,
    },
    "touchid": {
        "max_node_visits": 1000,
        "max_bytes_read": 8 * 1024 * 1024,
        "max_bytes_inflated": 3 * 1024 * 1024,
        "max_decompressed_chunks": 64,
        "max_staged_files": 8,
    },
    "isp": {
        "max_node_visits": 3000,
        "max_bytes_read": 40 * 1024 * 1024,
        "max_bytes_inflated": 32 * 1024 * 1024,
        "max_decompressed_chunks": 512,
        "max_staged_files": 16,
    },
}

# Strict, fixed allowlist of relative paths permitted inside the runtime
# firmware_class.path directory.
ALLOWED_RELPATH_PATTERNS: tuple[re.Pattern[str], ...] = (
    re.compile(
        r"^brcm/brcmfmac[0-9]{4,5}[a-z][0-9]?-pcie\.apple,[A-Za-z0-9._-]+"
        r"\.(?:bin|txt|clm_blob|txcap_blob|sig)$"
    ),
    re.compile(
        r"^brcm/brcmbt[0-9]{4}[a-z][0-9]?-apple,[A-Za-z0-9._-]+\.(?:bin|ptb)$"
    ),
    re.compile(r"^apple/mesacal-[a-z0-9]+\.bin$"),
    re.compile(r"^apple/mesa_calibration\.bin$"),
    re.compile(r"^apple/msrk-[a-z0-9]+\.bin$"),
    re.compile(r"^apple/isp_[0-9]{4}_[0-9]{2}XX\.dat$"),
)

# Active Apple ISP sensor tuning setfiles supported by our pinned kernel
# (drivers/media/platform/apple/isp/isp-cam.c), keyed by big-endian magic word.
# Each entry is (name, target_size, raw_file_size) matching struct isp_setfile's
# size and (file_size ?: size): raw_file_size bytes are copied from the daemon
# image and zero-padded to target_size when raw_file_size < target_size.
ISP_SETFILE_ALIGNMENT = 0x1000
ISP_SETFILES: dict[int, tuple[str, int, int]] = {
    0x18200103: ("1820_01XX", 0x442C, 0x442C),
    0x18220201: ("1822_02XX", 0x442C, 0x442C),
    0x87200103: ("8720_01XX", 0x36AC, 0x36AC),
    0x87230101: ("8723_01XX", 0x361C, 0x361C),
    0x19210106: ("1921_01XX", 0xAD40, 0xAD40),
    0x19220201: ("1922_02XX", 0xAD40, 0xAD40),
    0x19250306: ("1925_03XX", 0xCBC0, 0xCBA6),
    0x22240106: ("2224_01XX", 0x6FF4, 0x6FF4),
    0x22260101: ("2226_01XX", 0x7024, 0x7024),
    0x62210102: ("6221_01XX", 0x1B80, 0x1B80),
    0x62220102: ("6222_01XX", 0x1B80, 0x1B80),
}
ISP_H13_H14_COMPAT_MARKERS = (
    "t8103",
    "t6000",
    "t6001",
    "t6002",
    "t8112",
    "t6020",
    "t6021",
    "t6022",
)

MAX_RELPATH_LEN = 128

WIFI_CHIP_DIR_RE = re.compile(r"^C-([0-9]{4,5})__s-([A-Za-z0-9]+)$")
WIFI_NVRAM_RE = re.compile(
    r"^P-(?P<board>[a-z0-9]+)(?:-(?P<sku>[A-Za-z0-9]+))?"
    r"_M-(?P<mod>[A-Za-z0-9.]+)"
    r"(?:_V-(?P<vendor>[A-Za-z0-9]+))?"
    r"(?:__m-(?P<ver>[A-Za-z0-9.]+))?\.txt$"
)
WIFI_EXT_MAP = {
    ".trx": ".bin",
    ".clmb": ".clm_blob",
    ".txcb": ".txcap_blob",
    ".sig": ".sig",
}

BT_CHIP_PREFIX_RE = re.compile(r"^BCM([0-9]{4})([A-Za-z][0-9])_(.+)\.(bin|ptb)$")
BT_VENDOR_MAP = {
    "MUR": "m",
    "USI": "u",
    "AMKOR": "a",
    "SM": "s",
}

# Protected directories that must never be wiped as a staging target.
FORBIDDEN_OUTPUT_DIRS = frozenset(
    {
        Path("/"),
        Path("/bin"),
        Path("/boot"),
        Path("/dev"),
        Path("/etc"),
        Path("/home"),
        Path("/lib"),
        Path("/lib64"),
        Path("/proc"),
        Path("/root"),
        Path("/run"),
        Path("/run/rouge"),
        Path("/run/rouge-apple"),
        Path("/run/rouge-apple-firmware"),
        Path("/sbin"),
        Path("/sys"),
        Path("/tmp"),
        Path("/usr"),
        Path("/usr/lib"),
        Path("/usr/lib/firmware"),
        Path("/var"),
        Path("/var/lib"),
    }
)


class ExtractError(RuntimeError):
    """Unrecoverable policy or staging error."""


class TerminationRequested(BaseException):
    """Raised on SIGTERM so subsystem Exception handlers never swallow termination."""


@contextlib.contextmanager
def _ignore_sigterm() -> Iterator[None]:
    """Ignore SIGTERM while cleanup is running so a second signal cannot interrupt it."""
    try:
        prev = signal.signal(signal.SIGTERM, signal.SIG_IGN)
    except (ValueError, OSError):
        yield
        return
    try:
        yield
    finally:
        try:
            signal.signal(signal.SIGTERM, prev)
        except (ValueError, OSError):
            pass


def _is_clean_ascii(text: str) -> bool:
    return text.isascii() and all(0x20 <= ord(ch) <= 0x7E for ch in text)


def validate_relpath(relpath: str) -> str:
    """Validate a target relative firmware path against the strict allowlist."""
    if not isinstance(relpath, str) or not relpath or len(relpath) > MAX_RELPATH_LEN:
        raise ExtractError(f"invalid firmware path length: {relpath!r}")
    if relpath.startswith("/") or "\\" in relpath or "\x00" in relpath:
        raise ExtractError(f"disallowed characters in firmware path: {relpath!r}")
    if not _is_clean_ascii(relpath):
        raise ExtractError(f"non-ASCII characters in firmware path: {relpath!r}")
    parts = relpath.split("/")
    if len(parts) != 2 or any(p in ("", ".", "..") for p in parts):
        raise ExtractError(f"firmware path must be two clean components: {relpath!r}")
    if not any(pat.fullmatch(relpath) for pat in ALLOWED_RELPATH_PATTERNS):
        raise ExtractError(f"firmware path not in strict allowlist: {relpath!r}")
    return relpath


def check_no_sealed_shadow(
    relpath: str,
    sealed_firmware_dir: Optional[Path],
    kernel_release: Optional[str] = None,
) -> None:
    """Refuse to stage any relpath that already exists in sealed_firmware_dir."""
    if sealed_firmware_dir is None:
        return
    for suffix in ("", ".zst", ".xz"):
        release = kernel_release if kernel_release is not None else os.uname().release
        for root in (
            sealed_firmware_dir,
            sealed_firmware_dir / "updates",
            sealed_firmware_dir / release,
            sealed_firmware_dir / "updates" / release,
        ):
            candidate = root / f"{relpath}{suffix}"
            if candidate.is_symlink() or candidate.exists():
                raise ExtractError(f"refusing to shadow sealed firmware {relpath!r}")


@dataclass
class MachineProfile:
    """Per-machine hardware facts read from Linux device tree (read-only)."""

    is_apple: bool = False
    machine_compat: list[str] = field(default_factory=list)
    preboot_uuid: Optional[str] = None
    wifi_board_type: Optional[str] = None
    wifi_antenna_sku: Optional[str] = None
    bt_board_type: Optional[str] = None
    bt_has_dt_taurus_bf: bool = False
    touchid_cal_fw: Optional[str] = None
    touchid_msrk_fw: Optional[str] = None
    isp_present: bool = False
    isp_compat: list[str] = field(default_factory=list)
    avd_present: bool = False
    avd_compat: list[str] = field(default_factory=list)


@dataclass(frozen=True)
class StagedFile:
    """One verified firmware payload ready to stage atomically."""

    relpath: str
    data: bytes | bytearray
    mode: int
    subsystem: str
    source: str

    @property
    def sha256(self) -> str:
        return hashlib.sha256(self.data).hexdigest()


@dataclass
class SubsystemReport:
    name: str
    status: str  # extracted | dry_run | skipped | sealed_image | error
    detail: str
    files: list[str] = field(default_factory=list)
    extra: dict[str, Any] = field(default_factory=dict)


@dataclass
class ExtractionReport:
    profile: MachineProfile
    subsystems: dict[str, SubsystemReport] = field(default_factory=dict)
    staged: list[dict[str, Any]] = field(default_factory=list)
    elapsed_ms: float = 0.0
    output_dir: str = str(DEFAULT_OUTPUT_DIR)
    dry_run: bool = False
    source_policy: str = "auto"
    selected_source: Optional[str] = None

    def failed_subsystems(self) -> list[str]:
        return [
            name
            for name in EXTRACTABLE_SUBSYSTEMS
            if (rep := self.subsystems.get(name)) is not None and rep.status == "error"
        ]

    @property
    def exit_code(self) -> int:
        if not self.failed_subsystems():
            return EXIT_OK
        if self.staged:
            return EXIT_PARTIAL
        return EXIT_ERROR

    def to_dict(self) -> dict[str, Any]:
        return {
            "schema_version": 1,
            "exit_code": self.exit_code,
            "dry_run": self.dry_run,
            "output_dir": self.output_dir,
            "source_policy": self.source_policy,
            "selected_source": self.selected_source,
            "elapsed_ms": round(self.elapsed_ms, 2),
            "machine": {
                "is_apple": self.profile.is_apple,
                "compatible": self.profile.machine_compat,
                "has_preboot_uuid": self.profile.preboot_uuid is not None,
                "wifi_board_type": self.profile.wifi_board_type,
                "wifi_antenna_sku": self.profile.wifi_antenna_sku,
                "bt_board_type": self.profile.bt_board_type,
                "bt_has_dt_taurus_bf": self.profile.bt_has_dt_taurus_bf,
                "touchid_cal_fw": self.profile.touchid_cal_fw,
                "touchid_msrk_fw": self.profile.touchid_msrk_fw,
                "isp_present": self.profile.isp_present,
                "isp_compat": self.profile.isp_compat,
                "avd_present": self.profile.avd_present,
                "avd_compat": self.profile.avd_compat,
            },
            "subsystems": {
                k: {
                    "status": v.status,
                    "detail": v.detail,
                    "files": v.files,
                    **({"extra": v.extra} if v.extra else {}),
                }
                for k, v in self.subsystems.items()
            },
            "staged": [
                {
                    "path": item["path"],
                    "size": item["size"],
                    "mode": item["mode"],
                    "sha256": item["sha256"],
                }
                for item in self.staged
            ],
        }


def _read_dt_bytes(path: Path, max_len: int = 65536) -> Optional[bytes]:
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_CLOEXEC", 0)
    try:
        fd = os.open(path, flags)
    except FileNotFoundError:
        return None
    except OSError as exc:
        raise ExtractError(f"cannot read device tree property {path}: {exc}") from exc
    try:
        st = os.fstat(fd)
        if not stat.S_ISREG(st.st_mode):
            raise ExtractError(f"device tree property {path} is not a regular file")
        if st.st_size > max_len:
            raise ExtractError(f"device tree property {path} exceeds size limit ({max_len} bytes)")
        chunks: list[bytes] = []
        total = 0
        while total <= max_len:
            piece = os.read(fd, max_len + 1 - total)
            if not piece:
                break
            chunks.append(piece)
            total += len(piece)
        if total > max_len:
            raise ExtractError(f"device tree property {path} exceeds size limit ({max_len} bytes)")
        return b"".join(chunks)
    except OSError as exc:
        raise ExtractError(f"cannot read device tree property {path}: {exc}") from exc
    finally:
        os.close(fd)


def _read_dt_strings(path: Path) -> list[str]:
    raw = _read_dt_bytes(path, 4096)
    if not raw:
        return []
    parts = [p for p in raw.split(b"\x00") if p]
    return [p.decode("ascii", errors="ignore") for p in parts]


def _format_uuid(raw: bytes) -> Optional[str]:
    if len(raw) == 16:
        h = raw.hex().upper()
        return f"{h[0:8]}-{h[8:12]}-{h[12:16]}-{h[16:20]}-{h[20:32]}"
    text = raw.split(b"\x00", 1)[0].decode("ascii", errors="ignore").strip()
    if re.fullmatch(
        r"[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}",
        text,
    ):
        return text.upper()
    return None


def probe_device_tree(dt_root: Path = DEFAULT_DT_ROOT) -> MachineProfile:
    """Read hardware identifiers and firmware names from /sys/firmware/devicetree/base."""
    profile = MachineProfile()
    try:
        root_st = os.lstat(dt_root)
    except FileNotFoundError:
        return profile
    except OSError as exc:
        raise ExtractError(f"cannot inspect device tree root {dt_root}: {exc}") from exc
    if not stat.S_ISDIR(root_st.st_mode):
        return profile

    compat = _read_dt_strings(dt_root / "compatible")
    profile.machine_compat = compat
    profile.is_apple = any(c.startswith("apple,") for c in compat)

    uuid_raw = _read_dt_bytes(dt_root / "chosen" / "apfs-preboot-uuid", 64)
    if uuid_raw:
        profile.preboot_uuid = _format_uuid(uuid_raw)

    def _on_walk_error(err: OSError) -> None:
        raise ExtractError(f"cannot walk device tree {err.filename}: {err}") from err

    # Walk DT nodes (strictly bounded depth/count, never following symlinks).
    visited = 0
    root_depth = len(dt_root.parts)
    for root_str, dirs, files in os.walk(dt_root, followlinks=False, onerror=_on_walk_error):
        visited += 1
        if visited > MAX_DT_NODES:
            raise ExtractError(f"device tree exceeds walk node limit ({MAX_DT_NODES})")
        node = Path(root_str)
        depth = len(node.parts) - root_depth
        if depth > MAX_DT_WALK_DEPTH or (depth == MAX_DT_WALK_DEPTH and dirs):
            raise ExtractError(f"device tree exceeds walk depth limit ({MAX_DT_WALK_DEPTH})")
        node_name = node.name.lower()
        file_set = set(files)

        node_compat = _read_dt_strings(node / "compatible") if "compatible" in file_set else []

        if "brcm,board-type" in file_set:
            bt_vals = _read_dt_strings(node / "brcm,board-type")
            if bt_vals:
                bt_val = bt_vals[0]
                is_bt = (
                    "bluetooth" in node_name
                    or any("bcm4377" in c or "bluetooth" in c for c in node_compat)
                    or "brcm,taurus-bf-cal-blob" in file_set
                    or "brcm,taurus-cal-blob" in file_set
                )
                is_wifi = (
                    "wifi" in node_name
                    or "wlan" in node_name
                    or "apple,antenna-sku" in file_set
                    or "brcm,cal-blob" in file_set
                )
                if is_bt and profile.bt_board_type is None:
                    profile.bt_board_type = bt_val
                    if "brcm,taurus-bf-cal-blob" in file_set:
                        profile.bt_has_dt_taurus_bf = True
                if is_wifi and profile.wifi_board_type is None:
                    profile.wifi_board_type = bt_val
                    if "apple,antenna-sku" in file_set:
                        skus = _read_dt_strings(node / "apple,antenna-sku")
                        if skus:
                            profile.wifi_antenna_sku = skus[0]
                if not is_bt and not is_wifi:
                    if profile.wifi_board_type is None:
                        profile.wifi_board_type = bt_val
                    if profile.bt_board_type is None:
                        profile.bt_board_type = bt_val

        if "firmware-name" in file_set:
            fw_names = _read_dt_strings(node / "firmware-name")
            for fw in fw_names:
                if (fw.startswith("apple/mesacal-") and fw.endswith(".bin")) or fw == "apple/mesa_calibration.bin":
                    profile.touchid_cal_fw = fw
                elif fw.startswith("apple/msrk-") and fw.endswith(".bin"):
                    profile.touchid_msrk_fw = fw

        if any(
            (c == "apple,isp" or c.endswith("-isp")) and c.startswith("apple,")
            for c in node_compat
        ):
            status_vals = _read_dt_strings(node / "status") if "status" in file_set else []
            if not status_vals or status_vals[0] != "disabled":
                profile.isp_present = True
                profile.isp_compat = node_compat

        if any("avd" in c and c.startswith("apple,") for c in node_compat):
            profile.avd_present = True
            profile.avd_compat = node_compat

    return profile


def _is_ans_nvme_device(block_sys_path: Path) -> bool:
    """Return True only when a sysfs block node is backed by the nvme-apple driver."""
    try:
        resolved = block_sys_path.resolve(strict=True)
    except OSError:
        return False
    for ancestor in (resolved, *resolved.parents):
        driver = ancestor / "driver"
        if driver.is_symlink():
            try:
                if driver.resolve(strict=True).name == ANS_DRIVER_NAME:
                    return True
            except OSError:
                continue
    return False


def _read_uevent(path: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    try:
        text = path.read_text(encoding="utf-8", errors="ignore")
    except OSError:
        return out
    for line in text.splitlines():
        if "=" in line:
            k, v = line.split("=", 1)
            out[k.strip()] = v.strip()
    return out


def _block_sort_key(name: str) -> tuple[Any, ...]:
    return tuple(int(part) if part.isdigit() else part for part in re.split(r"([0-9]+)", name))


def _read_udev_block_props(
    block_sys_path: Path,
    uevent: dict[str, str],
    udev_data_root: Path,
) -> Optional[dict[str, str]]:
    dev_id: Optional[str] = None
    dev_file = block_sys_path / "dev"
    if dev_file.is_file():
        try:
            text = dev_file.read_text(encoding="utf-8", errors="ignore").strip()
            if ":" in text:
                dev_id = text
        except OSError:
            pass
    if dev_id is None:
        maj = uevent.get("MAJOR")
        minor = uevent.get("MINOR")
        if maj and minor:
            dev_id = f"{maj}:{minor}"
    if dev_id is None:
        return None
    db_file = udev_data_root / f"b{dev_id}"
    try:
        text = db_file.read_text(encoding="utf-8", errors="ignore")
    except FileNotFoundError:
        return None
    except OSError as exc:
        raise ExtractError(f"cannot read udev database entry {db_file}: {exc}") from exc
    props: dict[str, str] = {}
    for line in text.splitlines():
        if line.startswith("E:") and "=" in line:
            k, v = line[2:].split("=", 1)
            props[k.strip()] = v.strip()
    return props


def discover_internal_nvme_partitions(
    sys_root: Path = DEFAULT_SYS_ROOT,
    dev_root: Path = DEFAULT_DEV_ROOT,
    udev_data_root: Optional[Path] = None,
    *,
    udev_wait_secs: Optional[float] = None,
    udev_poll_secs: float = DEFAULT_UDEV_POLL_SECS,
    include_recovery: bool = False,
) -> tuple[list[Path], list[Path]] | tuple[list[Path], list[Path], list[Path]]:
    """Discover internal nvme-apple GPT partitions (ISC, APFS, and optionally Recovery).

    When reading the live udev database (or when `udev_wait_secs > 0`), waits
    boundedly for internal nvme-apple partition udev entries to appear instead
    of pulling systemd-udev-settle.service onto the boot critical chain (T841).
    Hard permission/I/O errors on the udev database fail closed immediately.
    """
    sys_block = sys_root / "class" / "block"
    if not sys_block.is_dir():
        return ([], [], []) if include_recovery else ([], [])

    udev_dir = (
        DEFAULT_UDEV_DATA_ROOT
        if (udev_data_root is None and sys_root == DEFAULT_SYS_ROOT)
        else udev_data_root
    )
    wait_budget = (
        (DEFAULT_UDEV_WAIT_SECS if (udev_dir is not None and sys_root == DEFAULT_SYS_ROOT) else 0.0)
        if udev_wait_secs is None
        else max(0.0, float(udev_wait_secs))
    )
    poll_step = max(0.001, float(udev_poll_secs))
    deadline = time.monotonic() + wait_budget if (udev_dir is not None and wait_budget > 0.0) else None

    while True:
        isc: list[Path] = []
        others: list[Path] = []
        recovery: list[Path] = []
        pending_udev = False
        saw_nvme_partition = False

        if udev_dir is not None:
            try:
                os.listdir(udev_dir)
            except FileNotFoundError as exc:
                if deadline is not None and time.monotonic() < deadline:
                    time.sleep(min(poll_step, max(0.0, deadline - time.monotonic())))
                    continue
                raise ExtractError(f"cannot read udev database {udev_dir}: {exc}") from exc
            except OSError as exc:
                raise ExtractError(f"cannot read udev database {udev_dir}: {exc}") from exc

        for entry in sorted(sys_block.iterdir(), key=lambda p: _block_sort_key(p.name)):
            if not (entry / "partition").is_file():
                continue
            if not _is_ans_nvme_device(entry):
                continue
            saw_nvme_partition = True
            uevent = _read_uevent(entry / "uevent")
            devname = uevent.get("DEVNAME", entry.name)
            if "/" in devname or ".." in devname:
                continue
            dev_path = dev_root / devname
            if not dev_path.exists():
                pending_udev = True
                continue

            if udev_dir is not None:
                props = _read_udev_block_props(entry, uevent, udev_dir)
                if props is None:
                    pending_udev = True
                    continue
                pt_type = props.get("ID_PART_TABLE_TYPE", "").lower()
                entry_type = props.get("ID_PART_ENTRY_TYPE", "").lower()
                if pt_type != "gpt":
                    continue
                if entry_type == APPLE_ISC_GPT_TYPE:
                    isc.append(dev_path)
                elif entry_type == APPLE_APFS_GPT_TYPE:
                    others.append(dev_path)
                elif entry_type == APPLE_RECOVERY_GPT_TYPE:
                    recovery.append(dev_path)
                continue

            # Explicit offline test mode only (non-default sys_root with no udev database).
            partname = uevent.get("PARTNAME", "")
            if partname == ISC_PARTITION_NAME:
                isc.append(dev_path)
            elif partname == RECOVERY_PARTITION_NAME:
                recovery.append(dev_path)
            else:
                others.append(dev_path)

        if (
            deadline is not None
            and (pending_udev or not saw_nvme_partition)
            and time.monotonic() < deadline
        ):
            time.sleep(min(poll_step, max(0.0, deadline - time.monotonic())))
            continue
        if include_recovery:
            return isc, others, recovery
        return isc, others


def _find_firmware_in_system_volume(
    container: APFSContainer,
    sys_vol: VolumeInfo,
    *,
    require_sealed: bool = True,
) -> Optional[tuple[VolumeInfo, DirEntry]]:
    """Inspect one System volume and its single newest snapshot for /usr/share/firmware."""
    candidates = [sys_vol, *container.snapshot_volumes(sys_vol, max_snapshots=1)]
    saw_sealed = False
    for vol in candidates:
        if container.is_volume_sealed(vol):
            saw_sealed = True
        try:
            fw_dir = container.lookup_path(vol, ["usr", "share", "firmware"])
        except APFSRefusal as exc:
            if exc.code == "absent":
                continue
            raise
        if fw_dir.kind != DT_DIR:
            raise APFSRefusal("malformed", "/usr/share/firmware is not a directory")
        if require_sealed and not container.is_volume_sealed(vol):
            raise APFSRefusal("unsealed", f"refusing unsealed System volume {vol.name!r}")
        return vol, fw_dir
    if saw_sealed:
        raise APFSRefusal(
            "absent",
            f"sealed System volume {sys_vol.name!r} lacks /usr/share/firmware",
        )
    return None


def _resolve_system_volumes(
    container: APFSContainer,
    *,
    require_sealed: bool = True,
) -> list[tuple[VolumeInfo, DirEntry]]:
    """Collect every System volume in container holding /usr/share/firmware; refuse ambiguity."""
    sys_vols = [vol for vol in container.list_volumes() if vol.role == APFS_VOL_ROLE_SYSTEM]
    if len(sys_vols) > MAX_CANDIDATE_VOLUMES:
        raise APFSRefusal(
            "budget_exceeded",
            f"candidate System volume count {len(sys_vols)} exceeds limit {MAX_CANDIDATE_VOLUMES}",
        )

    matches: list[tuple[VolumeInfo, DirEntry]] = []
    for sys_vol in sys_vols:
        found = _find_firmware_in_system_volume(
            container, sys_vol, require_sealed=require_sealed
        )
        if found is not None:
            matches.append(found)
    if len(matches) > 1:
        names = ", ".join(v.name for v, _ in matches)
        raise APFSRefusal(
            "ambiguous",
            f"multiple System volumes hold /usr/share/firmware: {names}",
        )
    return matches


def _resolve_system_volume(
    container: APFSContainer,
    *,
    require_sealed: bool = True,
) -> Optional[tuple[VolumeInfo, DirEntry]]:
    """Find the sole sealed System volume (or its single newest snapshot) holding firmware."""
    matches = _resolve_system_volumes(container, require_sealed=require_sealed)
    return matches[0] if matches else None


def _lookup_relpath(
    container: APFSContainer,
    vol: VolumeInfo,
    start_ino: int,
    parts: list[str],
) -> DirEntry:
    cur = DirEntry(inode=start_ino, kind=DT_DIR, name="")
    for idx, part in enumerate(parts):
        if cur.kind != DT_DIR:
            raise APFSRefusal("malformed", f"non-directory component before {part!r}")
        cur = container.lookup_child(vol, cur.inode, part)
        if idx + 1 < len(parts) and cur.kind != DT_DIR:
            raise APFSRefusal("malformed", f"expected directory at {part!r}")
    return cur


def _locate_recovery_basesystem_dmg(
    container: APFSContainer,
    rec_vol: VolumeInfo,
) -> tuple[DirEntry, str]:
    """Locate arm64eBaseSystem.dmg inside the Recovery APFS volume deterministically."""
    root_entries = container.list_dir(rec_vol, ROOT_DIR_INO)
    uuid_boots: list[tuple[DirEntry, DirEntry]] = []
    for entry in root_entries:
        if entry.kind != DT_DIR or not RECOVERY_UUID_DIR_RE.fullmatch(entry.name):
            continue
        try:
            boot_entry = container.lookup_child(rec_vol, entry.inode, "boot")
        except APFSRefusal as exc:
            if exc.code == "absent":
                continue
            raise
        if boot_entry.kind != DT_DIR:
            raise APFSRefusal("malformed", f"/{entry.name}/boot is not a directory")
        uuid_boots.append((entry, boot_entry))

    if not uuid_boots:
        raise APFSRefusal("absent", "Recovery volume lacks /<UUID>/boot directory")
    if len(uuid_boots) > 1:
        raise APFSRefusal("ambiguous", "Recovery volume contains multiple /<UUID>/boot directories")

    uuid_entry, boot_entry = uuid_boots[0]
    boot_entries = container.list_dir(rec_vol, boot_entry.inode)
    has_active = any(
        (e.name.lower() if rec_vol.case_insensitive else e.name) == "active"
        for e in boot_entries
    )
    if has_active:
        active_entry = container.lookup_child(rec_vol, boot_entry.inode, "active")
        if active_entry.kind != DT_REG:
            raise APFSRefusal("malformed", "Recovery boot/active entry is not a regular file")
        raw_active = container.read_file(
            rec_vol, active_entry.inode, MAX_RECOVERY_ACTIVE_BYTES, allow_compressed=True
        )
        try:
            active_hash = bytes(raw_active).decode("ascii", errors="strict").strip()
        except UnicodeDecodeError as exc:
            raise APFSRefusal("malformed", "Recovery boot/active is not valid ASCII") from exc
        if not RECOVERY_HASH_DIR_RE.fullmatch(active_hash):
            raise APFSRefusal("malformed", "Recovery boot/active contains invalid hash directory name")
        hash_entry = container.lookup_child(rec_vol, boot_entry.inode, active_hash)
        if hash_entry.kind != DT_DIR:
            raise APFSRefusal("malformed", "Recovery boot/active target is not a directory")
        dmg_entry = _lookup_relpath(
            container, rec_vol, hash_entry.inode, RECOVERY_BASESYSTEM_RELPATH
        )
        if dmg_entry.kind != DT_REG:
            raise APFSRefusal("malformed", "Recovery BaseSystem image is not a regular file")
        return dmg_entry, f"/{uuid_entry.name}/boot/{hash_entry.name}"

    candidates: list[tuple[tuple[int, int], DirEntry, DirEntry]] = []
    for entry in boot_entries:
        if entry.kind != DT_DIR or not RECOVERY_HASH_DIR_RE.fullmatch(entry.name):
            continue
        try:
            dmg_entry = _lookup_relpath(
                container, rec_vol, entry.inode, RECOVERY_BASESYSTEM_RELPATH
            )
        except APFSRefusal as exc:
            if exc.code == "absent":
                continue
            raise
        if dmg_entry.kind != DT_REG:
            raise APFSRefusal("malformed", "Recovery BaseSystem image is not a regular file")
        mod_time = container.read_inode_mod_time(rec_vol, entry.inode)
        candidates.append(((mod_time, entry.inode), entry, dmg_entry))

    if not candidates:
        raise APFSRefusal("absent", "no valid Recovery BaseSystem image found")
    candidates.sort(key=lambda item: item[0], reverse=True)
    if len(candidates) > 1 and candidates[0][0] == candidates[1][0]:
        raise APFSRefusal("ambiguous", "ambiguous newest Recovery boot hash directory")
    _, best_dir, best_dmg = candidates[0]
    return best_dmg, f"/{uuid_entry.name}/boot/{best_dir.name}"


def _resolve_basesystem_volume(
    container: APFSContainer,
) -> Optional[tuple[VolumeInfo, DirEntry]]:
    """Find the sole sealed BaseSystem volume inside Recovery holding /usr/share/firmware."""
    vols = container.list_volumes()
    candidates = [v for v in vols if v.role == APFS_VOL_ROLE_SYSTEM]
    if not candidates:
        candidates = [v for v in vols if v.role == APFS_VOL_ROLE_NONE]
    if len(candidates) > MAX_CANDIDATE_VOLUMES:
        raise APFSRefusal(
            "budget_exceeded",
            f"candidate BaseSystem volume count {len(candidates)} exceeds limit {MAX_CANDIDATE_VOLUMES}",
        )
    matches: list[tuple[VolumeInfo, DirEntry]] = []
    for vol in candidates:
        found = _find_firmware_in_system_volume(container, vol, require_sealed=True)
        if found is not None:
            matches.append(found)
    if len(matches) > 1:
        names = ", ".join(v.name for v, _ in matches)
        raise APFSRefusal(
            "ambiguous",
            f"multiple BaseSystem volumes hold /usr/share/firmware: {names}",
        )
    return matches[0] if matches else None


def _open_recovery_basesystem_container(
    media: Media,
    budget: RunBudget,
) -> tuple[APFSContainer, VolumeInfo]:
    """Open the sealed inner APFS BaseSystem volume inside a Recovery container."""
    rec_cont = APFSContainer(media, budget=budget)
    rec_vol = rec_cont.find_volume_by_role(APFS_VOL_ROLE_RECOVERY)
    dmg_entry, _rel = _locate_recovery_basesystem_dmg(rec_cont, rec_vol)
    dmg_media = rec_cont.open_decmpfs8_media(rec_vol, dmg_entry.inode)
    part_off, part_len = parse_gpt_single_apfs_partition(dmg_media)
    part_media = SliceMedia(
        dmg_media,
        part_off,
        part_len,
        allow_trailing_zeros=True,
        max_trailing_zeros=MAX_GPT_TRAILING_PAD_BYTES,
    )
    inner_cont = APFSContainer(part_media, budget=budget)
    inner_res = _resolve_basesystem_volume(inner_cont)
    if inner_res is None:
        raise APFSRefusal(
            "absent",
            "Recovery BaseSystem image lacks a sealed volume with /usr/share/firmware",
        )
    return inner_cont, inner_res[0]


def map_wifi_filename(
    chip: str,
    step: str,
    board_short: str,
    filename: str,
    antenna_sku: Optional[str],
) -> Optional[str]:
    """Map one Wi-Fi firmware filename to its target brcmfmac relative path."""
    if (
        not _is_clean_ascii(filename)
        or not _is_clean_ascii(chip)
        or not _is_clean_ascii(step)
        or not _is_clean_ascii(board_short)
    ):
        return None
    if antenna_sku is not None and not _is_clean_ascii(antenna_sku):
        return None

    prefix = f"brcm/brcmfmac{chip}{step.lower()}-pcie"

    m_nv = WIFI_NVRAM_RE.fullmatch(filename)
    if m_nv:
        f_board = m_nv.group("board")
        if f_board.lower() != board_short.lower():
            return None
        f_sku = m_nv.group("sku")
        if antenna_sku and f_sku and f_sku.lower() != antenna_sku.lower():
            return None
        parts = [f"apple,{board_short.lower()}", m_nv.group("mod")]
        if m_nv.group("vendor"):
            parts.append(m_nv.group("vendor"))
        if m_nv.group("ver"):
            parts.append(m_nv.group("ver"))
        if f_sku:
            parts.append(antenna_sku if antenna_sku else f_sku)
        return f"{prefix}.{'-'.join(parts)}.txt"

    for src_ext, dst_ext in WIFI_EXT_MAP.items():
        if not filename.endswith(src_ext):
            continue
        stem = filename[: -len(src_ext)]
        low_stem = stem.lower()
        low_board = board_short.lower()
        if low_stem == low_board:
            return f"{prefix}.apple,{low_board}{dst_ext}"
        if low_stem.startswith(low_board + "-"):
            f_sku = stem[len(board_short) + 1 :]
            if not re.fullmatch(r"[A-Za-z0-9]+", f_sku):
                return None
            if antenna_sku and f_sku.lower() != antenna_sku.lower():
                return None
            out_sku = antenna_sku if antenna_sku else f_sku
            return f"{prefix}.apple,{low_board}-{out_sku}{dst_ext}"
    return None


def parse_bt_filename(filename: str, board_short: str) -> Optional[tuple[str, str, Optional[str], str, int]]:
    """Parse one Bluetooth firmware filename for board_short."""
    if not _is_clean_ascii(filename) or not _is_clean_ascii(board_short):
        return None
    m = BT_CHIP_PREFIX_RE.fullmatch(filename)
    if not m:
        return None
    chip, step, body, ext = m.group(1), m.group(2).lower(), m.group(3), m.group(4)
    tokens = [t for t in body.split("_") if t]
    low_tokens = [t.lower() for t in tokens]
    target = board_short.lower()
    if target not in low_tokens and f"{target}es2" not in low_tokens:
        return None

    vendor: Optional[str] = None
    for idx, tok in enumerate(tokens):
        if tok == "OS" and idx + 1 < len(tokens):
            raw_v = tokens[idx + 1].upper()
            if raw_v in BT_VENDOR_MAP:
                vendor = BT_VENDOR_MAP[raw_v]
            elif len(raw_v) == 1 and raw_v.isalpha():
                vendor = raw_v.lower()
            break

    is_dev = any(
        t in ("DEV", "DEVK") or t.startswith("DEV.") or t.endswith(".DEV")
        for t in tokens
    )
    is_mfg = "MFG" in tokens
    is_macos = "macOS" in tokens
    priority = (4 if is_macos else 0) + (2 if not is_mfg else 0) + (1 if not is_dev else 0)
    return chip, step, vendor, ext, priority


def extract_wifi_from_container(
    container: APFSContainer,
    sys_vol: VolumeInfo,
    board_type: str,
    antenna_sku: Optional[str],
    source_label: str,
    budget: Optional[RunBudget] = None,
) -> list[StagedFile]:
    """Extract per-board Broadcom Wi-Fi firmware from the System APFS volume."""
    if not board_type.startswith("apple,"):
        raise ExtractError(f"unexpected Wi-Fi board_type {board_type!r}")
    run_budget = budget if budget is not None else container.budget
    board_short = board_type.split(",", 1)[1]
    wifi_root = container.lookup_path(sys_vol, MACOS_WIFI_PATH)
    if wifi_root.kind != DT_DIR:
        raise APFSRefusal("malformed", "/usr/share/firmware/wifi is not a directory")

    staged: dict[str, StagedFile] = {}
    for subdir in container.list_dir(sys_vol, wifi_root.inode):
        if subdir.kind != DT_DIR:
            continue
        m_dir = WIFI_CHIP_DIR_RE.fullmatch(subdir.name)
        if not m_dir:
            continue
        chip, step = m_dir.group(1), m_dir.group(2)
        entries = container.list_dir(sys_vol, subdir.inode)
        inode_cache: dict[int, bytes | bytearray] = {}

        for entry in entries:
            if entry.kind not in (DT_REG, DT_LNK):
                continue
            rel = map_wifi_filename(chip, step, board_short, entry.name, antenna_sku)
            if rel is None:
                continue
            validate_relpath(rel)
            if rel in staged:
                raise ExtractError(f"ambiguous duplicate firmware target {rel!r}")
            run_budget.charge_staged_file()
            target = container.resolve_dir_entry(sys_vol, entries, entry)
            if target.inode in inode_cache:
                data = inode_cache[target.inode]
            else:
                data = container.read_file(
                    sys_vol, target.inode, MAX_WIFI_FILE_BYTES, allow_compressed=True
                )
                inode_cache[target.inode] = data
            staged[rel] = StagedFile(
                relpath=rel,
                data=data,
                mode=0o644,
                subsystem="wifi",
                source=source_label,
            )
    return [staged[k] for k in sorted(staged)]


def extract_bluetooth_from_container(
    container: APFSContainer,
    sys_vol: VolumeInfo,
    board_type: str,
    source_label: str,
    budget: Optional[RunBudget] = None,
) -> list[StagedFile]:
    """Extract per-board Broadcom Bluetooth firmware from the System APFS volume."""
    if not board_type.startswith("apple,"):
        raise ExtractError(f"unexpected Bluetooth board_type {board_type!r}")
    run_budget = budget if budget is not None else container.budget
    board_short = board_type.split(",", 1)[1]
    bt_dir = container.lookup_path(sys_vol, MACOS_BT_PATH)
    if bt_dir.kind != DT_DIR:
        raise APFSRefusal("malformed", "/usr/share/firmware/bluetooth is not a directory")

    entries = container.list_dir(sys_vol, bt_dir.inode)
    inode_cache: dict[int, bytes | bytearray] = {}

    best: dict[tuple[str, str, Optional[str], str], tuple[int, str, DirEntry]] = {}
    for entry in entries:
        if entry.kind not in (DT_REG, DT_LNK):
            continue
        parsed = parse_bt_filename(entry.name, board_short)
        if parsed is None:
            continue
        chip, step, vendor, ext, prio = parsed
        key = (chip, step, vendor, ext)
        prev = best.get(key)
        if prev is not None and prio == prev[0] and entry.name.lower() == prev[1].lower():
            raise ExtractError(f"ambiguous duplicate Bluetooth firmware entry {entry.name!r}")
        if prev is None or (prio, entry.name) > (prev[0], prev[1]):
            best[key] = (prio, entry.name, entry)

    staged: dict[str, StagedFile] = {}
    vendors_per_chip_ext: dict[tuple[str, str, str], list[Optional[str]]] = {}
    for (chip, step, vendor, ext) in best:
        vendors_per_chip_ext.setdefault((chip, step, ext), []).append(vendor)

    ordered_items = sorted(
        best.items(),
        key=lambda kv: (kv[0][0], kv[0][1], kv[0][2] is None, kv[0][2] or "", kv[0][3]),
    )
    for (chip, step, vendor, ext), (_prio, _fname, entry) in ordered_items:
        run_budget.charge_staged_file()
        target = container.resolve_dir_entry(sys_vol, entries, entry)
        if target.inode in inode_cache:
            data = inode_cache[target.inode]
        else:
            data = container.read_file(
                sys_vol, target.inode, MAX_BT_FILE_BYTES, allow_compressed=True
            )
            inode_cache[target.inode] = data
        if vendor is not None:
            rel = validate_relpath(f"brcm/brcmbt{chip}{step}-{board_type}-{vendor}.{ext}")
            if rel in staged:
                raise ExtractError(f"ambiguous duplicate firmware target {rel!r}")
            staged[rel] = StagedFile(relpath=rel, data=data, mode=0o644, subsystem="bluetooth", source=source_label)
            if len(vendors_per_chip_ext[(chip, step, ext)]) == 1:
                fallback = validate_relpath(f"brcm/brcmbt{chip}{step}-{board_type}.{ext}")
                if fallback in staged:
                    raise ExtractError(f"ambiguous duplicate firmware target {fallback!r}")
                run_budget.charge_staged_file()
                staged[fallback] = StagedFile(
                    relpath=fallback, data=data, mode=0o644, subsystem="bluetooth", source=source_label
                )
        else:
            rel = validate_relpath(f"brcm/brcmbt{chip}{step}-{board_type}.{ext}")
            if rel in staged:
                raise ExtractError(f"ambiguous duplicate firmware target {rel!r}")
            staged[rel] = StagedFile(relpath=rel, data=data, mode=0o644, subsystem="bluetooth", source=source_label)
    return [staged[k] for k in sorted(staged)]


def _isp_setfile_header_valid(hdr: tuple[int, ...]) -> bool:
    """Validate the 8 big-endian u32 header fields of an Apple ISP setfile."""
    return (
        hdr[2] == 0
        and hdr[3] == 0
        and (hdr[4] & 0xFF000000) == hdr[4]
        and hdr[4] != 0
        and (hdr[5] & 0xFFFF0000) == hdr[5]
        and hdr[5] != 0
        and hdr[6] == 0
        and hdr[7] == 0x3C00000
    )


def _isp_daemon_candidates(isp_compat: list[str]) -> tuple[str, ...]:
    """Select the Apple camera daemon(s) matching the SoC ISP compatible list."""
    compat_lower = " ".join(isp_compat).lower()
    if any(m in compat_lower for m in ISP_H13_H14_COMPAT_MARKERS):
        return (ISP_H13_DAEMON,)
    if any(
        m in compat_lower
        for m in ("t8122", "t6030", "t6031", "t6034", "t8132", "t6040", "t6041", "t8140", "t8142", "t6050")
    ):
        return (ISP_H16_DAEMON,)
    return (ISP_H13_DAEMON, ISP_H16_DAEMON)


def extract_isp_setfiles_from_bytes(
    data: bytes | bytearray | memoryview,
    source_label: str,
    existing: Optional[dict[str, StagedFile]] = None,
) -> dict[str, StagedFile]:
    """Scan a 4 KiB-aligned camera daemon image for known ISP sensor setfiles.

    Identical copies across fat Mach-O slices are deduplicated; conflicting
    payloads for the same setfile name raise ExtractError. Tuning file contents
    beyond the header are not parsed further because they come from the sealed
    system volume.
    """
    staged: dict[str, StagedFile] = {} if existing is None else existing
    mv = memoryview(data)
    data_len = len(mv)
    limit = data_len - 32
    offset = 0
    while offset <= limit:
        hdr = struct.unpack_from(">8I", mv, offset)
        if not _isp_setfile_header_valid(hdr):
            offset += ISP_SETFILE_ALIGNMENT
            continue
        spec = ISP_SETFILES.get(hdr[0])
        if spec is None:
            offset += ISP_SETFILE_ALIGNMENT
            continue
        name, target_size, raw_size = spec
        if offset + raw_size > data_len:
            raise ExtractError(f"truncated ISP setfile {name!r} at offset {offset:#x}")
        rel = validate_relpath(f"apple/isp_{name}.dat")
        raw_slice = mv[offset : offset + raw_size]
        prev = staged.get(rel)
        if prev is not None:
            # Compare duplicate slices directly via memoryview before copying.
            if memoryview(prev.data)[:raw_size] != raw_slice:
                raise ExtractError(f"conflicting ISP setfile payloads for {rel!r}")
        else:
            if target_size > raw_size:
                buf = bytearray(target_size)
                buf[:raw_size] = raw_slice
                payload: bytes | bytearray = buf
            else:
                payload = bytes(raw_slice)
            staged[rel] = StagedFile(
                relpath=rel,
                data=payload,
                mode=0o644,
                subsystem="isp",
                source=source_label,
            )
        stride = (raw_size + ISP_SETFILE_ALIGNMENT - 1) & ~(ISP_SETFILE_ALIGNMENT - 1)
        offset += max(ISP_SETFILE_ALIGNMENT, stride)
    return staged


def extract_isp_from_container(
    container: APFSContainer,
    sys_vol: VolumeInfo,
    isp_compat: list[str],
    source_label: str,
    budget: Optional[RunBudget] = None,
) -> list[StagedFile]:
    """Extract ISP camera sensor tuning setfiles from sealed macOS System volume."""
    run_budget = budget if budget is not None else container.budget
    sbin_dir = container.lookup_path(sys_vol, MACOS_ISP_DAEMON_DIR)
    if sbin_dir.kind != DT_DIR:
        raise APFSRefusal("malformed", "/usr/sbin is not a directory")
    entries = container.list_dir(sys_vol, sbin_dir.inode)
    by_name = {e.name: e for e in entries if e.kind in (DT_REG, DT_LNK)}

    staged: dict[str, StagedFile] = {}
    for daemon_name in _isp_daemon_candidates(isp_compat):
        entry = by_name.get(daemon_name)
        if entry is None:
            continue
        target = container.resolve_dir_entry(sys_vol, entries, entry)
        data = container.read_file(
            sys_vol, target.inode, MAX_ISP_DAEMON_BYTES, allow_compressed=True
        )
        extract_isp_setfiles_from_bytes(data, source_label, existing=staged)
        del data

    result = [staged[k] for k in sorted(staged)]
    for _ in result:
        run_budget.charge_staged_file()
    return result


def verify_isc_ownership(container: APFSContainer, expected_preboot_uuid: str) -> None:
    """Verify that an iBootSystemContainer belongs to this boot via Preboot/<UUID>."""
    preboot = container.find_volume_by_role(APFS_VOL_ROLE_PREBOOT)
    try:
        entry = container.lookup_child(preboot, 2, expected_preboot_uuid, case_insensitive=True)
    except APFSRefusal as exc:
        if exc.code == "absent":
            raise APFSRefusal("foreign", "iBootSystemContainer does not hold this boot's preboot UUID") from exc
        raise
    if entry.kind != DT_DIR:
        raise APFSRefusal("foreign", "preboot UUID entry is not a directory")


def extract_touchid_from_container(
    container: APFSContainer,
    profile: MachineProfile,
    source_label: str,
    verify_preboot: bool = True,
    budget: Optional[RunBudget] = None,
) -> list[StagedFile]:
    """Extract Touch ID calibration records from the verified container."""
    run_budget = budget if budget is not None else container.budget
    if verify_preboot:
        if not profile.preboot_uuid:
            raise APFSRefusal("unbound", "missing /chosen/apfs-preboot-uuid in device tree")
        verify_isc_ownership(container, profile.preboot_uuid)

    hw_vol = container.find_volume_by_role(APFS_VOL_ROLE_HARDWARE)
    fdr_dir = container.lookup_path(hw_vol, FACTORY_DATA_PATH)
    if fdr_dir.kind != DT_DIR:
        raise APFSRefusal("malformed", "factory data path is not a directory")

    entries = container.list_dir(hw_vol, fdr_dir.inode)
    cals: list[tuple[str, str, DirEntry]] = []
    roots: list[tuple[str, DirEntry]] = []
    seals: list[DirEntry] = []
    trust_current_entry: Optional[DirEntry] = None
    trust_named_entries: list[tuple[str, DirEntry]] = []

    for entry in entries:
        name = entry.name
        if name.startswith(("FSCl-", "FSC2-")):
            if entry.kind != DT_REG:
                raise APFSRefusal("malformed", f"Touch ID record {name!r} is not regular file")
            cals.append((name[:4], name[5:], entry))
        elif name.startswith("MSRk-"):
            if entry.kind != DT_REG:
                raise APFSRefusal("malformed", f"MSRk record {name!r} is not regular file")
            roots.append((name[5:], entry))
        elif name.startswith("seal-"):
            if entry.kind != DT_REG:
                raise APFSRefusal("malformed", "seal record is not regular file")
            seals.append(entry)
        elif name == "trustobject-current":
            if entry.kind != DT_REG:
                raise APFSRefusal("malformed", "trustobject-current is not regular file")
            trust_current_entry = entry
        elif name.startswith("trustobject-"):
            if entry.kind != DT_REG:
                raise APFSRefusal("malformed", "trustobject record is not regular file")
            if len(trust_named_entries) >= MAX_TRUST_OBJECTS:
                raise APFSRefusal("too_large", "too many trustobject records")
            trust_named_entries.append((name[len("trustobject-") :], entry))

    if len(cals) == 0:
        raise APFSRefusal("absent", "no Touch ID calibration record found")
    if len(cals) > 1:
        raise APFSRefusal("ambiguous", "multiple Touch ID calibration records found")
    if len(roots) > 1:
        raise APFSRefusal("ambiguous", "multiple MSRk records found")

    _cal_kind, cal_sensor, cal_entry = cals[0]
    if roots and roots[0][0] != cal_sensor:
        raise APFSRefusal("mismatched", "calibration and MSRk records reference different sensors")

    sealing_cache: Optional[tuple[bytes, bytes]] = None

    def load_sealing() -> tuple[bytes, bytes]:
        nonlocal sealing_cache
        if sealing_cache is not None:
            return sealing_cache
        if len(seals) != 1:
            raise APFSRefusal("ambiguous" if seals else "absent", "expected exactly one seal record")
        seal_bytes = container.read_file(hw_vol, seals[0].inode, MAX_TOUCHID_RECORD_BYTES, allow_compressed=False)
        try:
            validate_im4m(seal_bytes, parse_whole_sequence(seal_bytes))
        except DERError as exc:
            raise APFSRefusal("malformed", f"invalid seal manifest: {exc}") from exc

        cur_bytes = (
            container.read_file(hw_vol, trust_current_entry.inode, MAX_TOUCHID_RECORD_BYTES, allow_compressed=False)
            if trust_current_entry is not None
            else None
        )
        named_pairs = [
            (
                digest_hex,
                container.read_file(hw_vol, e.inode, MAX_TOUCHID_RECORD_BYTES, allow_compressed=False),
            )
            for digest_hex, e in trust_named_entries
        ]
        try:
            trust_bytes = select_verified_trust_bundle(cur_bytes, named_pairs)
        except DERError as exc:
            raise APFSRefusal("malformed", f"invalid trust bundle: {exc}") from exc
        sealing_cache = (seal_bytes, trust_bytes)
        return sealing_cache

    run_budget.charge_staged_file()
    cal_raw = container.read_file(hw_vol, cal_entry.inode, MAX_TOUCHID_RECORD_BYTES, allow_compressed=False)
    try:
        outer = parse_whole_sequence(cal_raw)
        first_children = iter_children(cal_raw, outer, allow_high_tag=True)
        if not first_children:
            raise DERError("empty outer SEQUENCE")
        first_tag = first_children[0].content(cal_raw)
        if first_tag == b"comb":
            validate_combined_record(cal_raw, [b"FSCl", b"FSC2"])
            cal_out = cal_raw
        elif first_tag == b"IMG4":
            seal_bytes, trust_bytes = load_sealing()
            cal_out = build_combined_record(cal_raw, seal_bytes, trust_bytes, [b"FSC2"])
        else:
            raise DERError(f"unexpected outer record tag {first_tag!r}")
    except DERError as exc:
        raise APFSRefusal("malformed", f"invalid Touch ID calibration DER: {exc}") from exc

    cal_rel = validate_relpath(profile.touchid_cal_fw or "apple/mesa_calibration.bin")
    staged: list[StagedFile] = [
        StagedFile(
            relpath=cal_rel,
            data=cal_out,
            mode=0o600,
            subsystem="touchid",
            source=source_label,
        )
    ]

    if profile.touchid_msrk_fw or roots:
        if not roots:
            raise APFSRefusal("absent", "device tree requires MSRk root key, but none found")
        msrk_raw = container.read_file(hw_vol, roots[0][1].inode, MAX_TOUCHID_RECORD_BYTES, allow_compressed=False)
        seal_bytes, trust_bytes = load_sealing()
        try:
            msrk_out = build_combined_record(msrk_raw, seal_bytes, trust_bytes, [b"MSRk"])
        except DERError as exc:
            raise APFSRefusal("malformed", f"invalid MSRk DER: {exc}") from exc
        if profile.touchid_msrk_fw:
            msrk_rel = validate_relpath(profile.touchid_msrk_fw)
            run_budget.charge_staged_file()
            staged.append(
                StagedFile(
                    relpath=msrk_rel,
                    data=msrk_out,
                    mode=0o600,
                    subsystem="touchid",
                    source=source_label,
                )
            )

    return staged


def _write_all_fd(fd: int, data: bytes | bytearray) -> None:
    view = memoryview(data)
    written = 0
    while written < len(view):
        n = os.write(fd, view[written:])
        if n <= 0:
            raise OSError("short write staging file")
        written += n


def _fsync_dir(path: Path) -> None:
    flags = os.O_RDONLY | getattr(os, "O_DIRECTORY", 0) | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_CLOEXEC", 0)
    try:
        fd = os.open(path, flags)
    except OSError:
        return
    try:
        os.fsync(fd)
    except OSError:
        pass
    finally:
        os.close(fd)


def _validate_output_dir_raw(output_dir: Path | str) -> Path:
    """Validate raw output_dir string before Path/resolve normalization."""
    raw = os.fspath(output_dir)
    if not raw or "\x00" in raw:
        raise ExtractError(f"invalid output directory {output_dir!r}")
    stripped = raw.rstrip("/")
    if not stripped:
        raise ExtractError(f"refusing to wipe or stage into protected path {output_dir!r}")
    leaf = stripped.rsplit("/", 1)[-1]
    if leaf in ("", ".", ".."):
        raise ExtractError(f"output directory {output_dir!r} must not end in '.' or '..'")
    return Path(raw)


def _ensure_safe_output_dir(output_dir: Path | str, create_parent: bool = True) -> Path:
    path = _validate_output_dir_raw(output_dir)
    if path.is_symlink():
        raise ExtractError(f"output directory {path} must not be a symlink")
    # Check raw normalized path against FORBIDDEN_OUTPUT_DIRS before creating any parent.
    raw_norm = Path(os.path.normpath(str(path)))
    if raw_norm in FORBIDDEN_OUTPUT_DIRS or len(raw_norm.parts) < 3:
        raise ExtractError(f"refusing to wipe or stage into protected path {path}")
    if create_parent and not path.parent.exists():
        path.parent.mkdir(parents=True, mode=0o755, exist_ok=True)
    resolved_parent = path.parent.resolve()
    candidate = resolved_parent / path.name
    if candidate in FORBIDDEN_OUTPUT_DIRS or len(candidate.parts) < 3:
        raise ExtractError(f"refusing to wipe or stage into protected path {path}")

    if path.exists():
        st = os.lstat(path)
        if not stat.S_ISDIR(st.st_mode):
            raise ExtractError(f"output path {path} exists and is not a directory")
    return path


def wipe_output_dir(output_dir: Path | str) -> int:
    """Remove every pre-existing entry inside output_dir safely."""
    out_path = _ensure_safe_output_dir(output_dir)
    if not out_path.exists():
        out_path.mkdir(parents=True, mode=0o755)
        return 0
    removed = 0
    for child in list(out_path.iterdir()):
        st = os.lstat(child)
        if stat.S_ISDIR(st.st_mode) and not stat.S_ISLNK(st.st_mode):
            shutil.rmtree(child)
        else:
            os.unlink(child)
        removed += 1
    return removed


def _cleanup_failed_manifest(output_dir: Path, manifest_path: Optional[Path]) -> None:
    """Remove only this run's manifest file without touching output_dir."""
    if manifest_path is None:
        return
    try:
        if not str(manifest_path) or str(manifest_path) == ".":
            return
        st = os.lstat(manifest_path)
        if stat.S_ISREG(st.st_mode) and not stat.S_ISLNK(st.st_mode):
            lock_path = output_dir.parent.resolve() / STAGING_LOCK_NAME
            if manifest_path.resolve() != lock_path:
                os.unlink(manifest_path)
                _fsync_dir(manifest_path.parent)
    except OSError:
        pass


def _cleanup_failed_output(
    output_dir: Path | str,
    manifest_path: Optional[Path] = None,
) -> None:
    """Remove any pre-existing output_dir after a failed run so no stale firmware remains."""
    try:
        out_path = _ensure_safe_output_dir(output_dir, create_parent=False)
    except ExtractError:
        out_path = Path(os.fspath(output_dir))
    else:
        if out_path.exists():
            try:
                shutil.rmtree(out_path)
                _fsync_dir(out_path.parent)
            except OSError:
                try:
                    wipe_output_dir(out_path)
                except (ExtractError, OSError):
                    pass

    _cleanup_failed_manifest(out_path, manifest_path)


def _validate_manifest_path(output_dir: Path, manifest_path: Optional[Path]) -> None:
    if manifest_path is not None:
        if not str(manifest_path) or str(manifest_path) == ".":
            raise ExtractError(f"invalid manifest path {manifest_path!r}")
        if manifest_path.is_symlink():
            raise ExtractError(f"manifest path {manifest_path} must not be a symlink")
        if manifest_path.exists() and manifest_path.is_dir():
            raise ExtractError(f"manifest path {manifest_path} is a directory")
        resolved_manifest = manifest_path.resolve()
        if resolved_manifest.is_relative_to((output_dir.parent.resolve() / output_dir.name)):
            raise ExtractError("manifest_path must live outside firmware output_dir")
        if resolved_manifest == (output_dir.parent.resolve() / STAGING_LOCK_NAME):
            raise ExtractError(f"manifest_path must not collide with staging lock {STAGING_LOCK_NAME}")


_STALE_TMP_SUFFIX_RE = re.compile(
    r"^(?:\.tmp(?:\.[A-Za-z0-9._-]+)?|\.[0-9]+\.[0-9a-f]+\.tmp|\.old\.[0-9]+\.[0-9a-f]+)$"
)
_SUBDIR_TMP_RE = re.compile(r"^\..+\.[0-9]+\.[0-9a-f]+\.tmp$")
STAGING_LOCK_NAME = ".fwextract.lock"


@contextlib.contextmanager
def _staging_lock(output_dir: Path | str) -> Iterator[None]:
    """Acquire an exclusive non-blocking flock in output_dir.parent for staging."""
    out_path = _ensure_safe_output_dir(output_dir, create_parent=True)
    lock_path = out_path.parent / STAGING_LOCK_NAME
    flags = (
        os.O_CREAT
        | os.O_RDWR
        | getattr(os, "O_NOFOLLOW", 0)
        | getattr(os, "O_CLOEXEC", 0)
    )
    try:
        fd = os.open(lock_path, flags, 0o600)
    except OSError as exc:
        raise ExtractError(f"cannot open staging lock {lock_path}: {exc}") from exc
    try:
        try:
            os.fchmod(fd, 0o600)
        except OSError:
            pass
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as exc:
            raise ExtractError(
                f"another fwextract instance holds staging lock {lock_path}"
            ) from exc
        try:
            yield
        finally:
            try:
                fcntl.flock(fd, fcntl.LOCK_UN)
            except OSError:
                pass
    finally:
        os.close(fd)


def _cleanup_stale_dot_entries(
    output_dir: Path,
    manifest_path: Optional[Path] = None,
    *,
    include_subdir_tmps: bool = False,
) -> int:
    """Remove leftover temporary dot-folders/files from interrupted runs."""
    targets: list[tuple[Path, str]] = [(output_dir.parent, output_dir.name)]
    if manifest_path is not None and str(manifest_path) not in ("", "."):
        targets.append((manifest_path.parent, manifest_path.name))
    removed = 0
    synced_parents: set[Path] = set()
    for parent, base_name in targets:
        if not parent.is_dir():
            continue
        prefix = f".{base_name}"
        parent_removed = 0
        for child in list(parent.iterdir()):
            name = child.name
            if name == STAGING_LOCK_NAME or not name.startswith(prefix):
                continue
            suffix = name[len(prefix) :]
            if not _STALE_TMP_SUFFIX_RE.fullmatch(suffix):
                continue
            try:
                st = os.lstat(child)
                if stat.S_ISDIR(st.st_mode) and not stat.S_ISLNK(st.st_mode):
                    shutil.rmtree(child)
                else:
                    os.unlink(child)
                parent_removed += 1
            except OSError:
                pass
        if parent_removed:
            removed += parent_removed
            if parent not in synced_parents:
                _fsync_dir(parent)
                synced_parents.add(parent)

    if include_subdir_tmps and output_dir.is_dir() and not output_dir.is_symlink():
        for sub_name in ("apple", "brcm"):
            sub = output_dir / sub_name
            if not sub.is_dir() or sub.is_symlink():
                continue
            sub_removed = 0
            for child in list(sub.iterdir()):
                if not _SUBDIR_TMP_RE.fullmatch(child.name):
                    continue
                try:
                    st = os.lstat(child)
                    if stat.S_ISREG(st.st_mode) and not stat.S_ISLNK(st.st_mode):
                        os.unlink(child)
                        sub_removed += 1
                except OSError:
                    pass
            if sub_removed:
                removed += sub_removed
                _fsync_dir(sub)
    return removed


def _validate_stage_batch(
    files: list[StagedFile],
    sealed_firmware_dir: Optional[Path],
) -> None:
    if len(files) > MAX_STAGED_FILES:
        raise ExtractError(f"refusing to stage {len(files)} files (limit {MAX_STAGED_FILES})")
    total_bytes = 0
    seen_relpaths: set[str] = set()
    for item in files:
        validate_relpath(item.relpath)
        check_no_sealed_shadow(item.relpath, sealed_firmware_dir)
        if item.relpath in seen_relpaths:
            raise ExtractError(f"duplicate staged path {item.relpath!r}")
        seen_relpaths.add(item.relpath)
        if item.mode not in (0o644, 0o600):
            raise ExtractError(f"unexpected file mode {oct(item.mode)} for {item.relpath}")
        total_bytes += len(item.data)
        if total_bytes > MAX_TOTAL_STAGED_BYTES:
            raise ExtractError(
                f"total staged firmware size exceeds {MAX_TOTAL_STAGED_BYTES} bytes"
            )


def stage_files_atomically(
    output_dir: Path | str,
    files: list[StagedFile],
    manifest_path: Optional[Path] = None,
    report: Optional[ExtractionReport] = None,
    sealed_firmware_dir: Optional[Path] = DEFAULT_SEALED_FIRMWARE_DIR,
    _lock_held: bool = False,
) -> None:
    """Build files in a private 0700 temp dir and atomically swap into output_dir.

    If manifest_path is set, the manifest is validated and staged before swapping
    output_dir so a manifest write failure never publishes firmware.
    """
    out_path = _ensure_safe_output_dir(output_dir)
    if not _lock_held:
        with _staging_lock(out_path):
            _cleanup_stale_dot_entries(out_path, manifest_path=manifest_path)
            stage_files_atomically(
                output_dir=out_path,
                files=files,
                manifest_path=manifest_path,
                report=report,
                sealed_firmware_dir=sealed_firmware_dir,
                _lock_held=True,
            )
        return
    _validate_stage_batch(files, sealed_firmware_dir)
    _validate_manifest_path(out_path, manifest_path)

    open_flags = (
        os.O_CREAT
        | os.O_EXCL
        | os.O_WRONLY
        | getattr(os, "O_NOFOLLOW", 0)
        | getattr(os, "O_CLOEXEC", 0)
    )

    tmp_manifest: Optional[Path] = None
    manifest_installed = False
    stage_dir = out_path.parent / f".{out_path.name}.{os.getpid()}.{secrets.token_hex(8)}.tmp"
    os.mkdir(stage_dir, 0o700)
    os.chmod(stage_dir, 0o700)

    created_dirs: set[Path] = set()
    swapped = False
    try:
        # Stage and fsync the manifest first, before touching output_dir.
        if manifest_path is not None and report is not None:
            manifest_path.parent.mkdir(parents=True, mode=0o755, exist_ok=True)
            payload = (json.dumps(report.to_dict(), indent=2, sort_keys=True) + "\n").encode("utf-8")
            tmp_manifest = manifest_path.parent / f".{manifest_path.name}.{os.getpid()}.{secrets.token_hex(6)}.tmp"
            mfd = os.open(tmp_manifest, open_flags, 0o644)
            try:
                os.fchmod(mfd, 0o644)
                _write_all_fd(mfd, payload)
                os.fsync(mfd)
            finally:
                os.close(mfd)

        for item in files:
            subdir_name, filename = item.relpath.split("/")
            subdir = stage_dir / subdir_name
            if subdir not in created_dirs:
                os.mkdir(subdir, 0o755)
                os.chmod(subdir, 0o755)
                created_dirs.add(subdir)

            file_path = subdir / filename
            fd = os.open(file_path, open_flags, item.mode)
            try:
                os.fchmod(fd, item.mode)
                _write_all_fd(fd, item.data)
                os.fsync(fd)
            finally:
                os.close(fd)

        for subdir in created_dirs:
            _fsync_dir(subdir)
        os.chmod(stage_dir, 0o755)
        _fsync_dir(stage_dir)

        # Atomically swap the completed directory into output_dir.
        if out_path.is_symlink():
            raise ExtractError(f"output directory {out_path} must not be a symlink")
        old_dir: Optional[Path] = None
        if out_path.exists():
            old_dir = out_path.parent / f".{out_path.name}.old.{os.getpid()}.{secrets.token_hex(6)}"
            os.rename(out_path, old_dir)
            try:
                os.rename(stage_dir, out_path)
                swapped = True
            except BaseException:
                with _ignore_sigterm():
                    try:
                        os.rename(old_dir, out_path)
                    except OSError:
                        pass
                raise
        else:
            os.rename(stage_dir, out_path)
            swapped = True

        # Install the already-synced manifest; if replace fails, remove output_dir.
        if tmp_manifest is not None and manifest_path is not None:
            try:
                os.replace(tmp_manifest, manifest_path)
                manifest_installed = True
                _fsync_dir(manifest_path.parent)
            except BaseException:
                with _ignore_sigterm():
                    _cleanup_failed_output(out_path, manifest_path=manifest_path)
                    if old_dir is not None:
                        shutil.rmtree(old_dir, ignore_errors=True)
                raise

        if old_dir is not None:
            shutil.rmtree(old_dir, ignore_errors=True)
        _fsync_dir(out_path.parent)
    finally:
        with _ignore_sigterm():
            if not swapped:
                shutil.rmtree(stage_dir, ignore_errors=True)
            if tmp_manifest is not None and not manifest_installed:
                try:
                    os.unlink(tmp_manifest)
                except OSError:
                    pass


def merge_files_atomically(
    output_dir: Path | str,
    files: list[StagedFile],
    manifest_path: Optional[Path] = None,
    report: Optional[ExtractionReport] = None,
    sealed_firmware_dir: Optional[Path] = DEFAULT_SEALED_FIRMWARE_DIR,
    _lock_held: bool = False,
) -> None:
    """Atomically add/update only `files` inside output_dir without touching other files.

    Each file is written to a temporary sibling in its target subdirectory,
    fsynced, and installed with os.replace(). Pre-existing files from other
    subsystems are never wiped or modified.
    """
    out_path = _ensure_safe_output_dir(output_dir)
    if not _lock_held:
        with _staging_lock(out_path):
            _cleanup_stale_dot_entries(
                out_path, manifest_path=manifest_path, include_subdir_tmps=True
            )
            merge_files_atomically(
                output_dir=out_path,
                files=files,
                manifest_path=manifest_path,
                report=report,
                sealed_firmware_dir=sealed_firmware_dir,
                _lock_held=True,
            )
        return
    _validate_stage_batch(files, sealed_firmware_dir)
    _validate_manifest_path(out_path, manifest_path)

    open_flags = (
        os.O_CREAT
        | os.O_EXCL
        | os.O_WRONLY
        | getattr(os, "O_NOFOLLOW", 0)
        | getattr(os, "O_CLOEXEC", 0)
    )

    tmp_manifest: Optional[Path] = None
    manifest_installed = False
    staged_pairs: list[tuple[Path, Path]] = []
    touched_subdirs: set[Path] = set()
    try:
        # Stage and fsync the manifest first, before touching output_dir.
        if manifest_path is not None and report is not None:
            manifest_path.parent.mkdir(parents=True, mode=0o755, exist_ok=True)
            payload = (json.dumps(report.to_dict(), indent=2, sort_keys=True) + "\n").encode("utf-8")
            tmp_manifest = manifest_path.parent / f".{manifest_path.name}.{os.getpid()}.{secrets.token_hex(6)}.tmp"
            mfd = os.open(tmp_manifest, open_flags, 0o644)
            try:
                os.fchmod(mfd, 0o644)
                _write_all_fd(mfd, payload)
                os.fsync(mfd)
            finally:
                os.close(mfd)

        if files:
            if not out_path.exists():
                os.mkdir(out_path, 0o755)
                os.chmod(out_path, 0o755)
                _fsync_dir(out_path.parent)
            elif out_path.is_symlink() or not stat.S_ISDIR(os.lstat(out_path).st_mode):
                raise ExtractError(f"output directory {out_path} is not a real directory")

            for item in files:
                subdir_name, filename = item.relpath.split("/")
                subdir = out_path / subdir_name
                if subdir.is_symlink():
                    raise ExtractError(f"target subdirectory {subdir} must not be a symlink")
                if not subdir.exists():
                    os.mkdir(subdir, 0o755)
                    os.chmod(subdir, 0o755)
                    _fsync_dir(out_path)
                elif not stat.S_ISDIR(os.lstat(subdir).st_mode):
                    raise ExtractError(f"target subdirectory {subdir} is not a directory")

                target_path = subdir / filename
                if target_path.is_symlink():
                    raise ExtractError(f"refusing to replace symlink target {target_path}")
                tmp_path = subdir / f".{filename}.{os.getpid()}.{secrets.token_hex(6)}.tmp"
                fd = os.open(tmp_path, open_flags, item.mode)
                staged_pairs.append((tmp_path, target_path))
                try:
                    os.fchmod(fd, item.mode)
                    _write_all_fd(fd, item.data)
                    os.fsync(fd)
                finally:
                    os.close(fd)
                touched_subdirs.add(subdir)

            for idx, (tmp_path, target_path) in enumerate(staged_pairs):
                os.replace(tmp_path, target_path)
                staged_pairs[idx] = (tmp_path, tmp_path)  # mark installed
            for subdir in touched_subdirs:
                _fsync_dir(subdir)
            _fsync_dir(out_path)

        if tmp_manifest is not None and manifest_path is not None:
            os.replace(tmp_manifest, manifest_path)
            manifest_installed = True
            _fsync_dir(manifest_path.parent)
    finally:
        with _ignore_sigterm():
            for tmp_path, target_path in staged_pairs:
                if tmp_path != target_path:
                    try:
                        os.unlink(tmp_path)
                    except OSError:
                        pass
            if tmp_manifest is not None and not manifest_installed:
                try:
                    os.unlink(tmp_manifest)
                except OSError:
                    pass


def _read_als_calibration_source(src_path: Path) -> Optional[bytes]:
    """Read and validate the per-machine ALS calibration file strictly read-only.

    Refuses symlink parent directories, symlink leaves (including dangling),
    non-regular files, empty files, and files exceeding MAX_ALS_CAL_BYTES.
    Returns None when the source path (or its parent directory) does not exist.
    """
    parent_flags = (
        os.O_RDONLY
        | getattr(os, "O_DIRECTORY", 0)
        | getattr(os, "O_NOFOLLOW", 0)
        | getattr(os, "O_CLOEXEC", 0)
    )
    try:
        parent_fd = os.open(src_path.parent, parent_flags)
    except FileNotFoundError:
        return None
    except OSError as exc:
        if exc.errno in (errno.ELOOP, errno.ENOTDIR) and src_path.parent.is_symlink():
            raise ExtractError(
                f"ALS calibration source parent {src_path.parent} must not be a symlink"
            ) from exc
        raise ExtractError(
            f"cannot open ALS calibration source parent {src_path.parent}: {exc}"
        ) from exc

    file_flags = (
        os.O_RDONLY
        | getattr(os, "O_NOFOLLOW", 0)
        | getattr(os, "O_CLOEXEC", 0)
        | getattr(os, "O_NONBLOCK", 0)
    )
    fd = -1
    try:
        try:
            fd = os.open(src_path.name, file_flags, dir_fd=parent_fd)
        except FileNotFoundError:
            return None
        except OSError as exc:
            if exc.errno == errno.ELOOP:
                raise ExtractError(
                    f"ALS calibration source {src_path} must not be a symlink"
                ) from exc
            raise ExtractError(
                f"cannot open ALS calibration source {src_path}: {exc}"
            ) from exc

        try:
            st = os.fstat(fd)
            if not stat.S_ISREG(st.st_mode):
                raise ExtractError(
                    f"ALS calibration source {src_path} is not a regular file"
                )
            if st.st_size > MAX_ALS_CAL_BYTES:
                raise ExtractError(
                    f"ALS calibration source {src_path} exceeds {MAX_ALS_CAL_BYTES} bytes"
                )
            chunks: list[bytes] = []
            total = 0
            while total <= MAX_ALS_CAL_BYTES:
                piece = os.read(fd, MAX_ALS_CAL_BYTES + 1 - total)
                if not piece:
                    break
                chunks.append(piece)
                total += len(piece)
            if total == 0:
                raise ExtractError(f"ALS calibration source {src_path} is empty")
            if total > MAX_ALS_CAL_BYTES:
                raise ExtractError(
                    f"ALS calibration source {src_path} exceeds {MAX_ALS_CAL_BYTES} bytes"
                )
            return b"".join(chunks)
        except OSError as exc:
            raise ExtractError(
                f"cannot read ALS calibration source {src_path}: {exc}"
            ) from exc
    finally:
        if fd >= 0:
            os.close(fd)
        os.close(parent_fd)


def stage_als_calibration(
    source_path: Path | str = DEFAULT_ALS_CAL_SOURCE,
    output_dir: Path | str = DEFAULT_OUTPUT_DIR,
    manifest_path: Optional[Path | str] = DEFAULT_ALS_MANIFEST_PATH,
    sealed_firmware_dir: Optional[Path] = DEFAULT_SEALED_FIRMWARE_DIR,
    dry_run: bool = False,
) -> dict[str, Any]:
    """Stage per-machine ALS calibration from the machine area into output_dir.

    apple/aop-als-cal.bin is intentionally excluded from ALLOWED_RELPATH_PATTERNS
    so untrusted NVMe APFS parsing can never stage it. This helper stages only
    ALS_CAL_RELPATH from the trusted per-service machine area without touching
    or removing pre-existing files from other subsystems.
    """
    t0 = time.monotonic()
    raw_src = os.fspath(source_path)
    if not raw_src or "\x00" in raw_src:
        raise ExtractError(f"invalid ALS calibration source path {source_path!r}")
    if raw_src.endswith("/"):
        raise ExtractError(
            f"ALS calibration source {source_path!r} is not a regular file"
        )
    src_path = Path(raw_src)
    if src_path.name in ("", ".", ".."):
        raise ExtractError(f"invalid ALS calibration source path {source_path!r}")

    out_path = _ensure_safe_output_dir(output_dir, create_parent=not dry_run)
    manifest_obj: Optional[Path] = (
        None if manifest_path is None else Path(os.fspath(manifest_path))
    )

    with contextlib.ExitStack() as stack:
        if not dry_run:
            stack.enter_context(_staging_lock(out_path))
            _validate_manifest_path(out_path, manifest_obj)
            _cleanup_stale_dot_entries(
                out_path,
                manifest_path=manifest_obj,
                include_subdir_tmps=True,
            )

        tmp_file: Optional[Path] = None
        tmp_manifest: Optional[Path] = None
        file_installed = False
        manifest_installed = False
        target_path: Optional[Path] = None
        subdir: Optional[Path] = None

        try:
            data = _read_als_calibration_source(src_path)
            if data is None:
                if not dry_run:
                    _cleanup_failed_manifest(out_path, manifest_obj)
                elapsed_ms = (time.monotonic() - t0) * 1000.0
                return {
                    "schema_version": 1,
                    "exit_code": EXIT_OK,
                    "status": "skipped",
                    "detail": f"ALS calibration source not present: {src_path}",
                    "dry_run": dry_run,
                    "output_dir": str(out_path),
                    "source": str(src_path),
                    "elapsed_ms": round(elapsed_ms, 2),
                    "staged": [],
                }

            check_no_sealed_shadow(ALS_CAL_RELPATH, sealed_firmware_dir)

            sha256 = hashlib.sha256(data).hexdigest()
            size = len(data)
            mode_str = "0644"
            staged_entry = {
                "path": ALS_CAL_RELPATH,
                "size": size,
                "mode": mode_str,
                "sha256": sha256,
            }

            if dry_run:
                elapsed_ms = (time.monotonic() - t0) * 1000.0
                return {
                    "schema_version": 1,
                    "exit_code": EXIT_OK,
                    "status": "dry_run",
                    "detail": f"validated {ALS_CAL_RELPATH} ({size} bytes)",
                    "dry_run": True,
                    "output_dir": str(out_path),
                    "source": str(src_path),
                    "path": ALS_CAL_RELPATH,
                    "size": size,
                    "mode": mode_str,
                    "sha256": sha256,
                    "elapsed_ms": round(elapsed_ms, 2),
                    "staged": [staged_entry],
                }

            open_flags = (
                os.O_CREAT
                | os.O_EXCL
                | os.O_WRONLY
                | getattr(os, "O_NOFOLLOW", 0)
                | getattr(os, "O_CLOEXEC", 0)
            )

            result: dict[str, Any] = {
                "schema_version": 1,
                "exit_code": EXIT_OK,
                "status": "ok",
                "detail": f"staged {ALS_CAL_RELPATH} ({size} bytes)",
                "dry_run": False,
                "output_dir": str(out_path),
                "source": str(src_path),
                "path": ALS_CAL_RELPATH,
                "size": size,
                "mode": mode_str,
                "sha256": sha256,
                "elapsed_ms": round((time.monotonic() - t0) * 1000.0, 2),
                "staged": [staged_entry],
            }

            # Stage and fsync the manifest first, before touching output_dir.
            if manifest_obj is not None:
                manifest_obj.parent.mkdir(parents=True, mode=0o755, exist_ok=True)
                manifest_bytes = (
                    json.dumps(result, indent=2, sort_keys=True) + "\n"
                ).encode("utf-8")
                tmp_manifest = (
                    manifest_obj.parent
                    / f".{manifest_obj.name}.{os.getpid()}.{secrets.token_hex(6)}.tmp"
                )
                mfd = os.open(tmp_manifest, open_flags, 0o644)
                try:
                    os.fchmod(mfd, 0o644)
                    _write_all_fd(mfd, manifest_bytes)
                    os.fsync(mfd)
                finally:
                    os.close(mfd)

            if not out_path.exists():
                os.mkdir(out_path, 0o755)
                os.chmod(out_path, 0o755)
                _fsync_dir(out_path.parent)
            elif out_path.is_symlink() or not stat.S_ISDIR(os.lstat(out_path).st_mode):
                raise ExtractError(f"output directory {out_path} is not a real directory")

            subdir_name, filename = ALS_CAL_RELPATH.split("/")
            subdir = out_path / subdir_name
            if subdir.is_symlink():
                raise ExtractError(f"target subdirectory {subdir} must not be a symlink")
            if not subdir.exists():
                os.mkdir(subdir, 0o755)
                os.chmod(subdir, 0o755)
                _fsync_dir(out_path)
            elif not stat.S_ISDIR(os.lstat(subdir).st_mode):
                raise ExtractError(f"target subdirectory {subdir} is not a directory")

            target_path = subdir / filename
            try:
                tst = os.lstat(target_path)
            except FileNotFoundError:
                tst = None
            if tst is not None:
                if stat.S_ISLNK(tst.st_mode):
                    raise ExtractError(
                        f"refusing to replace symlink target {target_path}"
                    )
                if not stat.S_ISREG(tst.st_mode):
                    raise ExtractError(
                        f"refusing to replace non-regular target {target_path}"
                    )

            tmp_file = (
                subdir / f".{filename}.{os.getpid()}.{secrets.token_hex(6)}.tmp"
            )
            fd = os.open(tmp_file, open_flags, 0o644)
            try:
                os.fchmod(fd, 0o644)
                _write_all_fd(fd, data)
                os.fsync(fd)
            finally:
                os.close(fd)

            os.replace(tmp_file, target_path)
            file_installed = True
            _fsync_dir(subdir)
            _fsync_dir(out_path)

            if tmp_manifest is not None and manifest_obj is not None:
                os.replace(tmp_manifest, manifest_obj)
                manifest_installed = True
                _fsync_dir(manifest_obj.parent)

            result["elapsed_ms"] = round((time.monotonic() - t0) * 1000.0, 2)
            return result
        except BaseException:
            with _ignore_sigterm():
                if not dry_run:
                    if file_installed and not manifest_installed and target_path is not None:
                        try:
                            os.unlink(target_path)
                            if subdir is not None:
                                _fsync_dir(subdir)
                        except OSError:
                            pass
                    _cleanup_failed_manifest(out_path, manifest_obj)
            raise
        finally:
            with _ignore_sigterm():
                if tmp_file is not None and not file_installed:
                    try:
                        os.unlink(tmp_file)
                    except OSError:
                        pass
                if tmp_manifest is not None and not manifest_installed:
                    try:
                        os.unlink(tmp_manifest)
                    except OSError:
                        pass


def run_extraction(
    *,
    dt_root: Path = DEFAULT_DT_ROOT,
    sys_root: Path = DEFAULT_SYS_ROOT,
    dev_root: Path = DEFAULT_DEV_ROOT,
    output_dir: Path | str = DEFAULT_OUTPUT_DIR,
    manifest_path: Optional[Path] = DEFAULT_MANIFEST_PATH,
    sealed_firmware_dir: Optional[Path] = DEFAULT_SEALED_FIRMWARE_DIR,
    isc_media: Optional[Media] = None,
    macos_media: Optional[Media] = None,
    recovery_media: Optional[Media] = None,
    isc_path: Optional[Path] = None,
    macos_path: Optional[Path] = None,
    recovery_path: Optional[Path] = None,
    source: str = "auto",
    verify_preboot: bool = True,
    require_sealed: bool = True,
    budget: Optional[RunBudget] = None,
    subsystem_budgets: Optional[dict[str, RunBudget]] = None,
    selected_subsystems: Optional[Collection[str]] = None,
    merge_output: bool = False,
    dry_run: bool = False,
    check_only: bool = False,
) -> ExtractionReport:
    """Execute end-to-end read-only firmware discovery, extraction, and staging."""
    t0 = time.monotonic()
    out_path = _validate_output_dir_raw(output_dir)
    if source not in VALID_SOURCES:
        raise ExtractError(
            f"invalid firmware source {source!r} (valid: {', '.join(VALID_SOURCES)})"
        )
    if source == "macos" and (recovery_media is not None or recovery_path is not None):
        raise ExtractError("--source macos cannot be combined with recovery media/image")
    if source == "recovery" and (macos_media is not None or macos_path is not None):
        raise ExtractError("--source recovery cannot be combined with macOS media/image")
    if selected_subsystems is None:
        selected = frozenset(EXTRACTABLE_SUBSYSTEMS)
    else:
        selected = frozenset(selected_subsystems)
        unknown = sorted(selected - frozenset(EXTRACTABLE_SUBSYSTEMS))
        if unknown or not selected:
            raise ExtractError(f"invalid subsystem selection: {sorted(selected)!r}")
    want_wifi = "wifi" in selected
    want_bt = "bluetooth" in selected
    want_touchid = "touchid" in selected
    want_isp = "isp" in selected

    run_budget = budget if budget is not None else RunBudget()
    owned_media: list[Media] = []
    isc_sources: list[tuple[str, Media]] = []
    macos_sources: list[tuple[str, Media]] = []
    recovery_sources: list[tuple[str, Media]] = []
    recovery_devs: list[Path] = []
    isc_open_err: Optional[str] = None
    macos_open_err: Optional[str] = None
    recovery_open_err: Optional[str] = None
    accepted_files: list[StagedFile] = []
    accepted_paths: set[str] = set()
    accepted_bytes = 0

    def _sub_budget(name: str) -> RunBudget:
        if subsystem_budgets is not None and name in subsystem_budgets:
            return subsystem_budgets[name]
        limits = SUBSYSTEM_BUDGET_LIMITS[name]
        return run_budget.create_sub_budget(**limits)

    def _accept_subsystem_files(candidates: list[StagedFile]) -> None:
        """Validate a subsystem's candidate files atomically before accepting them."""
        nonlocal accepted_bytes
        if len(accepted_files) + len(candidates) > MAX_STAGED_FILES:
            raise ExtractError(
                f"refusing to stage {len(accepted_files) + len(candidates)} files (limit {MAX_STAGED_FILES})"
            )
        sub_seen: set[str] = set()
        sub_bytes = 0
        for item in candidates:
            validate_relpath(item.relpath)
            if item.relpath in accepted_paths or item.relpath in sub_seen:
                raise ExtractError(f"duplicate staged path {item.relpath!r}")
            check_no_sealed_shadow(item.relpath, sealed_firmware_dir)
            if item.mode not in (0o644, 0o600):
                raise ExtractError(f"unexpected file mode {oct(item.mode)} for {item.relpath}")
            sub_bytes += len(item.data)
            if accepted_bytes + sub_bytes > MAX_TOTAL_STAGED_BYTES:
                raise ExtractError(
                    f"total staged firmware size exceeds {MAX_TOTAL_STAGED_BYTES} bytes"
                )
            sub_seen.add(item.relpath)
        accepted_files.extend(candidates)
        accepted_paths.update(sub_seen)
        accepted_bytes += sub_bytes

    with contextlib.ExitStack() as stack:
        if not dry_run and not check_only:
            stack.enter_context(_staging_lock(out_path))
            _validate_manifest_path(out_path, manifest_path)
            _cleanup_stale_dot_entries(
                out_path,
                manifest_path=manifest_path,
                include_subdir_tmps=merge_output,
            )
            if merge_output:
                _cleanup_failed_manifest(out_path, manifest_path)
            else:
                _cleanup_failed_output(out_path, manifest_path=manifest_path)

        try:
            profile = probe_device_tree(dt_root)
            if not profile.is_apple:
                raise ExtractError("device tree is not an Apple Silicon platform")
            report = ExtractionReport(
                profile=profile,
                output_dir=str(out_path),
                dry_run=dry_run or check_only,
                source_policy=source,
            )

            # Open media strictly read-only.
            if want_touchid:
                if isc_media is not None:
                    isc_sources.append(("isc-media", isc_media))
                elif isc_path is not None:
                    m = ReadOnlyFileMedia(str(isc_path), require_block=False)
                    owned_media.append(m)
                    isc_sources.append((str(isc_path), m))

            if want_wifi or want_bt or want_isp:
                if source in ("auto", "macos"):
                    if macos_media is not None:
                        macos_sources.append(("macos-media", macos_media))
                    elif macos_path is not None:
                        m = ReadOnlyFileMedia(str(macos_path), require_block=False)
                        owned_media.append(m)
                        macos_sources.append((str(macos_path), m))
                if source in ("auto", "recovery"):
                    if recovery_media is not None:
                        recovery_sources.append(("recovery-media", recovery_media))
                    elif recovery_path is not None:
                        m = ReadOnlyFileMedia(str(recovery_path), require_block=False)
                        owned_media.append(m)
                        recovery_sources.append((str(recovery_path), m))

            need_isc_discover = want_touchid and not isc_sources
            need_fw_discover = (want_wifi or want_bt or want_isp) and not macos_sources and not recovery_sources
            explicit_any = any(
                x is not None
                for x in (
                    isc_media,
                    isc_path,
                    macos_media,
                    macos_path,
                    recovery_media,
                    recovery_path,
                )
            )
            if not explicit_any and (need_isc_discover or need_fw_discover):
                discovered = discover_internal_nvme_partitions(
                    sys_root=sys_root, dev_root=dev_root, include_recovery=True
                )
                if len(discovered) == 3:
                    isc_devs, other_devs, recovery_devs = discovered
                else:
                    isc_devs, other_devs = discovered
                    recovery_devs = []
                if need_isc_discover:
                    for p in isc_devs:
                        try:
                            m = ReadOnlyFileMedia(str(p), require_block=True)
                            owned_media.append(m)
                            isc_sources.append((str(p), m))
                        except APFSRefusal as exc:
                            if isc_open_err is None:
                                if exc.code == "permission":
                                    isc_open_err = (
                                        f"permission denied opening source partition {p} "
                                        "(udev rule not applied?)"
                                    )
                                else:
                                    isc_open_err = f"{p}: {exc}"
                if need_fw_discover and source in ("auto", "macos"):
                    for p in other_devs:
                        try:
                            m = ReadOnlyFileMedia(str(p), require_block=True)
                            owned_media.append(m)
                            macos_sources.append((str(p), m))
                        except APFSRefusal as exc:
                            if macos_open_err is None:
                                if exc.code == "permission":
                                    macos_open_err = (
                                        f"permission denied opening source partition {p} "
                                        "(udev rule not applied?)"
                                    )
                                else:
                                    macos_open_err = f"{p}: {exc}"

            # 1 & 2. Wi-Fi and Bluetooth (plus shared sealed System/Recovery volume lookup).
            need_macos_vol = (
                (want_wifi and bool(profile.wifi_board_type))
                or (want_bt and bool(profile.bt_board_type))
                or (want_isp and profile.isp_present)
            )
            sys_found: Optional[tuple[str, APFSContainer, VolumeInfo]] = None
            if need_macos_vol:
                sys_matches: list[tuple[str, APFSContainer, VolumeInfo]] = []
                sys_fatal_err: Optional[str] = macos_open_err if source in ("auto", "macos") else None
                if source in ("auto", "macos") and sys_fatal_err is None:
                    for label, media in macos_sources:
                        try:
                            cont = APFSContainer(media, budget=run_budget)
                            res = _resolve_system_volume(cont, require_sealed=require_sealed)
                            if res is not None:
                                sys_matches.append((label, cont, res[0]))
                        except APFSRefusal as exc:
                            # Any error (not_apfs, integrity, unsealed, absent firmware
                            # on a sealed System volume, ambiguity, or budget) on a
                            # candidate partition is fatal; never skip or fall back.
                            sys_fatal_err = f"{label}: {exc}"
                            sys_matches = []
                            break

                    if sys_fatal_err is None and len(sys_matches) > 1:
                        names = ", ".join(f"{lbl} ({vol.name})" for lbl, _, vol in sys_matches)
                        sys_fatal_err = f"multiple APFS containers hold /usr/share/firmware: {names}"
                        sys_matches = []

                    if sys_fatal_err is None and len(sys_matches) == 1:
                        sys_found = sys_matches[0]
                        report.selected_source = "macos"

                # Single source per boot: only inspect Recovery when forced via
                # --source recovery, or in auto mode when no macOS System volume
                # exists (and no macOS partition failed integrity/policy checks).
                if sys_found is None and sys_fatal_err is None and source in ("auto", "recovery"):
                    if not explicit_any and not recovery_sources and recovery_devs:
                        for p in recovery_devs:
                            try:
                                m = ReadOnlyFileMedia(str(p), require_block=True)
                                owned_media.append(m)
                                recovery_sources.append((str(p), m))
                            except APFSRefusal as exc:
                                if recovery_open_err is None:
                                    if exc.code == "permission":
                                        recovery_open_err = (
                                            f"permission denied opening source partition {p} "
                                            "(udev rule not applied?)"
                                        )
                                    else:
                                        recovery_open_err = f"{p}: {exc}"

                    if recovery_open_err is not None:
                        sys_fatal_err = recovery_open_err
                    elif recovery_sources:
                        rec_matches: list[tuple[str, APFSContainer, VolumeInfo]] = []
                        for label, media in recovery_sources:
                            try:
                                inner_cont, inner_vol = _open_recovery_basesystem_container(
                                    media, budget=run_budget
                                )
                                rec_matches.append((label, inner_cont, inner_vol))
                            except APFSRefusal as exc:
                                sys_fatal_err = f"{label}: {exc}"
                                rec_matches = []
                                break
                        if sys_fatal_err is None and len(rec_matches) > 1:
                            names = ", ".join(f"{lbl} ({vol.name})" for lbl, _, vol in rec_matches)
                            sys_fatal_err = f"multiple Recovery containers hold firmware: {names}"
                            rec_matches = []
                        if sys_fatal_err is None and len(rec_matches) == 1:
                            sys_found = rec_matches[0]
                            report.selected_source = "recovery"
                    elif source == "recovery":
                        sys_fatal_err = "no internal Apple Recovery APFS partition found"

                if sys_found is None:
                    msg = (
                        sys_fatal_err
                        or "no sealed macOS System APFS volume with /usr/share/firmware found"
                    )
                    if not want_wifi:
                        report.subsystems["wifi"] = SubsystemReport("wifi", "skipped", "excluded by selection")
                    elif profile.wifi_board_type:
                        report.subsystems["wifi"] = SubsystemReport("wifi", "error", msg)
                    else:
                        report.subsystems["wifi"] = SubsystemReport("wifi", "skipped", "no Wi-Fi DT node")
                    if not want_bt:
                        report.subsystems["bluetooth"] = SubsystemReport("bluetooth", "skipped", "excluded by selection")
                    elif profile.bt_board_type:
                        report.subsystems["bluetooth"] = SubsystemReport("bluetooth", "error", msg)
                    else:
                        report.subsystems["bluetooth"] = SubsystemReport("bluetooth", "skipped", "no Bluetooth DT node")
                    if not want_isp:
                        report.subsystems["isp"] = SubsystemReport("isp", "skipped", "excluded by selection")
                    elif profile.isp_present:
                        report.subsystems["isp"] = SubsystemReport("isp", "error", msg)
                    else:
                        report.subsystems["isp"] = SubsystemReport("isp", "skipped", "no ISP DT node")
                else:
                    src_label, sys_cont, sys_vol = sys_found
                    if not want_wifi:
                        report.subsystems["wifi"] = SubsystemReport("wifi", "skipped", "excluded by selection")
                    elif profile.wifi_board_type:
                        saved_staged = run_budget.staged_files
                        wifi_budget = _sub_budget("wifi")
                        try:
                            with sys_cont.use_budget(wifi_budget):
                                wifi_files = extract_wifi_from_container(
                                    sys_cont,
                                    sys_vol,
                                    profile.wifi_board_type,
                                    profile.wifi_antenna_sku,
                                    src_label,
                                    budget=wifi_budget,
                                )
                            if not wifi_files:
                                run_budget.staged_files = saved_staged
                                report.subsystems["wifi"] = SubsystemReport(
                                    "wifi",
                                    "error",
                                    f"no matching Wi-Fi firmware found for {profile.wifi_board_type}",
                                )
                            else:
                                _accept_subsystem_files(wifi_files)
                                report.subsystems["wifi"] = SubsystemReport(
                                    "wifi",
                                    "dry_run" if (dry_run or check_only) else "extracted",
                                    f"matched {len(wifi_files)} file(s) for {profile.wifi_board_type}",
                                    files=[f.relpath for f in wifi_files],
                                )
                        except (APFSError, ExtractError) as exc:
                            run_budget.staged_files = saved_staged
                            report.subsystems["wifi"] = SubsystemReport("wifi", "error", str(exc))
                    else:
                        report.subsystems["wifi"] = SubsystemReport("wifi", "skipped", "no Wi-Fi DT node")

                    if not want_bt:
                        report.subsystems["bluetooth"] = SubsystemReport("bluetooth", "skipped", "excluded by selection")
                    elif profile.bt_board_type:
                        saved_staged = run_budget.staged_files
                        bt_budget = _sub_budget("bluetooth")
                        try:
                            with sys_cont.use_budget(bt_budget):
                                bt_files = extract_bluetooth_from_container(
                                    sys_cont,
                                    sys_vol,
                                    profile.bt_board_type,
                                    src_label,
                                    budget=bt_budget,
                                )
                            if not bt_files:
                                run_budget.staged_files = saved_staged
                                report.subsystems["bluetooth"] = SubsystemReport(
                                    "bluetooth",
                                    "error",
                                    f"no matching Bluetooth firmware found for {profile.bt_board_type}",
                                )
                            else:
                                _accept_subsystem_files(bt_files)
                                report.subsystems["bluetooth"] = SubsystemReport(
                                    "bluetooth",
                                    "dry_run" if (dry_run or check_only) else "extracted",
                                    f"matched {len(bt_files)} file(s) for {profile.bt_board_type}",
                                    files=[f.relpath for f in bt_files],
                                    extra={"dt_has_taurus_bf_cal": profile.bt_has_dt_taurus_bf},
                                )
                        except (APFSError, ExtractError) as exc:
                            run_budget.staged_files = saved_staged
                            report.subsystems["bluetooth"] = SubsystemReport("bluetooth", "error", str(exc))
                    else:
                        report.subsystems["bluetooth"] = SubsystemReport("bluetooth", "skipped", "no Bluetooth DT node")
            else:
                report.subsystems["wifi"] = SubsystemReport(
                    "wifi", "skipped", "excluded by selection" if not want_wifi else "no Wi-Fi DT node"
                )
                report.subsystems["bluetooth"] = SubsystemReport(
                    "bluetooth", "skipped", "excluded by selection" if not want_bt else "no Bluetooth DT node"
                )
                report.subsystems["isp"] = SubsystemReport(
                    "isp", "skipped", "excluded by selection" if not want_isp else "no ISP DT node"
                )

            # 3. Touch ID calibration (+ optional MSRK) from iBootSystemContainer.
            touchid_required = bool(profile.touchid_cal_fw or profile.touchid_msrk_fw)
            explicit_isc = isc_media is not None or isc_path is not None
            if not want_touchid:
                report.subsystems["touchid"] = SubsystemReport("touchid", "skipped", "excluded by selection")
            elif (touchid_required or explicit_isc) and isc_open_err is not None:
                report.subsystems["touchid"] = SubsystemReport("touchid", "error", isc_open_err)
            elif (touchid_required or explicit_isc) and isc_sources:
                saved_staged = run_budget.staged_files
                tid_budget = _sub_budget("touchid")
                isc_matches: list[tuple[str, list[StagedFile]]] = []
                isc_fatal_err: Optional[str] = None
                for label, media in isc_sources:
                    try:
                        isc_cont = APFSContainer(media, budget=tid_budget)
                        tid_files = extract_touchid_from_container(
                            isc_cont,
                            profile,
                            label,
                            verify_preboot=verify_preboot,
                            budget=tid_budget,
                        )
                        isc_matches.append((label, tid_files))
                    except (APFSError, ExtractError) as exc:
                        isc_fatal_err = f"{label}: {exc}"
                        isc_matches = []
                        break
                if isc_fatal_err is None and len(isc_matches) > 1:
                    names = ", ".join(lbl for lbl, _ in isc_matches)
                    isc_fatal_err = f"multiple iBootSystemContainer partitions matched: {names}"
                    isc_matches = []
                if isc_fatal_err is not None or len(isc_matches) != 1:
                    run_budget.staged_files = saved_staged
                    report.subsystems["touchid"] = SubsystemReport(
                        "touchid",
                        "error",
                        isc_fatal_err or "no matching iBootSystemContainer",
                    )
                else:
                    _, tid_files = isc_matches[0]
                    try:
                        _accept_subsystem_files(tid_files)
                        report.subsystems["touchid"] = SubsystemReport(
                            "touchid",
                            "dry_run" if (dry_run or check_only) else "extracted",
                            f"extracted {len(tid_files)} Touch ID record(s) from verified iBootSystemContainer",
                            files=[f.relpath for f in tid_files],
                        )
                    except (APFSError, ExtractError) as exc:
                        run_budget.staged_files = saved_staged
                        report.subsystems["touchid"] = SubsystemReport("touchid", "error", str(exc))
            elif touchid_required:
                report.subsystems["touchid"] = SubsystemReport(
                    "touchid",
                    "error",
                    "device tree requires Touch ID calibration, but no internal iBootSystemContainer partition found",
                )
            else:
                report.subsystems["touchid"] = SubsystemReport(
                    "touchid", "skipped", "no Touch ID calibration requested by device tree"
                )

            # 4. ISP camera sensor tuning setfiles from the sealed System volume.
            if sys_found is not None:
                src_label, sys_cont, sys_vol = sys_found
                if not want_isp:
                    report.subsystems["isp"] = SubsystemReport("isp", "skipped", "excluded by selection")
                elif profile.isp_present:
                    saved_staged = run_budget.staged_files
                    isp_budget = _sub_budget("isp")
                    try:
                        with sys_cont.use_budget(isp_budget):
                            isp_files = extract_isp_from_container(
                                sys_cont,
                                sys_vol,
                                profile.isp_compat,
                                src_label,
                                budget=isp_budget,
                            )
                        if not isp_files:
                            run_budget.staged_files = saved_staged
                            report.subsystems["isp"] = SubsystemReport(
                                "isp",
                                "error",
                                "no matching ISP sensor setfiles found in camera daemon",
                            )
                        else:
                            _accept_subsystem_files(isp_files)
                            report.subsystems["isp"] = SubsystemReport(
                                "isp",
                                "dry_run" if (dry_run or check_only) else "extracted",
                                f"extracted {len(isp_files)} ISP tuning setfile(s)",
                                files=[f.relpath for f in isp_files],
                            )
                    except (APFSError, ExtractError) as exc:
                        run_budget.staged_files = saved_staged
                        report.subsystems["isp"] = SubsystemReport("isp", "error", str(exc))
                else:
                    report.subsystems["isp"] = SubsystemReport("isp", "skipped", "no ISP DT node")

            # 5. Apple Video Decoder (AVD) uses sealed OS firmware only.
            report.subsystems["avd"] = SubsystemReport(
                "avd",
                "sealed_image",
                "AVD uses open-source firmware from sealed /usr/lib/firmware/apple/ (never extracted from NVMe)",
            )

            hard_errors = report.failed_subsystems()

            if (
                not merge_output
                and not hard_errors
                and all(
                    report.subsystems.get(name) is not None and report.subsystems[name].status == "skipped"
                    for name in EXTRACTABLE_SUBSYSTEMS
                )
            ):
                raise ExtractError("device tree requested no extractable firmware subsystems")

            for item in accepted_files:
                report.staged.append(
                    {
                        "path": item.relpath,
                        "size": len(item.data),
                        "mode": f"0{item.mode:o}",
                        "sha256": item.sha256,
                    }
                )

            report.elapsed_ms = (time.monotonic() - t0) * 1000.0

            if not dry_run and not check_only:
                if report.exit_code == EXIT_ERROR:
                    if merge_output:
                        _cleanup_failed_manifest(out_path, manifest_path)
                    else:
                        _cleanup_failed_output(out_path, manifest_path=manifest_path)
                elif merge_output:
                    merge_files_atomically(
                        output_dir=out_path,
                        files=accepted_files,
                        manifest_path=manifest_path,
                        report=report,
                        sealed_firmware_dir=sealed_firmware_dir,
                        _lock_held=True,
                    )
                    report.elapsed_ms = (time.monotonic() - t0) * 1000.0
                else:
                    stage_files_atomically(
                        output_dir=out_path,
                        files=accepted_files,
                        manifest_path=manifest_path,
                        report=report,
                        sealed_firmware_dir=sealed_firmware_dir,
                        _lock_held=True,
                    )
                    report.elapsed_ms = (time.monotonic() - t0) * 1000.0
        except BaseException:
            with _ignore_sigterm():
                if not dry_run and not check_only:
                    if merge_output:
                        _cleanup_failed_manifest(out_path, manifest_path)
                    else:
                        _cleanup_failed_output(out_path, manifest_path=manifest_path)
            raise
        finally:
            for m in owned_media:
                m.close()

    return report
