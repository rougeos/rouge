---
id: D180
title: Without a TPM, the machine ID is a random ID kept on the machine's own subvolume
status: decided
date: 2026-12-19
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
specs: [4]
---

# D180: Without a TPM, the machine ID is a random ID kept on the machine's own subvolume

On a machine whose firmware has no TPM, the machine ID is made at random at the first start and kept in a file at the top of the `@machine` subvolume; the initramfs reads it at every later start. It is not taken from the firmware's UUID and not computed from a serial number. A machine with a TPM keeps the ID derived from its TPM, unchanged. A machine without a TPM is also no longer waited for: the two waits for a TPM device are skipped when the firmware says there is none.

## Status

Decided on 2026-12-19 by the base system's coordinator, from a proposal with trials (task T260, stage one). It replaces one line of the state model's design ("without a TPM: machine ID from the firmware UUID"), which had never been built. It was not put to the project owner first; the owner can overturn it. What a product image does on a machine with no security chip at all is a separate question, which is the owner's and is open.

## Context

`/etc` is rebuilt in memory at every start ([04](../specs/04-state-model.md)), so `/etc/machine-id` cannot simply be a file that stays. On a machine with a TPM the initramfs derives the ID from a key inside the TPM, before the system's first process reads it, and the same ID comes back at every start.

Without a TPM nothing was built. Measured on 2026-12-19 in a virtual machine with no TPM device: the machine ID was new at every start (four starts, four IDs, and a new journal folder on the persistent subvolume for each); and the start lost about 15 seconds waiting for a TPM that was not there (5.3 s in the initramfs, 10.5 s in the system).

The question became pressing because the first hardware another team is bringing up on our images, Apple Silicon, has no TPM, and a machine whose identity changes at every start cannot be worked on.

## Options considered

1. **The firmware's UUID** (`systemd.machine_id=firmware`), as the state model's design said. systemd reads a firmware or device-tree UUID only in virtual machines of some kinds; the trial machine had none, and the kernel command line, where the option would go, is signed with the image and cannot differ per machine.
2. **A hash of the hardware's serial number**, suggested by the team working on Apple Silicon. A serial number is printed on the box and its formats are known, so an unkeyed hash of it can be guessed, and anything that leaks the ID (a log, a bug report) can be linked to the physical machine. It is the same after a factory reset and under every reinstall, where the state model wants a reset to change the ID. A keyed hash fixes both, but its key must be kept somewhere on the disk in plain form, and then the serial number adds nothing.
3. **A random ID kept on the disk**, in the one persistent place the initramfs can read before the system's first process starts: the `@machine` subvolume, on the same file system as the root. Chosen.
4. **From the machine's secret keeper**, when one exists that is not a TPM (the Secure Enclave on a Mac). That team says its keeper cannot answer in the initramfs, and the ID is an identifier, not a secret.

## Why this option

It gives what systemd asks of a machine ID (made at random, constant afterwards, unique, not derived from hardware) with about a hundred lines of shell and no hardware identifier in it. A factory reset deletes `@machine`, so the ID changes with it, as the design wants. It is the same rule for a Mac, an old PC and a virtual machine.

A machine with a TPM is left as it is: there was no reason to move it, and moving it would have changed the ID of every installed test machine.

## How it works

- A small check, `tpm-expected`, says whether a TPM should be waited for. It says "none" only when every fact that can speak says no: our boot loader reports no TPM or is silent, the firmware has ACPI tables with no TPM entry, there is no TPM event log, the device tree describes no TPM, and no TPM device is present. The boot loader's word alone is not enough: systemd's own check stops there, and ours is stricter on purpose, so that a machine whose TPM appears a moment later never takes a kept ID where it derived one before. When the facts cannot be read, a TPM is waited for, as before.
- With "none", the initramfs mounts `@machine` read-only and reads `machine-id` there. The file must be a regular file, root's alone (mode 600), holding exactly one ID; anything else is refused.
- At the first start there is no file: systemd makes a random ID, and a unit of the running system writes it to `@machine` (a new file, synced, then renamed), so the first start's ID is every later start's.
- A file that is refused is never replaced: replacing it would change the machine's identity silently. The unit fails and says why, and a person removes the file to have a new ID kept.

## What it costs

- The ID can be read by whoever has the disk. That is true of `/etc/machine-id` on any Linux installation; the ID is an identifier and apps are meant to derive their own from it.
- A machine whose TPM is turned off in the firmware after installation gets a new, kept ID in place of its derived one.
- A firmware that publishes a TPM entry in its ACPI tables while the machine has no TPM is waited for as before (about 15 seconds a start) and gets no kept ID. Some virtual machine firmware does this.
- Without a TPM there is still no machine area, so no accounts, until the keeper seam of the same task is built and a keeper exists for that machine.

## Links

- [04 State model](../specs/04-state-model.md), section 8.4.
- `os/files/machine-area/tpm-expected`, `os/files/bootc/dracut/90rouge-machine-id/`, `os/files/bootc/rouge-machine-id-keep`.
- Test D3 (`os/tests/integrity.py`) and `os/tests/test_machine_id.py`.
