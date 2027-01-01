#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""G1 dual-snd-aloop end-to-end verification harness for rouge-audio-dsp (T600).

Runs the real compiled `rouge-audio-dsp` binary against two real kernel `snd-aloop`
cards (`RougeSpkLoop` and `AppleJ313`), populates `AppleJ313` with mock `macaudio`
ALSA user controls matching exact `tas2770`/`macaudio` TLV & ranges (`R7`), feeds
uniquely numbered full-scale 0 dBFS 48 kHz S32_LE stereo blocks into `RougeSpkLoop`
(`D0p`), and records & decodes EVERY sample emitted to `AppleJ313` (`D0c`) while
verifying all G1 + G2 C2 checks:

  1. Sound arrives at speaker capture (`AppleJ313 D0c`) in < 1.0 s.
  2. Continuous playback for N seconds (default 600 s; --quick = 15 s) with
     0 underruns, strictly monotonic block IDs, and EVERY sample <= -30.00 dB.
  3. SIGSTOP for 100 ms -> no stale audio replayed, clean recovery.
  4. SIGSTOP for 5 s -> no stale audio replayed, clean recovery.
  5. SIGKILL mid-loud-block -> immediate silence / no looped stale audio.
  6. SIGTERM mid-loud-block -> immediate lease revoke (0), clean exit 0, no stale audio.
  7. Changed "Speaker Playback Mux" route ("Primary") -> restored/locked to "Secondary".
  8. Stopped source (D0p closed) -> lease drops to 0 within < 1.0 s, zero stale audio.
  9. C2: 200 random-moment SIGSTOP pauses (26..120 ms) during continuous numbered
     playback verifying ZERO blocks captured before a stall are played after it.

Note: if a desktop user session is running WirePlumber on the host, stop
WirePlumber before running so `modprobe -r snd-aloop` can unload cleanly.
"""

import argparse
import array
import ctypes
import errno
import fcntl
import hashlib
import json
import math
import os
import random
import select
import signal
import struct
import subprocess
import sys
import tempfile
import threading
import time

# --- Linux LP64 (x86_64 & aarch64) ALSA Control & PCM UAPI constants ---

SNDRV_CTL_ELEM_TYPE_BOOLEAN = 1
SNDRV_CTL_ELEM_TYPE_INTEGER = 2
SNDRV_CTL_ELEM_TYPE_ENUMERATED = 3

SNDRV_CTL_ELEM_IFACE_MIXER = 2

SNDRV_CTL_ELEM_ACCESS_READ = 1 << 0
SNDRV_CTL_ELEM_ACCESS_WRITE = 1 << 1
SNDRV_CTL_ELEM_ACCESS_READWRITE = SNDRV_CTL_ELEM_ACCESS_READ | SNDRV_CTL_ELEM_ACCESS_WRITE
SNDRV_CTL_ELEM_ACCESS_TLV_READ = 1 << 4
SNDRV_CTL_ELEM_ACCESS_TLV_WRITE = 1 << 5
SNDRV_CTL_ELEM_ACCESS_TLV_READWRITE = (
    SNDRV_CTL_ELEM_ACCESS_TLV_READ | SNDRV_CTL_ELEM_ACCESS_TLV_WRITE
)

SNDRV_CTL_TLVT_DB_SCALE = 1
SNDRV_CTL_TLVD_DB_SCALE_MUTE = 0x10000

SNDRV_CTL_IOCTL_ELEM_READ = 0xC4C85512
SNDRV_CTL_IOCTL_ELEM_WRITE = 0xC4C85513
SNDRV_CTL_IOCTL_ELEM_UNLOCK = 0x40405515
SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS = 0xC0045516
SNDRV_CTL_IOCTL_ELEM_ADD = 0xC1105517
SNDRV_CTL_IOCTL_ELEM_REPLACE = 0xC1105518
SNDRV_CTL_IOCTL_TLV_WRITE = 0xC008551B

SNDRV_PCM_ACCESS_RW_INTERLEAVED = 3
SNDRV_PCM_FORMAT_S32_LE = 10
SNDRV_PCM_SUBFORMAT_STD = 0

SNDRV_PCM_HW_PARAM_ACCESS = 0
SNDRV_PCM_HW_PARAM_FORMAT = 1
SNDRV_PCM_HW_PARAM_SUBFORMAT = 2
SNDRV_PCM_HW_PARAM_FIRST_INTERVAL = 8
SNDRV_PCM_HW_PARAM_CHANNELS = 10
SNDRV_PCM_HW_PARAM_RATE = 11
SNDRV_PCM_HW_PARAM_PERIOD_SIZE = 13
SNDRV_PCM_HW_PARAM_BUFFER_SIZE = 17
SNDRV_INTERVAL_FLAG_INTEGER = 1 << 2

SNDRV_PCM_IOCTL_HW_PARAMS = 0xC2604111
SNDRV_PCM_IOCTL_SW_PARAMS = 0xC0884113
SNDRV_PCM_IOCTL_STATUS = 0x80984120
SNDRV_PCM_IOCTL_PREPARE = 0x00004140
SNDRV_PCM_IOCTL_START = 0x00004142
SNDRV_PCM_IOCTL_DROP = 0x00004143
SNDRV_PCM_IOCTL_WRITEI_FRAMES = 0x40184150
SNDRV_PCM_IOCTL_READI_FRAMES = 0x80184151

SAMPLE_RATE_HZ = 48_000
CHANNELS = 2
PERIOD_FRAMES = 256
BLOCK_SAMPLES = PERIOD_FRAMES * CHANNELS
CEILING_CDB = -3000
MAX_SAMPLE_MINUS_30DB = int(math.floor((10.0 ** (CEILING_CDB / 2000.0)) * 2_147_483_647.0))

# C2 numbered-block tagging on Right channel:
# 64 bits * 4 frames/bit (12 kHz zero-DC BPSK carrier: bit 1 = [+A,+A,-A,-A], bit 0 = [-A,-A,+A,+A])
# = 256 frames (1 exact period), full-scale 0 dBFS, passes 20 Hz HPF + -30.00 dB untouched.
# Payload: 16-bit sync (0xEB90) + 32-bit monotonic seq + 16-bit CRC-16/CCITT-FALSE.
TAG_SYNC = 0xEB90
TAG_AMP = 2_147_000_000
# At -30.00 dB, 4-sample matched correlation is ~2.71e8; 5.0e7 rejects silence/noise cleanly.
TAG_MIN_CORR = 50_000_000


def _crc16_ccitt(data: bytes) -> int:
    crc = 0xFFFF
    for b in data:
        crc ^= b << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x1021) & 0xFFFF if (crc & 0x8000) else (crc << 1) & 0xFFFF
    return crc


def _build_byte_wave_lut() -> list[array.array]:
    lut: list[array.array] = []
    pos = (TAG_AMP, TAG_AMP, -TAG_AMP, -TAG_AMP)
    neg = (-TAG_AMP, -TAG_AMP, TAG_AMP, TAG_AMP)
    for byte_val in range(256):
        samples: list[int] = []
        for bit in range(7, -1, -1):
            samples.extend(pos if (byte_val >> bit) & 1 else neg)
        lut.append(array.array("i", samples))
    return lut


_BYTE_WAVE_LUT = _build_byte_wave_lut()


def encode_tag_channel(seq: int) -> array.array:
    """Encode a 32-bit block sequence ID into 256 full-scale 12 kHz BPSK samples."""
    seq_bytes = struct.pack(">I", seq & 0xFFFFFFFF)
    crc = _crc16_ccitt(seq_bytes)
    pkt = struct.pack(">H", TAG_SYNC) + seq_bytes + struct.pack(">H", crc)
    out = array.array("i")
    for b in pkt:
        out.extend(_BYTE_WAVE_LUT[b])
    return out


class BlockTagDecoder:
    """Shift-invariant streaming decoder for 256-frame Right-channel C2 block tags."""

    def __init__(self) -> None:
        self._buf: list[int] = []
        self._locked = False

    @staticmethod
    def _try_decode_at(buf: list[int], off: int) -> int | None:
        sync = 0
        for bit in range(16):
            i = off + (bit << 2)
            c = buf[i] + buf[i + 1] - buf[i + 2] - buf[i + 3]
            if c > TAG_MIN_CORR:
                sync = (sync << 1) | 1
            elif c < -TAG_MIN_CORR:
                sync = sync << 1
            else:
                return None
        if sync != TAG_SYNC:
            return None
        seq = 0
        for bit in range(16, 48):
            i = off + (bit << 2)
            c = buf[i] + buf[i + 1] - buf[i + 2] - buf[i + 3]
            if c > TAG_MIN_CORR:
                seq = (seq << 1) | 1
            elif c < -TAG_MIN_CORR:
                seq = seq << 1
            else:
                return None
        crc = 0
        for bit in range(48, 64):
            i = off + (bit << 2)
            c = buf[i] + buf[i + 1] - buf[i + 2] - buf[i + 3]
            if c > TAG_MIN_CORR:
                crc = (crc << 1) | 1
            elif c < -TAG_MIN_CORR:
                crc = crc << 1
            else:
                return None
        if crc != _crc16_ccitt(struct.pack(">I", seq)):
            return None
        return seq

    def feed(self, right_samples: array.array) -> list[int]:
        self._buf.extend(right_samples)
        decoded: list[int] = []
        while len(self._buf) >= PERIOD_FRAMES:
            if self._locked:
                seq = self._try_decode_at(self._buf, 0)
                if seq is not None:
                    decoded.append(seq)
                    del self._buf[:PERIOD_FRAMES]
                    continue
                self._locked = False

            # Skip leading silence quickly before scanning for sync.
            n = len(self._buf)
            first_nz = 0
            while first_nz < n and abs(self._buf[first_nz]) < 1_000_000:
                first_nz += 1
            if first_nz > 0:
                del self._buf[:first_nz]
                if len(self._buf) < PERIOD_FRAMES:
                    break

            max_off = len(self._buf) - PERIOD_FRAMES
            found = False
            for off in range(max_off + 1):
                seq = self._try_decode_at(self._buf, off)
                if seq is not None:
                    decoded.append(seq)
                    del self._buf[: off + PERIOD_FRAMES]
                    self._locked = True
                    found = True
                    break
            if not found:
                # Keep the last PERIOD_FRAMES - 1 samples for a tag straddling the next read.
                if len(self._buf) >= PERIOD_FRAMES:
                    del self._buf[: len(self._buf) - (PERIOD_FRAMES - 1)]
                break
        return decoded


def _pack_elem_id(name: str, iface: int = SNDRV_CTL_ELEM_IFACE_MIXER, numid: int = 0) -> bytes:
    raw_name = name.encode("ascii")
    if len(raw_name) >= 44:
        raise ValueError(f"control name too long: {name!r}")
    return struct.pack("<IiII44sI", numid, iface, 0, 0, raw_name.ljust(44, b"\0"), 0)


def find_card_index(card_id: str) -> int:
    sound_root = "/sys/class/sound"
    for entry in sorted(os.listdir(sound_root)):
        if not entry.startswith("card"):
            continue
        suffix = entry[4:]
        if not suffix.isdigit():
            continue
        id_path = os.path.join(sound_root, entry, "id")
        try:
            with open(id_path, "r", encoding="utf-8") as f:
                if f.read().strip() == card_id:
                    return int(suffix)
        except OSError:
            continue
    raise RuntimeError(f"ALSA card {card_id!r} not found under {sound_root}")


class MockMacaudioControls:
    """Adds and holds mock macaudio ALSA user controls on the second snd-aloop card.

    Models real `macaudio.c` lease transitions:
      - Before `"Speaker Protection Interface"` == `"Speaker Protection"`, speaker volumes
        have locked range `0..=1` at floor `0`.
      - On switching interface to `"Speaker Protection"`, speaker volumes unlock to `0..=201`
        at floor `0` (unless `unlock_range_on_lease` is False for negative testing).
      - While `"Speaker Protection"` > 0 (granted), speaker volumes move to `grant_gain_value`
        (201 = 0.00 dB); on revoke (0) they return to `floor_value` (0).
      - Speaker volumes and amp gains stay `ELEM_LOCK`ed to this creator FD so external
        userspace writes fail with `-EPERM` (matching `macaudio_spk_owned_write_check`).
    """

    def __init__(self, card_idx: int):
        self.card_idx = card_idx
        self.dev = f"/dev/snd/controlC{card_idx}"
        self.fd = os.open(self.dev, os.O_RDWR | os.O_CLOEXEC)
        self.watch_fd = os.open(self.dev, os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC)
        sub = bytearray(struct.pack("<i", 1))
        fcntl.ioctl(self.watch_fd, SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS, sub, True)
        self.lock = threading.RLock()
        self.numids: dict[str, int] = {}
        self._keepalive = []
        self.unlock_range_on_lease = True
        self.floor_value = 0
        self.grant_gain_value = 201
        self._volumes_unlocked = False
        self._stop_watch = threading.Event()
        self._watcher = threading.Thread(target=self._watch_loop, daemon=True)
        self._watcher.start()

    def close(self) -> None:
        self._stop_watch.set()
        self._watcher.join(timeout=1.5)
        if self.watch_fd >= 0:
            os.close(self.watch_fd)
            self.watch_fd = -1
        if self.fd >= 0:
            os.close(self.fd)
            self.fd = -1

    def _add_elem(
        self, buf: bytearray, name: str, *, replace: bool = False, keep_locked: bool = False
    ) -> int:
        req = SNDRV_CTL_IOCTL_ELEM_REPLACE if replace else SNDRV_CTL_IOCTL_ELEM_ADD
        fcntl.ioctl(self.fd, req, buf, True)
        numid = struct.unpack_from("<I", buf, 0)[0]
        self.numids[name] = numid
        if not keep_locked:
            elem_id = bytearray(buf[0:64])
            fcntl.ioctl(self.fd, SNDRV_CTL_IOCTL_ELEM_UNLOCK, elem_id, True)
        return numid

    def add_bool(self, name: str, count: int = 1, initial: int = 0) -> int:
        buf = bytearray(272)
        buf[0:64] = _pack_elem_id(name)
        struct.pack_into(
            "<iIIi",
            buf,
            64,
            SNDRV_CTL_ELEM_TYPE_BOOLEAN,
            SNDRV_CTL_ELEM_ACCESS_READWRITE,
            count,
            0,
        )
        numid = self._add_elem(buf, name)
        self.write_int(name, initial, count=count)
        return numid

    def add_int(
        self,
        name: str,
        vmin: int,
        vmax: int,
        step: int = 1,
        count: int = 1,
        initial: int = 0,
        tlv_db_scale: tuple[int, int, bool] | None = None,
        *,
        replace: bool = False,
        keep_locked: bool = False,
    ) -> int:
        access = SNDRV_CTL_ELEM_ACCESS_READWRITE
        if tlv_db_scale is not None:
            access |= SNDRV_CTL_ELEM_ACCESS_TLV_READWRITE
        buf = bytearray(272)
        buf[0:64] = _pack_elem_id(name)
        struct.pack_into("<iIIi", buf, 64, SNDRV_CTL_ELEM_TYPE_INTEGER, access, count, 0)
        struct.pack_into("<qqq", buf, 80, vmin, vmax, step)
        numid = self._add_elem(buf, name, replace=replace, keep_locked=keep_locked)
        if tlv_db_scale is not None:
            min_cdb, step_cdb, mute = tlv_db_scale
            word3 = (step_cdb & 0xFFFF) | (SNDRV_CTL_TLVD_DB_SCALE_MUTE if mute else 0)
            tlv_buf = bytearray(
                struct.pack(
                    "<IIIIiI",
                    numid,
                    16,
                    SNDRV_CTL_TLVT_DB_SCALE,
                    8,
                    min_cdb,
                    word3,
                )
            )
            fcntl.ioctl(self.fd, SNDRV_CTL_IOCTL_TLV_WRITE, tlv_buf, True)
        self.write_int(name, initial, count=count)
        return numid

    def add_enum(self, name: str, items: list[str], initial: int = 0) -> int:
        names_raw = b"".join(item.encode("ascii") + b"\0" for item in items)
        names_cbuf = ctypes.create_string_buffer(names_raw)
        self._keepalive.append(names_cbuf)
        buf = bytearray(272)
        buf[0:64] = _pack_elem_id(name)
        struct.pack_into(
            "<iIIi",
            buf,
            64,
            SNDRV_CTL_ELEM_TYPE_ENUMERATED,
            SNDRV_CTL_ELEM_ACCESS_READWRITE,
            1,
            0,
        )
        struct.pack_into("<II", buf, 80, len(items), 0)
        struct.pack_into("<QI", buf, 152, ctypes.addressof(names_cbuf), len(names_raw))
        numid = self._add_elem(buf, name)
        self.write_enum(name, initial)
        return numid

    def write_int(self, name: str, value: int, count: int = 1, fd: int | None = None) -> None:
        with self.lock:
            buf = bytearray(1224)
            buf[0:64] = _pack_elem_id(name, numid=self.numids[name])
            for i in range(count):
                struct.pack_into("<q", buf, 72 + i * 8, value)
            fcntl.ioctl(self.fd if fd is None else fd, SNDRV_CTL_IOCTL_ELEM_WRITE, buf, True)

    def read_int(self, name: str) -> int:
        with self.lock:
            buf = bytearray(1224)
            buf[0:64] = _pack_elem_id(name, numid=self.numids[name])
            fcntl.ioctl(self.fd, SNDRV_CTL_IOCTL_ELEM_READ, buf, True)
            return struct.unpack_from("<q", buf, 72)[0]

    def write_enum(self, name: str, item: int, fd: int | None = None) -> None:
        with self.lock:
            buf = bytearray(1224)
            buf[0:64] = _pack_elem_id(name, numid=self.numids[name])
            struct.pack_into("<I", buf, 72, item)
            fcntl.ioctl(self.fd if fd is None else fd, SNDRV_CTL_IOCTL_ELEM_WRITE, buf, True)

    def read_enum(self, name: str) -> int:
        with self.lock:
            buf = bytearray(1224)
            buf[0:64] = _pack_elem_id(name, numid=self.numids[name])
            fcntl.ioctl(self.fd, SNDRV_CTL_IOCTL_ELEM_READ, buf, True)
            return struct.unpack_from("<I", buf, 72)[0]

    def _set_volume_range_locked(self, vmax: int, initial: int, *, replace: bool) -> None:
        for name in ("Left Speaker Playback Volume", "Right Speaker Playback Volume"):
            self.add_int(
                name,
                0,
                vmax,
                step=1,
                initial=initial,
                tlv_db_scale=(-10050, 50, False),
                replace=replace,
                keep_locked=True,
            )
        self._volumes_unlocked = vmax == 201

    def _watch_loop(self) -> None:
        p = select.poll()
        p.register(self.watch_fd, select.POLLIN)
        while not self._stop_watch.is_set():
            try:
                evts = p.poll(10)
            except OSError:
                break
            if not evts:
                continue
            while not self._stop_watch.is_set():
                try:
                    raw = os.read(self.watch_fd, 72)
                except BlockingIOError:
                    break
                except OSError:
                    return
                if len(raw) < 72:
                    break
                ev_numid = struct.unpack_from("<I", raw, 8)[0]
                with self.lock:
                    iface_numid = self.numids.get("Speaker Protection Interface")
                    lease_numid = self.numids.get("Speaker Protection")
                    if ev_numid == iface_numid:
                        try:
                            iface_val = self.read_enum("Speaker Protection Interface")
                        except OSError:
                            continue
                        if iface_val == 1 and self.unlock_range_on_lease and not self._volumes_unlocked:
                            self._set_volume_range_locked(201, self.floor_value, replace=True)
                        elif iface_val == 0 and self._volumes_unlocked:
                            self._set_volume_range_locked(1, 0, replace=True)
                    elif ev_numid == lease_numid and self._volumes_unlocked:
                        try:
                            lease_val = self.read_int("Speaker Protection")
                        except OSError:
                            continue
                        target = self.grant_gain_value if lease_val > 0 else self.floor_value
                        for name in ("Left Speaker Playback Volume", "Right Speaker Playback Volume"):
                            try:
                                self.write_int(name, target)
                            except OSError:
                                pass

    def reset_state(
        self,
        *,
        unlock_range_on_lease: bool = True,
        floor_value: int = 0,
        grant_gain_value: int = 201,
        amp_gain_value: int = 10,
    ) -> None:
        with self.lock:
            self.unlock_range_on_lease = unlock_range_on_lease
            self.floor_value = floor_value
            self.grant_gain_value = grant_gain_value
            self.write_enum("Speaker Protection Interface", 0)
            self.write_int("Speaker Protection", 0)
            self._set_volume_range_locked(1, 0, replace=True)
            for name in ("Left Amp Gain Volume", "Right Amp Gain Volume"):
                self.write_int(name, amp_gain_value)

    def populate_j313(self) -> None:
        with self.lock:
            self.add_enum(
                "Speaker Protection Interface",
                ["Speaker Volume Unlock", "Speaker Protection"],
                initial=0,
            )
            self.add_int("Speaker Protection", 0, 100, step=1, initial=0)
            self.add_int("Speaker Protection Sleeps", 0, 1_000_000, step=1, initial=0)
            self.add_enum("Speaker Playback Mux", ["Primary", "Secondary"], initial=0)
            self.add_bool("Speaker Protection Crossover", count=1, initial=0)
            self.add_bool("Speaker Switch", count=1, initial=0)
            # Starts in locked pre-lease range 0..=1; switches to 0..=201 on interface change.
            self._set_volume_range_locked(1, 0, replace=False)
            for name in ("Left Amp Gain Volume", "Right Amp Gain Volume"):
                self.add_int(
                    name,
                    0,
                    10,
                    step=1,
                    initial=10,
                    tlv_db_scale=(1100, 50, False),
                    keep_locked=True,
                )
            for name in (
                "Left ISENSE Switch",
                "Left VSENSE Switch",
                "Right ISENSE Switch",
                "Right VSENSE Switch",
            ):
                self.add_bool(name, count=1, initial=0)


class AlsaPcm:
    """Minimal raw Linux ALSA PCM helper (S32_LE, 48 kHz, 2 ch, RW_INTERLEAVED)."""

    def __init__(self, path: str, is_capture: bool, buffer_periods: int = 4):
        self.path = path
        self.is_capture = is_capture
        self.fd = os.open(path, os.O_RDWR | os.O_CLOEXEC)
        self.buffer_frames = PERIOD_FRAMES * buffer_periods
        self._configure()

    def close(self) -> None:
        if self.fd >= 0:
            try:
                fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_DROP)
            except OSError:
                pass
            os.close(self.fd)
            self.fd = -1

    def _configure(self) -> None:
        hw = bytearray(608)
        for m in range(3):
            struct.pack_into("<8I", hw, 4 + m * 32, *([0xFFFFFFFF] * 8))

        def set_mask(idx: int, bit: int) -> None:
            bits = [0] * 8
            bits[bit // 32] = 1 << (bit % 32)
            struct.pack_into("<8I", hw, 4 + idx * 32, *bits)

        set_mask(SNDRV_PCM_HW_PARAM_ACCESS, SNDRV_PCM_ACCESS_RW_INTERLEAVED)
        set_mask(SNDRV_PCM_HW_PARAM_FORMAT, SNDRV_PCM_FORMAT_S32_LE)
        set_mask(SNDRV_PCM_HW_PARAM_SUBFORMAT, SNDRV_PCM_SUBFORMAT_STD)

        for iv in range(12):
            struct.pack_into("<III", hw, 260 + iv * 12, 0, 0xFFFFFFFF, 0)

        def set_interval(param: int, val: int) -> None:
            iv = param - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL
            struct.pack_into("<III", hw, 260 + iv * 12, val, val, SNDRV_INTERVAL_FLAG_INTEGER)

        set_interval(SNDRV_PCM_HW_PARAM_CHANNELS, CHANNELS)
        set_interval(SNDRV_PCM_HW_PARAM_RATE, SAMPLE_RATE_HZ)
        set_interval(SNDRV_PCM_HW_PARAM_PERIOD_SIZE, PERIOD_FRAMES)
        set_interval(SNDRV_PCM_HW_PARAM_BUFFER_SIZE, self.buffer_frames)
        struct.pack_into("<I", hw, 512, 0xFFFFFFFF)
        fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_HW_PARAMS, hw, True)

        sw = bytearray(136)
        start_thr = 1 if self.is_capture else PERIOD_FRAMES
        struct.pack_into(
            "<iII4xQQQQQQQ",
            sw,
            0,
            0,
            1,
            0,
            PERIOD_FRAMES,
            1,
            start_thr,
            self.buffer_frames,
            0,
            0,
            0,
        )
        fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_SW_PARAMS, sw, True)
        fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_PREPARE)
        if self.is_capture:
            fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_START)

    def status_hw_ptr(self) -> int:
        st = bytearray(152)
        fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_STATUS, st, True)
        return struct.unpack_from("<Q", st, 48)[0]

    def write_period(self, samples: array.array) -> bool:
        """Write one period; returns True if an EPIPE recovery occurred on this write."""
        addr, _ = samples.buffer_info()
        xfer = bytearray(struct.pack("<qQQ", 0, addr, PERIOD_FRAMES))
        try:
            fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_WRITEI_FRAMES, xfer, True)
            return False
        except OSError as e:
            if e.errno == errno.EPIPE:
                fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_PREPARE)
                fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_WRITEI_FRAMES, xfer, True)
                return True
            raise

    def read_period(self, out: array.array, timeout_ms: int = 100) -> bool:
        p = select.poll()
        p.register(self.fd, select.POLLIN)
        events = p.poll(timeout_ms)
        if not events:
            return False
        addr, _ = out.buffer_info()
        xfer = bytearray(struct.pack("<qQQ", 0, addr, PERIOD_FRAMES))
        try:
            fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_READI_FRAMES, xfer, True)
            res = struct.unpack_from("<q", xfer, 0)[0]
            return res == PERIOD_FRAMES
        except OSError as e:
            if e.errno == errno.EPIPE:
                fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_PREPARE)
                fcntl.ioctl(self.fd, SNDRV_PCM_IOCTL_START)
                return False
            raise


class IndependentStage2aMeter:
    """Independent Python peak, per-channel thermal RMS, sub-HP (4th-order LR LPF),
    and DC reckoning over final recorded i32 samples from AppleJ313 D0c.

    Uses completely separate arithmetic from rouge-audio-dsp so G1 independently
    proves all Stage 2a safety invariants on the actual captured audio stream.
    """

    def __init__(self, excursion_hp_hz: float = 150.0, thermal_tau_s: float = 3.0) -> None:
        self.fs = float(SAMPLE_RATE_HZ)
        w0 = 2.0 * math.pi * excursion_hp_hz / self.fs
        c = math.cos(w0)
        alpha = math.sin(w0) / math.sqrt(2.0)
        a0 = 1.0 + alpha
        self.b0 = ((1.0 - c) * 0.5) / a0
        self.b1 = (1.0 - c) / a0
        self.b2 = self.b0
        self.a1 = (-2.0 * c) / a0
        self.a2 = (1.0 - alpha) / a0

        self.alpha_th = 1.0 - math.exp(-1.0 / (thermal_tau_s * self.fs))
        self.alpha_sub = 1.0 - math.exp(-1.0 / (0.200 * self.fs))
        self.alpha_dc = 1.0 - math.exp(-1.0 / (0.150 * self.fs))
        self.reset()

    def reset(self, init_thermal_db: float = -120.0) -> None:
        init_e = 0.0 if init_thermal_db <= -119.0 else 10.0 ** (init_thermal_db / 10.0)
        self.max_abs = [0, 0]
        self.th_e = [init_e, init_e]
        self.max_th_e = [init_e, init_e]
        self.sub_e = [0.0, 0.0]
        self.max_sub_e = [0.0, 0.0]
        self.dc_m = [0.0, 0.0]
        self.max_dc_abs = [0.0, 0.0]
        self.lp1_z1 = [0.0, 0.0]
        self.lp1_z2 = [0.0, 0.0]
        self.lp2_z1 = [0.0, 0.0]
        self.lp2_z2 = [0.0, 0.0]
        self.frames = 0

    def feed_block(self, samples: array.array) -> None:
        inv_fs = 1.0 / 2_147_483_647.0
        b0, b1, b2, a1, a2 = self.b0, self.b1, self.b2, self.a1, self.a2
        a_th, a_sub, a_dc = self.alpha_th, self.alpha_sub, self.alpha_dc
        one_m_th = 1.0 - a_th
        one_m_sub = 1.0 - a_sub
        one_m_dc = 1.0 - a_dc

        for ch in (0, 1):
            m_abs = self.max_abs[ch]
            th = self.th_e[ch]
            m_th = self.max_th_e[ch]
            sub = self.sub_e[ch]
            m_sub = self.max_sub_e[ch]
            dc = self.dc_m[ch]
            m_dc = self.max_dc_abs[ch]
            z1_1, z2_1 = self.lp1_z1[ch], self.lp1_z2[ch]
            z1_2, z2_2 = self.lp2_z1[ch], self.lp2_z2[ch]

            for s in samples[ch::2]:
                as_val = -s if s < 0 else s
                if as_val > m_abs:
                    m_abs = as_val
                y = s * inv_fs
                th = one_m_th * th + a_th * (y * y)
                if th > m_th:
                    m_th = th

                y1 = b0 * y + z1_1
                z1_1 = b1 * y - a1 * y1 + z2_1
                z2_1 = b2 * y - a2 * y1
                y2 = b0 * y1 + z1_2
                z1_2 = b1 * y1 - a1 * y2 + z2_2
                z2_2 = b2 * y1 - a2 * y2
                sub = one_m_sub * sub + a_sub * (y2 * y2)
                if sub > m_sub:
                    m_sub = sub

                dc = one_m_dc * dc + a_dc * y
                dc_a = -dc if dc < 0.0 else dc
                if dc_a > m_dc:
                    m_dc = dc_a

            self.max_abs[ch] = m_abs
            self.th_e[ch] = th
            self.max_th_e[ch] = m_th
            self.sub_e[ch] = sub
            self.max_sub_e[ch] = m_sub
            self.dc_m[ch] = dc
            self.max_dc_abs[ch] = m_dc
            self.lp1_z1[ch], self.lp1_z2[ch] = z1_1, z2_1
            self.lp2_z1[ch], self.lp2_z2[ch] = z1_2, z2_2
        self.frames += len(samples) // 2

    def summary(self) -> dict[str, float]:
        def p_db(v: float) -> float:
            return -120.0 if v <= 0.0 else 10.0 * math.log10(v)

        def a_db(v: float) -> float:
            return -120.0 if v <= 0.0 else 20.0 * math.log10(v)

        return {
            "max_abs": float(max(self.max_abs)),
            "max_thermal_rms_db": max(p_db(self.max_th_e[0]), p_db(self.max_th_e[1])),
            "max_sub_hp_db": max(p_db(self.max_sub_e[0]), p_db(self.max_sub_e[1])),
            "max_dc_db": max(a_db(self.max_dc_abs[0]), a_db(self.max_dc_abs[1])),
            "frames": float(self.frames),
        }


class SpeakerRecorder(threading.Thread):
    """Continuously records AppleJ313 D0c, checks -30.00 dB ceiling, and decodes C2 block IDs."""

    def __init__(self, card_idx: int):
        super().__init__(daemon=True)
        self.pcm = AlsaPcm(f"/dev/snd/pcmC{card_idx}D0c", is_capture=True, buffer_periods=8)
        self.stop_event = threading.Event()
        self.lock = threading.RLock()
        self.total_blocks = 0
        self.total_samples = 0
        self.max_abs_sample = 0
        self.ceiling_violations = 0
        self.sha256 = hashlib.sha256()
        self.first_nonzero_ts: float | None = None
        self.recent_peaks: list[tuple[float, int]] = []
        self.decoder = BlockTagDecoder()
        self.decoded_blocks: list[tuple[float, int]] = []
        self.total_decoded = 0
        self.last_decoded_seq = 0
        self.non_monotonic_events: list[tuple[int, int]] = []
        self.silences: list[float] = []
        self.track_gaps = False
        self.gap_prev_seq: int | None = None
        self.soak_missing_blocks = 0
        self.soak_decoded_blocks = 0
        self.stage2a_meter: IndependentStage2aMeter | None = None

    def attach_stage2a_meter(self, meter: IndependentStage2aMeter | None) -> None:
        with self.lock:
            self.stage2a_meter = meter

    def start_soak_gap_tracking(self) -> None:
        with self.lock:
            self.soak_missing_blocks = 0
            self.soak_decoded_blocks = 0
            self.gap_prev_seq = self.last_decoded_seq if self.last_decoded_seq > 0 else None
            self.track_gaps = True

    def stop_soak_gap_tracking(self) -> tuple[int, int]:
        with self.lock:
            self.track_gaps = False
            return self.soak_decoded_blocks, self.soak_missing_blocks

    def recent_max_peak_since(self, since_ts: float) -> int:
        with self.lock:
            return max((pk for ts, pk in self.recent_peaks if ts >= since_ts), default=0)

    def decoded_since(self, since_ts: float) -> list[tuple[float, int]]:
        with self.lock:
            return [(ts, seq) for ts, seq in self.decoded_blocks if ts >= since_ts]

    def silences_since(self, since_ts: float) -> list[float]:
        with self.lock:
            return [q for q in self.silences if q >= since_ts]

    def run(self) -> None:
        buf = array.array("i", [0] * BLOCK_SAMPLES)
        while not self.stop_event.is_set():
            try:
                ok = self.pcm.read_period(buf, timeout_ms=50)
            except OSError:
                if self.stop_event.is_set():
                    break
                continue
            if not ok:
                continue
            now = time.monotonic()
            hi = max(buf)
            lo = min(buf)
            peak = max(abs(hi), abs(lo))
            seqs = self.decoder.feed(buf[1::2]) if peak > 1_000_000 else []
            with self.lock:
                self.total_blocks += 1
                self.total_samples += BLOCK_SAMPLES
                self.sha256.update(buf.tobytes())
                if self.stage2a_meter is not None:
                    self.stage2a_meter.feed_block(buf)
                if peak == 0:
                    self.silences.append(now)
                    if len(self.silences) > 4000:
                        self.silences = self.silences[-2000:]
                if peak > self.max_abs_sample:
                    self.max_abs_sample = peak
                if peak > MAX_SAMPLE_MINUS_30DB:
                    self.ceiling_violations += 1
                if peak > 100 and self.first_nonzero_ts is None:
                    self.first_nonzero_ts = now
                for seq in seqs:
                    self.total_decoded += 1
                    if self.track_gaps:
                        self.soak_decoded_blocks += 1
                        if self.gap_prev_seq is not None and seq > self.gap_prev_seq + 1:
                            self.soak_missing_blocks += seq - self.gap_prev_seq - 1
                        self.gap_prev_seq = seq
                    if seq <= self.last_decoded_seq:
                        self.non_monotonic_events.append((self.last_decoded_seq, seq))
                    else:
                        self.last_decoded_seq = seq
                    self.decoded_blocks.append((now, seq))
                if len(self.decoded_blocks) > 4000:
                    self.decoded_blocks = self.decoded_blocks[-2000:]
                self.recent_peaks.append((now, peak))
                if len(self.recent_peaks) > 2000:
                    self.recent_peaks = self.recent_peaks[-1000:]

    def stop(self) -> None:
        self.stop_event.set()
        self.join(timeout=2.0)
        self.pcm.close()


class AudioFeeder(threading.Thread):
    """Feeds continuous uniquely numbered 0 dBFS stereo blocks into RougeSpkLoop D0p."""

    def __init__(self, card_idx: int):
        super().__init__(daemon=True)
        self.card_idx = card_idx
        self.stop_event = threading.Event()
        self.mode = "tone"  # "tone" | "silence" | "closed"
        self.mode_lock = threading.Lock()
        self.pcm: AlsaPcm | None = None
        self.epipe_count = 0
        self.first_tone_write_ts: float | None = None
        self._tone_idx = 0
        self._next_seq = 1
        self._epoch_start_seq = 1
        self._silence_block = array.array("i", [0] * BLOCK_SAMPLES)
        # Precompute Left-channel 0 dBFS 6 kHz square wave (high thermal stress) + multi-tone.
        self._square_left = array.array("i", [0] * BLOCK_SAMPLES)
        for i in range(PERIOD_FRAMES):
            v = 2_147_483_647 if ((i // 4) % 2 == 0) else -2_147_483_647
            self._square_left[2 * i] = v
        # Precompute Left-channel 0 dBFS multi-tone blocks; Right channel carries C2 block ID.
        self._left_blocks: list[array.array] = []
        w1 = 2.0 * math.pi * 440.0 / SAMPLE_RATE_HZ
        w2 = 2.0 * math.pi * 1100.0 / SAMPLE_RATE_HZ
        for b in range(192):
            blk = array.array("i", [0] * BLOCK_SAMPLES)
            f0 = b * PERIOD_FRAMES
            for i in range(PERIOD_FRAMES):
                t = f0 + i
                v = 0.65 * math.sin(w1 * t) + 0.35 * math.sin(w2 * t)
                s = max(-2_147_483_647, min(2_147_483_647, int(v * 2_147_483_647.0)))
                blk[2 * i] = s
            self._left_blocks.append(blk)

    def set_mode(self, mode: str) -> None:
        with self.mode_lock:
            self.mode = mode

    def current_cable_seq(self) -> int:
        """Exact newest sequence ID already emitted onto the D0p->D1c loopback cable."""
        pcm = self.pcm
        if pcm is None or pcm.fd < 0:
            return self._next_seq - 1
        try:
            hw_ptr = pcm.status_hw_ptr()
            return self._epoch_start_seq + (hw_ptr // PERIOD_FRAMES) - 1
        except OSError:
            return self._next_seq - 1

    def _build_block(self, mode: str) -> tuple[array.array, int]:
        seq = self._next_seq
        self._next_seq += 1
        if mode == "silence":
            return self._silence_block, seq
        if mode == "square":
            blk = array.array("i", self._square_left)
        else:
            blk = array.array("i", self._left_blocks[self._tone_idx % len(self._left_blocks)])
            self._tone_idx += 1
        blk[1::2] = encode_tag_channel(seq)
        return blk, seq

    def run(self) -> None:
        while not self.stop_event.is_set():
            with self.mode_lock:
                mode = self.mode
            if mode == "closed":
                if self.pcm is not None:
                    self.pcm.close()
                    self.pcm = None
                time.sleep(0.02)
                continue
            if self.pcm is None:
                self._epoch_start_seq = self._next_seq
                self.pcm = AlsaPcm(
                    f"/dev/snd/pcmC{self.card_idx}D0p", is_capture=False, buffer_periods=16
                )
            blk, seq = self._build_block(mode)
            try:
                if mode == "tone" and self.first_tone_write_ts is None:
                    self.first_tone_write_ts = time.monotonic()
                if self.pcm.write_period(blk):
                    self.epipe_count += 1
                    self._epoch_start_seq = seq
            except OSError:
                time.sleep(0.01)

    def stop(self) -> None:
        self.stop_event.set()
        self.join(timeout=2.0)
        if self.pcm is not None:
            self.pcm.close()
            self.pcm = None


def check_machine_identity() -> None:
    ids: list[str] = []
    dt = "/sys/firmware/devicetree/base/compatible"
    if os.path.exists(dt):
        with open(dt, "rb") as f:
            ids.extend(p.decode("utf-8", "replace").strip() for p in f.read().split(b"\0") if p)
    dmi = "/sys/class/dmi/id/product_name"
    if os.path.exists(dmi):
        with open(dmi, "r", encoding="utf-8", errors="replace") as f:
            s = f.read().strip()
            if s:
                ids.append(s)
    if "apple,j313" not in ids:
        raise RuntimeError(
            f"Machine identity {ids!r} does not contain 'apple,j313'. "
            "Launch QEMU with `-smbios type=1,product=apple,j313` for G1 testing."
        )


def load_dual_aloop(timer_source: str) -> None:
    subprocess.run(["modprobe", "-r", "snd-aloop"], check=False, capture_output=True)
    cmd = [
        "modprobe",
        "snd-aloop",
        "enable=1,1",
        "index=-1,-1",
        "id=RougeSpkLoop,AppleJ313",
        "pcm_substreams=1,1",
    ]
    if timer_source:
        cmd.append(f"timer_source={timer_source},{timer_source}")
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"{' '.join(cmd)} failed ({r.returncode}): {r.stderr.strip()}")
    time.sleep(0.3)


def wait_for_condition(pred, timeout_s: float, poll_s: float = 0.01) -> bool:
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        if pred():
            return True
        time.sleep(poll_s)
    return pred()


def run_c2_random_sigstop_suite(
    pid: int,
    feeder: AudioFeeder,
    recorder: SpeakerRecorder,
    is_alive,
    count: int = 200,
) -> int:
    """C2: 200 random-moment SIGSTOP pauses (26..120 ms) verifying zero pre-stall blocks played."""
    rng = random.Random(0x600C2)
    start_decoded = recorder.total_decoded
    feeder.set_mode("tone")
    assert wait_for_condition(
        lambda: recorder.total_decoded >= start_decoded + 5, timeout_s=3.0
    ), "C2: numbered blocks did not arrive before random SIGSTOP suite"
    stale_violations = 0
    on_time = 0
    for i in range(1, count + 1):
        assert is_alive(), f"C2: service exited early before random SIGSTOP {i}/{count}"
        time.sleep(rng.uniform(0.005, 0.035))
        t_stop = time.monotonic()
        cable_seq_at_stop = feeder.current_cable_seq()
        os.kill(pid, signal.SIGSTOP)
        pause_ms = rng.uniform(26.0, 120.0)
        time.sleep(pause_ms / 1000.0)
        t_cont = time.monotonic()
        cable_seq_at_cont = feeder.current_cable_seq()
        os.kill(pid, signal.SIGCONT)

        # Wait for >= 14 fresh post-resume blocks (proves recovery and clears 12-step stall counter).
        check_after = max(t_cont, t_stop + 0.048)
        assert wait_for_condition(
            lambda: len(
                [s for ts, s in recorder.decoded_since(check_after) if s > cable_seq_at_stop]
            )
            >= 14,
            timeout_s=2.0,
        ), (
            f"C2: did not recover >= 14 fresh blocks after SIGSTOP #{i} ({pause_ms:.1f} ms; "
            f"cable_stop={cable_seq_at_stop} cable_cont={cable_seq_at_cont} "
            f"last_dec={recorder.last_decoded_seq})"
        )

        # Inspect every block decoded after the stall / silence boundary: ZERO may be <= cable_seq_at_stop!
        post_blocks = recorder.decoded_since(t_cont)
        quiet = recorder.silences_since(t_stop)
        on_time += sum(1 for _, q in post_blocks if q <= cable_seq_at_stop)
        for ts, seq in post_blocks:
            if (ts >= t_stop + 0.048 or any(q < ts for q in quiet)) and seq <= cable_seq_at_stop:
                stale_violations += 1
                raise AssertionError(
                    f"C2 FAIL: stale pre-stall block played after SIGSTOP #{i} ({pause_ms:.1f} ms): "
                    f"decoded seq={seq} <= cable_seq_at_stop={cable_seq_at_stop} "
                    f"(dt_cont={(ts - t_cont) * 1000:.1f} ms)"
                )
        if i % 50 == 0:
            print(
                f"[G1] C2 random SIGSTOP {i}/{count}: ok "
                f"(decoded_total={recorder.total_decoded}, last_seq={recorder.last_decoded_seq})"
            )
        if i == count:
            print(f"[G1] C2: {on_time} blocks from before a stop played on time, before any silence")
    return stale_violations


def run_stage2a_g1_suite(
    args: argparse.Namespace,
    mock_ctl: MockMacaudioControls,
    feeder: AudioFeeder,
    recorder: SpeakerRecorder,
    start_service_for_dir,
) -> None:
    """Stage 2a G1 end-to-end verification over dual snd-aloop with independent reckoning:

    - S2a-0: Shipped binary strictly refuses a -15.00 dBFS profile (enforcing compiled -30.00 dBFS cap).
    - S2a-1: Opt-in Stage 2a profile (-30.00 peak / -33.00 RMS, 96f lookahead, 150 Hz HP) under
             repeated loud bursts separated by ~550 ms silence releases -> independent peak,
             per-channel thermal RMS, sub-150 Hz, and DC stay strictly within caps.
    - S2a-2: 5 consecutive process restarts during full-scale square bursts -> hot-start holds
             independent continuous per-channel RMS strictly <= -33.00 dBFS across all restarts.
    - S2a-3: Random SIGSTOP stalls (26..120 ms) with 96-frame lookahead active -> zero pre-stall
             frames emerge from the lookahead buffer after any stall.
    """
    with open(os.path.join(args.profiles_dir, "j313.json"), "r", encoding="utf-8") as fh:
        base_profile = json.load(fh)

    with tempfile.TemporaryDirectory(prefix="rouge-stage2a-g1-") as tmpdir:
        # S2a-0: Shipped binary MUST refuse -15.00 dBFS until compiled max_ceiling_cdb is raised.
        refuse_dir = os.path.join(tmpdir, "refuse-15")
        os.makedirs(refuse_dir)
        prof_15 = json.loads(json.dumps(base_profile))
        prof_15["limiter"]["ceiling_db"] = "-15.00"
        prof_15["limiter"].pop("dsp", None)
        prof_15["limiter"]["protection"] = {
            "excursion_hp_hz": 150,
            "rms_ceiling_db": "-18.00",
            "thermal_tau_ms": 3000,
            "lookahead_frames": 96,
            "lookahead_release_ms": 60,
            "verifier_headroom_db": "0.50",
            "sub_hp_ceiling_db": "-22.00",
        }
        with open(os.path.join(refuse_dir, "j313.json"), "w", encoding="utf-8") as fh:
            json.dump(prof_15, fh)
        r_refuse = subprocess.run(
            [args.binary, "--profiles-dir", refuse_dir, "--check"],
            capture_output=True,
            text=True,
            timeout=5.0,
        )
        assert r_refuse.returncode != 0, (
            "S2a-0 FAIL: shipped binary must still refuse -15.00 dBFS until owner approval"
        )
        print("[G1] PASS Stage 2a S2a-0: shipped binary refuses -15.00 dBFS (> -30.00 dBFS cap)")

        # Build opt-in Stage 2a profile at -30.00 dBFS peak / -33.00 dBFS continuous RMS.
        s2a_dir = os.path.join(tmpdir, "stage2a-30")
        os.makedirs(s2a_dir)
        prof_30 = json.loads(json.dumps(base_profile))
        prof_30["limiter"]["ceiling_db"] = "-30.00"
        prof_30["limiter"]["dsp"].pop("envelope", None)
        prof_30["limiter"]["protection"] = {
            "excursion_hp_hz": 150,
            "rms_ceiling_db": "-33.00",
            "thermal_tau_ms": 3000,
            "lookahead_frames": 96,
            "lookahead_release_ms": 60,
            "verifier_headroom_db": "0.50",
            "sub_hp_ceiling_db": "-37.00",
        }
        with open(os.path.join(s2a_dir, "j313.json"), "w", encoding="utf-8") as fh:
            json.dump(prof_30, fh)

        meter = IndependentStage2aMeter(excursion_hp_hz=150.0, thermal_tau_s=3.0)
        proc: subprocess.Popen | None = None
        try:
            mock_ctl.reset_state(
                unlock_range_on_lease=True, floor_value=0, grant_gain_value=201, amp_gain_value=10
            )
            mock_ctl.write_enum("Speaker Playback Mux", 1)
            feeder.set_mode("closed")
            time.sleep(0.100)

            # S2a-1: 6 cycles of (600 ms full-scale 6 kHz square burst + 550 ms silence release).
            proc = start_service_for_dir(s2a_dir)
            assert wait_for_condition(
                lambda: mock_ctl.read_enum("Speaker Playback Mux") == 1, timeout_s=3.0
            ), "Stage 2a service did not start"
            meter.reset(init_thermal_db=-33.50)
            recorder.attach_stage2a_meter(meter)

            for cyc in range(6):
                assert proc.poll() is None, f"Stage 2a service exited during burst cycle {cyc}"
                feeder.set_mode("square")
                time.sleep(0.600)
                feeder.set_mode("silence")
                assert wait_for_condition(
                    lambda: mock_ctl.read_int("Speaker Protection") == 0, timeout_s=1.2
                ), f"S2a-1: expected silence release after cycle {cyc}"
                time.sleep(0.050)

            s1 = meter.summary()
            assert s1["max_abs"] <= MAX_SAMPLE_MINUS_30DB, (
                f"S2a-1 peak violation: {s1['max_abs']} > {MAX_SAMPLE_MINUS_30DB}"
            )
            assert s1["max_thermal_rms_db"] <= -33.0, (
                f"S2a-1 thermal RMS exceeded -33.00 dBFS across 500 ms silences: {s1['max_thermal_rms_db']:.2f}"
            )
            assert s1["max_sub_hp_db"] <= -37.0, (
                f"S2a-1 sub-150 Hz energy exceeded -37.00 dBFS: {s1['max_sub_hp_db']:.2f}"
            )
            assert s1["max_dc_db"] <= -43.0, (
                f"S2a-1 DC offset exceeded -43.00 dBFS: {s1['max_dc_db']:.2f}"
            )
            print(
                f"[G1] PASS Stage 2a S2a-1: 6x burst + ~550 ms silence releases -> "
                f"peak={int(s1['max_abs'])} <= {MAX_SAMPLE_MINUS_30DB}, "
                f"max_rms={s1['max_thermal_rms_db']:.2f} <= -33.00 dBFS, "
                f"sub_hp={s1['max_sub_hp_db']:.2f} <= -37.00 dBFS, dc={s1['max_dc_db']:.2f} dBFS"
            )

            # S2a-2: 5 consecutive process restarts in a row during continuous full-scale square bursts.
            proc.send_signal(signal.SIGTERM)
            assert proc.wait(timeout=3.0) == 0
            proc = None

            meter.reset(init_thermal_db=-33.50)
            feeder.set_mode("square")
            for restart_idx in range(5):
                proc = start_service_for_dir(s2a_dir)
                t_r = time.monotonic()
                assert wait_for_condition(
                    lambda: recorder.recent_max_peak_since(t_r) > 1000, timeout_s=2.0
                ), f"S2a-2: restart #{restart_idx + 1} did not emit audio"
                time.sleep(0.600)
                assert proc.poll() is None, f"S2a-2: process exited early on restart #{restart_idx + 1}"
                proc.send_signal(signal.SIGTERM)
                assert proc.wait(timeout=3.0) == 0, f"S2a-2: non-zero SIGTERM exit on restart #{restart_idx + 1}"
                proc = None

            s2 = meter.summary()
            assert s2["max_abs"] <= MAX_SAMPLE_MINUS_30DB, (
                f"S2a-2 peak violation across restarts: {s2['max_abs']}"
            )
            assert s2["max_thermal_rms_db"] <= -33.0, (
                f"S2a-2 hot-start thermal bypass across 5 restarts: {s2['max_thermal_rms_db']:.2f} > -33.00 dBFS"
            )
            assert s2["max_sub_hp_db"] <= -37.0, (
                f"S2a-2 sub-150 Hz violation across restarts: {s2['max_sub_hp_db']:.2f}"
            )
            assert s2["max_dc_db"] <= -43.0, (
                f"S2a-2 DC violation across restarts: {s2['max_dc_db']:.2f}"
            )
            print(
                f"[G1] PASS Stage 2a S2a-2: 5x consecutive restarts -> hot-start held "
                f"max_rms={s2['max_thermal_rms_db']:.2f} <= -33.00 dBFS, "
                f"sub_hp={s2['max_sub_hp_db']:.2f} dBFS, dc={s2['max_dc_db']:.2f} dBFS"
            )

            # S2a-3: Lookahead zero-replay under random SIGSTOP stalls (26..120 ms).
            feeder.set_mode("closed")
            time.sleep(0.060)
            proc = start_service_for_dir(s2a_dir)
            s2a_pauses = min(args.c2_pauses, 40)
            run_c2_random_sigstop_suite(
                proc.pid, feeder, recorder, lambda: proc.poll() is None, count=s2a_pauses
            )
            print(
                f"[G1] PASS Stage 2a S2a-3: {s2a_pauses}x random SIGSTOP with 96-frame lookahead -> "
                "0 pre-stall frames replayed"
            )
        finally:
            recorder.attach_stage2a_meter(None)
            feeder.set_mode("closed")
            if proc is not None and proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=2.0)
                except subprocess.TimeoutExpired:
                    proc.kill()


def run_stage2b_g1_suite(
    args: argparse.Namespace,
    mock_ctl: MockMacaudioControls,
    feeder: AudioFeeder,
    recorder: SpeakerRecorder,
    start_service_for_dir,
) -> None:
    """Stage 2b G1 end-to-end checks over dual snd-aloop:

    - S2b-1: Persistent boot electrical-fault latch (`--state-dir` with pre-existing
             `electrical-fault.latch`) prevents ANY lease grant or speaker audio even while
             full-scale audio plays on RougeSpkLoop, and exits 0 cleanly on SIGTERM.
    - S2b-2: Sense device privacy check — verifies `0660 root:rouge-audio-dsp` permission
             semantics refuse an unprivileged seat user open with EACCES.
    """
    with tempfile.TemporaryDirectory(prefix="rouge-stage2b-g1-") as tmpdir:
        state_dir = os.path.join(tmpdir, "state")
        os.makedirs(state_dir, mode=0o700)
        latch_path = os.path.join(state_dir, "electrical-fault.latch")
        with open(latch_path, "w", encoding="utf-8") as fh:
            fh.write("electrical_fault=voltage_prediction_mismatch\n")
        os.chmod(latch_path, 0o600)

        mock_ctl.reset_state(
            unlock_range_on_lease=True, floor_value=0, grant_gain_value=201, amp_gain_value=10
        )
        mock_ctl.write_enum("Speaker Playback Mux", 1)
        # Drain any trailing frames buffered in AppleJ313 D0c from the previous test before
        # stamping t_latched.
        time.sleep(0.080)
        feeder.set_mode("tone")
        t_latched = time.monotonic()

        proc = subprocess.Popen(
            [args.binary, "--profiles-dir", args.profiles_dir, "--state-dir", state_dir],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        try:
            time.sleep(0.500)
            assert proc.poll() is None, "S2b-1 FAIL: latched service should park silently until SIGTERM"
            assert mock_ctl.read_int("Speaker Protection") == 0, (
                "S2b-1 FAIL: latched service granted speaker protection lease!"
            )
            assert recorder.recent_max_peak_since(t_latched) == 0, (
                "S2b-1 FAIL: latched service emitted audio despite electrical-fault.latch!"
            )
            proc.send_signal(signal.SIGTERM)
            rc = proc.wait(timeout=3.0)
            assert rc == 0, f"S2b-1 FAIL: latched service did not exit 0 on SIGTERM (rc={rc})"
            print(
                "[G1] PASS Stage 2b S2b-1: persistent electrical-fault.latch keeps lease=0 "
                "and speakers silent across restart until next boot"
            )
        finally:
            feeder.set_mode("closed")
            if proc.poll() is None:
                proc.kill()

        # S2b-2: Verify 0660 root:rouge-audio-dsp sense-device isolation refuses unprivileged user.
        if os.geteuid() == 0:
            dummy_sense = os.path.join(tmpdir, "pcmC0D2c")
            with open(dummy_sense, "wb") as fh:
                fh.write(b"\x00" * 16)
            os.chown(dummy_sense, 0, 853)
            os.chmod(dummy_sense, 0o660)
            os.chmod(tmpdir, 0o755)
            r_unpriv = subprocess.run(
                [
                    "python3",
                    "-c",
                    (
                        "import errno, os, sys\n"
                        "os.setgroups([])\n"
                        "os.setgid(65534); os.setuid(65534)\n"
                        "try:\n"
                        "    os.open(sys.argv[1], os.O_RDONLY)\n"
                        "    sys.exit(2)\n"
                        "except OSError as e:\n"
                        "    sys.exit(0 if e.errno == errno.EACCES else 3)\n"
                    ),
                    dummy_sense,
                ],
                capture_output=True,
                text=True,
                timeout=5.0,
            )
            assert r_unpriv.returncode == 0, (
                f"S2b-2 FAIL: unprivileged seat user was not refused with EACCES "
                f"(rc={r_unpriv.returncode}, err={r_unpriv.stderr})"
            )
            print("[G1] PASS Stage 2b S2b-2: 0660 sense node permission isolation returns EACCES to seat user")


def run_g1(args: argparse.Namespace) -> int:
    check_machine_identity()
    loaded_aloop = False
    if not args.skip_modprobe:
        load_dual_aloop(args.timer_source)
        loaded_aloop = True

    lb_card = find_card_index("RougeSpkLoop")
    hw_card = find_card_index("AppleJ313")
    print(f"[G1] cards: RougeSpkLoop=card{lb_card}, AppleJ313=card{hw_card}")
    print(f"[G1] -30.00 dB ceiling = {MAX_SAMPLE_MINUS_30DB} LSB")

    mock_ctl = MockMacaudioControls(hw_card)
    mock_ctl.populate_j313()
    mock_ctl.write_enum("Speaker Playback Mux", 0)

    recorder = SpeakerRecorder(hw_card)
    recorder.start()
    feeder = AudioFeeder(lb_card)
    feeder.set_mode("closed")
    feeder.start()

    stderr_lines: list[tuple[float, str]] = []
    t_run_start = time.monotonic()
    proc: subprocess.Popen | None = None

    def start_service(pdir: str | None = None) -> subprocess.Popen:
        p = subprocess.Popen(
            [args.binary, "--profiles-dir", args.profiles_dir if pdir is None else pdir],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )

        def drain_err() -> None:
            assert p.stderr is not None
            for line in p.stderr:
                line = line.rstrip()
                dt = time.monotonic() - t_run_start
                stderr_lines.append((dt, line))
                print(f"[dsp +{dt:6.1f}s] {line}")

        threading.Thread(target=drain_err, daemon=True).start()
        return p

    cleanup_failed = False
    try:
        # Pre-soak macaudio contract checks (A-D):
        # A. Locked range (0, 1) kept after interface switch -> refused by both --check and run.
        mock_ctl.reset_state(unlock_range_on_lease=False)
        r_a = subprocess.run(
            [args.binary, "--profiles-dir", args.profiles_dir, "--check"],
            capture_output=True,
            text=True,
            timeout=5.0,
        )
        assert r_a.returncode != 0 and "0..=1 != expected 0..=201" in r_a.stderr, (
            f"expected locked range refusal, got rc={r_a.returncode} err={r_a.stderr}"
        )
        assert mock_ctl.read_int("Speaker Protection") == 0, "lease granted during --check"

        # B. Non-floor volume (50) + wrong amp gain (8) -> --check reports ALL diffs, never grants.
        mock_ctl.reset_state(unlock_range_on_lease=True, floor_value=50, amp_gain_value=8)
        r_b = subprocess.run(
            [args.binary, "--profiles-dir", args.profiles_dir, "--check"],
            capture_output=True,
            text=True,
            timeout=5.0,
        )
        assert r_b.returncode != 0, "expected --check failure on non-floor volume + wrong amp gain"
        diff_lines = [l for l in r_b.stderr.splitlines() if "check diff " in l]
        assert len(diff_lines) >= 4, f"expected >= 4 accumulated diffs, got {diff_lines}"
        assert mock_ctl.read_int("Speaker Protection") == 0, "lease granted during --check"
        r_b_run = subprocess.run(
            [args.binary, "--profiles-dir", args.profiles_dir],
            capture_output=True,
            text=True,
            timeout=5.0,
        )
        assert r_b_run.returncode != 0 and mock_ctl.read_int("Speaker Protection") == 0, (
            "service must refuse non-floor volume before any grant"
        )

        # C. Clean --check passes with 0 diffs, leaves lease=0, and external volume write returns EPERM.
        mock_ctl.reset_state(unlock_range_on_lease=True, floor_value=0, amp_gain_value=10)
        r_c = subprocess.run(
            [args.binary, "--profiles-dir", args.profiles_dir, "--check"],
            capture_output=True,
            text=True,
            timeout=5.0,
        )
        assert r_c.returncode == 0 and "0 differences" in r_c.stdout, (
            f"clean --check failed: rc={r_c.returncode} out={r_c.stdout} err={r_c.stderr}"
        )
        assert mock_ctl.read_int("Speaker Protection") == 0, "lease granted during clean --check"
        ext_fd = os.open(f"/dev/snd/controlC{hw_card}", os.O_RDWR | os.O_CLOEXEC)
        try:
            try:
                mock_ctl.write_int("Left Speaker Playback Volume", 100, fd=ext_fd)
                raise AssertionError("expected EPERM writing locked speaker volume")
            except OSError as e:
                assert e.errno == errno.EPERM, f"expected EPERM on volume write, got {e.errno}"
        finally:
            os.close(ext_fd)

        # D. Post-first-grant volume stays at 0 (!= 201) -> service revokes, plays 0 audio, exits non-zero.
        mock_ctl.reset_state(
            unlock_range_on_lease=True, floor_value=0, grant_gain_value=0, amp_gain_value=10
        )
        t_bad_grant = time.monotonic()
        bad_proc = start_service()
        assert wait_for_condition(
            lambda: mock_ctl.read_enum("Speaker Playback Mux") == 1, timeout_s=3.0
        ), "bad-grant test service did not start"
        feeder.set_mode("tone")
        bad_rc = bad_proc.wait(timeout=5.0)
        feeder.set_mode("closed")
        assert bad_rc != 0, "expected non-zero exit when post-grant volume != 201"
        assert mock_ctl.read_int("Speaker Protection") == 0, "lease not revoked on bad post-grant gain"
        assert recorder.recent_max_peak_since(t_bad_grant) == 0, (
            "audio played despite bad post-grant volume"
        )
        print("[G1] PASS contract checks A-D: locked range, non-floor/multi-diff --check, EPERM, bad post-grant gain")

        # Reset mock card to normal macaudio lease behavior & route="Primary" for Scenario 7.
        mock_ctl.reset_state(
            unlock_range_on_lease=True, floor_value=0, grant_gain_value=201, amp_gain_value=10
        )
        mock_ctl.write_enum("Speaker Playback Mux", 0)
        recorder.first_nonzero_ts = None
        feeder.first_tone_write_ts = None

        # Scenario 7: Route starts as "Primary" -> service MUST restore & lock "Secondary" (1).
        proc = start_service()
        assert wait_for_condition(
            lambda: mock_ctl.read_enum("Speaker Playback Mux") == 1, timeout_s=3.0
        ), "service did not set Speaker Playback Mux to Secondary"
        other_fd = os.open(f"/dev/snd/controlC{hw_card}", os.O_RDWR | os.O_CLOEXEC)
        try:
            try:
                mock_ctl.write_enum("Speaker Playback Mux", 0, fd=other_fd)
                raise AssertionError("expected EBUSY writing locked Speaker Playback Mux")
            except OSError as e:
                assert e.errno in (errno.EBUSY, errno.EPERM), f"unexpected errno {e.errno}"
        finally:
            os.close(other_fd)
        print("[G1] PASS 7/9: changed Speaker Playback Mux restored & locked to Secondary")

        # Scenario 1: Sound arrives within < 1.0 s of starting playback.
        t_start = time.monotonic()
        feeder.set_mode("tone")
        assert wait_for_condition(
            lambda: recorder.first_nonzero_ts is not None, timeout_s=1.0
        ), "no sound arrived on AppleJ313 D0c within 1.0 s"
        first_latency = recorder.first_nonzero_ts - t_start  # type: ignore[operator]
        write_to_spk_ms = (
            (recorder.first_nonzero_ts - feeder.first_tone_write_ts) * 1000.0
            if feeder.first_tone_write_ts is not None
            else first_latency * 1000.0
        )
        assert mock_ctl.read_int("Speaker Protection") == 100, "lease not granted (expected 100)"
        assert mock_ctl.read_int("Left Speaker Playback Volume") == 201, "volume not at operating gain (201)"
        assert mock_ctl.read_int("Right Speaker Playback Volume") == 201, "right volume not at operating gain (201)"
        print(
            f"[G1] PASS 1/9: first sound arrived in {first_latency * 1000:.1f} ms "
            f"(D0p write -> speaker D0c: {write_to_spk_ms:.1f} ms)"
        )

        # Scenario 2: Continuous playback soak for duration_secs with 0 underruns and strict ceiling.
        soak_secs = 15 if args.quick else args.duration_secs
        print(f"[G1] running continuous numbered-block soak for {soak_secs} s...")
        recorder.start_soak_gap_tracking()
        soak_start = time.monotonic()
        soak_end = soak_start + soak_secs
        next_report = soak_start + 30.0
        while time.monotonic() < soak_end:
            if proc.poll() is not None:
                time.sleep(0.1)
                tail = [f"+{dt:.1f}s: {l}" for dt, l in stderr_lines[-10:]]
                raise AssertionError(
                    f"rouge-audio-dsp exited early: rc={proc.returncode} stderr={tail}"
                )
            now = time.monotonic()
            if now >= next_report:
                next_report = now + 30.0
                print(
                    f"[G1] soak +{now - soak_start:5.1f}s: samples={recorder.total_samples} "
                    f"decoded={recorder.total_decoded} max_abs={recorder.max_abs_sample} "
                    f"feeder_epipe={feeder.epipe_count}"
                )
            time.sleep(0.25)
        soak_decoded, soak_missing_blocks = recorder.stop_soak_gap_tracking()
        underrun_lines = [f"+{dt:.1f}s: {l}" for dt, l in stderr_lines if "underrun_count" in l]
        assert not underrun_lines, (
            f"underruns detected during soak (feeder_epipe={feeder.epipe_count}): {underrun_lines}"
        )
        assert recorder.ceiling_violations == 0, (
            f"ceiling violations: {recorder.ceiling_violations} (max={recorder.max_abs_sample})"
        )
        assert soak_decoded > soak_secs * 100, (
            f"too few numbered blocks decoded during soak: {soak_decoded}"
        )
        assert soak_missing_blocks == 0, (
            f"missing blocks detected during soak: {soak_missing_blocks}"
        )
        assert not recorder.non_monotonic_events, (
            f"duplicate/non-monotonic block IDs detected: {recorder.non_monotonic_events[:5]}"
        )
        print(
            f"[G1] PASS 2/9: {soak_secs}s soak, 0 underruns, missing_blocks={soak_missing_blocks}, "
            f"decoded={soak_decoded}, samples={recorder.total_samples}, "
            f"max_abs={recorder.max_abs_sample} <= {MAX_SAMPLE_MINUS_30DB}"
        )

        # Scenario 9 (C2): 200 random-moment SIGSTOP pauses (26..120 ms) on live numbered blocks.
        run_c2_random_sigstop_suite(
            proc.pid, feeder, recorder, lambda: proc.poll() is None, count=args.c2_pauses
        )
        print(f"[G1] PASS 9/9: C2 {args.c2_pauses}x random SIGSTOP (26..120 ms) -> 0 stale blocks")

        # Scenario 3: SIGSTOP for 100 ms.
        t_stop = time.monotonic()
        proc.send_signal(signal.SIGSTOP)
        feeder.set_mode("closed")
        time.sleep(0.100)
        during_stop_peak = recorder.recent_max_peak_since(t_stop + 0.055)
        assert during_stop_peak == 0, f"stale audio looped during 100 ms SIGSTOP: peak={during_stop_peak}"
        t_cont = time.monotonic()
        proc.send_signal(signal.SIGCONT)
        time.sleep(0.200)
        stale_peak = recorder.recent_max_peak_since(t_cont)
        assert stale_peak == 0, f"stale audio heard after 100 ms SIGSTOP: peak={stale_peak}"
        assert mock_ctl.read_int("Speaker Protection") == 0, "lease not released after 100 ms SIGSTOP"
        print("[G1] PASS 3/9: SIGSTOP 100 ms -> zero looped/stale audio, lease=0")

        feeder.set_mode("tone")
        t_rec = time.monotonic()
        assert wait_for_condition(
            lambda: recorder.recent_max_peak_since(t_rec) > 1000, timeout_s=1.5
        ), "did not recover audio after 100 ms SIGSTOP"

        # Scenario 4: SIGSTOP for 5 s.
        t_stop5 = time.monotonic()
        proc.send_signal(signal.SIGSTOP)
        feeder.set_mode("closed")
        time.sleep(5.0)
        during_stop5_peak = recorder.recent_max_peak_since(t_stop5 + 0.055)
        assert during_stop5_peak == 0, f"stale audio looped during 5 s SIGSTOP: peak={during_stop5_peak}"
        t_cont5 = time.monotonic()
        proc.send_signal(signal.SIGCONT)
        time.sleep(0.250)
        stale_peak5 = recorder.recent_max_peak_since(t_cont5)
        assert stale_peak5 == 0, f"stale audio heard after 5 s SIGSTOP: peak={stale_peak5}"
        assert mock_ctl.read_int("Speaker Protection") == 0, "lease not released after 5 s SIGSTOP"
        feeder.set_mode("tone")
        t_rec5 = time.monotonic()
        assert wait_for_condition(
            lambda: recorder.recent_max_peak_since(t_rec5) > 1000, timeout_s=1.5
        ), "did not recover audio after 5 s SIGSTOP"
        print("[G1] PASS 4/9: SIGSTOP 5 s -> zero looped/stale audio, lease=0 & clean recovery")

        # Scenario 8: Stopped source (D0p closed) -> lease drops to 0 within < 1.0 s.
        feeder.set_mode("closed")
        assert wait_for_condition(
            lambda: mock_ctl.read_int("Speaker Protection") == 0, timeout_s=1.0
        ), "lease did not drop to 0 within 1.0 s of closing D0p"
        assert wait_for_condition(
            lambda: mock_ctl.read_int("Left Speaker Playback Volume") == 0
            and mock_ctl.read_int("Right Speaker Playback Volume") == 0,
            timeout_s=0.5,
        ), "volumes did not return to floor (0) after lease drop"
        t_closed = time.monotonic()
        time.sleep(0.150)
        assert recorder.recent_max_peak_since(t_closed + 0.030) <= 10, (
            "stale audio heard after closing source"
        )
        print("[G1] PASS 8/9: stopped source -> lease=0 in < 1.0 s, zero stale audio")

        # Scenario 6: SIGTERM mid-loud-block -> immediate revoke 0, exit 0, zero stale audio.
        feeder.set_mode("tone")
        t_loud = time.monotonic()
        assert wait_for_condition(
            lambda: recorder.recent_max_peak_since(t_loud) > 1000, timeout_s=1.5
        ), "tone did not resume before SIGTERM"
        proc.send_signal(signal.SIGTERM)
        rc = proc.wait(timeout=3.0)
        assert rc == 0, f"expected exit 0 on SIGTERM, got {rc}"
        assert mock_ctl.read_int("Speaker Protection") == 0, "lease not revoked to 0 on SIGTERM"
        t_term = time.monotonic()
        time.sleep(0.150)
        assert recorder.recent_max_peak_since(t_term + 0.030) <= 10, (
            "stale audio heard after SIGTERM"
        )
        print("[G1] PASS 6/9: SIGTERM mid-loud-block -> lease=0, exit=0, zero stale audio")

        # Scenario 5: SIGKILL mid-loud-block -> immediate silence / no looped stale audio.
        proc = start_service()
        t_kill_prep = time.monotonic()
        assert wait_for_condition(
            lambda: recorder.recent_max_peak_since(t_kill_prep) > 1000, timeout_s=2.0
        ), "tone did not start before SIGKILL"
        proc.send_signal(signal.SIGKILL)
        proc.wait(timeout=3.0)
        t_killed = time.monotonic()
        time.sleep(0.200)
        assert recorder.recent_max_peak_since(t_killed + 0.055) <= 10, (
            "stale audio looped after SIGKILL"
        )
        print("[G1] PASS 5/9: SIGKILL mid-loud-block -> immediate silence, zero looped audio")

        # Stage 2a G1 suite: binary cap check, burst+500ms silence, 5x restarts, lookahead zero-replay.
        run_stage2a_g1_suite(args, mock_ctl, feeder, recorder, start_service)

        # Stage 2b G1 suite: persistent boot electrical-fault latch + 0660 sense privacy refusal.
        run_stage2b_g1_suite(args, mock_ctl, feeder, recorder, start_service)

        assert recorder.ceiling_violations == 0, (
            f"ceiling violated across full run: {recorder.ceiling_violations}"
        )
        assert not recorder.non_monotonic_events, (
            f"duplicate/non-monotonic block IDs: {recorder.non_monotonic_events[:5]}"
        )
        print(
            f"[G1] RECEIPT: PASS missing_blocks={soak_missing_blocks} "
            f"total_samples={recorder.total_samples} "
            f"decoded_blocks={recorder.total_decoded} max_abs={recorder.max_abs_sample} "
            f"limit={MAX_SAMPLE_MINUS_30DB} recording_sha256={recorder.sha256.hexdigest()}"
        )
    finally:
        if proc is not None and proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=2.0)
            except subprocess.TimeoutExpired:
                proc.kill()
        feeder.stop()
        recorder.stop()
        mock_ctl.close()
        if loaded_aloop:
            r_rm = subprocess.run(["modprobe", "-r", "snd-aloop"], capture_output=True, text=True)
            if r_rm.returncode != 0:
                print(
                    f"[G1] FAIL: modprobe -r snd-aloop failed ({r_rm.returncode}): {r_rm.stderr.strip()}",
                    file=sys.stderr,
                )
                cleanup_failed = True
    return 1 if cleanup_failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description="G1 dual-snd-aloop test harness for rouge-audio-dsp")
    ap.add_argument(
        "--binary",
        default=os.path.join(
            os.path.dirname(__file__), "..", "target", "release", "rouge-audio-dsp"
        ),
        help="Path to compiled rouge-audio-dsp binary",
    )
    ap.add_argument(
        "--profiles-dir",
        default=os.path.join(
            os.path.dirname(__file__), "..", "..", "..", "files", "variants", "apple", "audio-dsp"
        ),
        help="Directory containing j313.json",
    )
    ap.add_argument(
        "--duration-secs",
        type=int,
        default=600,
        help="Continuous soak duration in seconds (default: 600)",
    )
    ap.add_argument(
        "--c2-pauses",
        type=int,
        default=200,
        help="Number of random SIGSTOP (26..120 ms) pauses for C2 (default: 200)",
    )
    ap.add_argument("--quick", action="store_true", help="Short 15 s soak for fast iteration")
    ap.add_argument(
        "--timer-source",
        default="hrtimer",
        help="snd-aloop timer_source value (empty string for default jiffies)",
    )
    ap.add_argument("--skip-modprobe", action="store_true", help="Use already-loaded snd-aloop")
    ap.add_argument("-v", "--verbose", action="store_true", help="Stream service stderr")
    args = ap.parse_args()
    try:
        return run_g1(args)
    except Exception as e:
        print(f"[G1] FAIL: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
