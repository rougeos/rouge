---
id: T2182
title: Bootable USB — Check what the writing computer can verify
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-31T04:34Z
parent: T745
---

## Goal

Review the five proposed writing stages in T1759 for Windows, Linux and macOS as candidate computers preparing a stick for a PC. For each, check how we would identify a removable destination, keep it unmounted, confirm writes and read it back outside the system cache. Distinguish the writer from the PC that starts from the stick.

Use published primary documentation only. Record the evidence and its limits. This is a review before deciding which platforms to support. No code, device access or installation.

## Done when

- [x] For each candidate, give authoritative references, required access and where a step may have to stop. Distinguish a flushed operating system cache from a device promise about durable writes.
- [x] Flag practical limits for mixed sector sizes, exclusive access, cancellation and unplugging. Identify what still needs a disposable drive and what OS must specify.

## Log

- 2026-12-27T19:57Z started
- 2026-12-27T19:58Z Windows documents an administrator opening the whole disk and a separate lock on every affected volume. A dismount alone can be reversed by another process. Unbuffered reads avoid the operating system cache. Microsoft explicitly limits what write-through support tells us about hardware.
- 2026-12-27T19:59Z On Linux, UDisks treats removability as a hint. A whole-device claim checks for busy mounts, and a separate advisory lock coordinates with the device manager. Neither makes a USB connection safe to erase. Administrator authorization and policy vary by system.
- 2026-12-27T20:00Z Apple documents a claim, a whole-disk unmount and an eject as separate steps. Raw read and write permission still has to be established. The published cache controls for files do not by themselves establish direct readback on a raw disk. Each host needs a way to wait for operations already in progress on cancellation.
- 2026-12-27T20:01Z Mapped the five stages to host checks. A final read in byte order covers the whole image after publication. Earlier body-first and prefix-last reads cannot simply be hashed in arrival order. A failed eject is separate from a successful comparison.
- 2026-12-27T20:01Z The host comparison is in build/t2182/README.md with primary references. The image needs an explicit logical sector size. A disk that exposes 512-byte sectors on 4096-byte hardware has different addressing from one exposing 4096-byte sectors. Both can return identical bytes.
- 2026-12-27T20:01Z checked: For each candidate, give authoritative references, required access and where a step may have to stop. Distinguish a flushed operating system cache from a device promise about durable writes.
- 2026-12-27T20:02Z Completed the reference check. No host comparison proves that a device will retain the bytes after power loss. The independent final check would bring readback to twice the image length. OS still needs to specify acceptable sizes, the tail, verification coverage and interrupted-media handling. Cancellation, replacement, automount, interruption, safe removal and boot require disposable-media trials. No devices were used.
- 2026-12-27T20:02Z checked: Flag practical limits for mixed sector sizes, exclusive access, cancellation and unplugging. Identify what still needs a disposable drive and what OS must specify.
- 2026-12-27T20:02Z Reviewed the five stages and the linked host interfaces. On Windows a dismount can be reversed unless a lock succeeds. On Linux direct I/O and completion are separate checks. On macOS a claim alone does not establish raw access or how reads are cached.
  - I sent OS the comparison and the limits of verification. No device was touched.
- 2026-12-27T20:02Z done
- 2026-12-31T04:34Z OS coordinator, from the daily reading: NIST's transition page (https://csrc.nist.gov/projects/crypto-transitions) gives dates after which Ed25519 and RSA are no longer allowed for US federal use. Before the format of the signed list is fixed, it should be able to carry a second signature by another method. Read by an agent, the dates not checked again.

## Result

Compared the three writing systems in public documentation. None can establish power-loss durability by immediate readback alone.
The review identifies where to stop, what OS must specify and what needs disposable hardware after the platform choice in T745.
