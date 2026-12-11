---
id: D102
title: A hard guarantee that the OS is exactly what was shipped
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D103, D106, D107, D120, D121]
specs:
  - specs/21-boot-integrity.md
  - specs/04-state-model.md
  - specs/07-from-source-base.md
---

# D102: A hard guarantee that the OS is exactly what was shipped

Everything the machine runs from its disk, outside the users' folders and the shared config, must be exactly what was shipped. The boot chain, the kernel and every file of the OS are verified cryptographically, at boot and when read, and a system that fails verification does not run.

**Status:** decided on 2026-12-10 by the owner. The scope of the guarantee was accepted in [D103](D103-integrity-guarantee-scope.md). The design that delivers it is being specified in [21-boot-integrity.md](../specs/21-boot-integrity.md) and none of it is built yet. On 2026-12-11 the owner decided that Secure Boot is strongly encouraged but not mandatory ([D106](D106-secure-boot-encouraged.md)), so on a machine with Secure Boot off this guarantee does not hold; that debug builds use a separate key ([D107](D107-separate-debug-key.md)); that user folders are bound to the TPM as well as the password ([D120](D120-tpm-bound-user-folders.md)); and that signing starts with a key held as a GitHub secret, with two keys trusted for rotation ([D121](D121-signing-keys.md)).

## Context

By this point the plan for the disk was settled: a read-only OS image that is verified but not encrypted ([D28](D028-verified-os-encrypted-users.md)), one encrypted folder per user, and a small shared config for the machine ([D30](D030-shared-config.md)). The owner asked what ensures that the kernel and the OS cannot be tampered with, whether that is what Secure Boot provides, and whether the whole chain outside the user folders and the config could be guaranteed to be "100% what was shipped".

The orchestrator answered that Secure Boot is only the first link. Secure Boot is the firmware feature that refuses to start a bootloader not signed by a key the firmware trusts. It says nothing about the files of the OS. The guarantee needs a chain in which each link vouches for the next:

1. The firmware checks the bootloader's signature.
2. The kernel, the early boot programs and the kernel's options are bundled into one signed file, so none of them can be changed separately.
3. That signed file contains a fingerprint of the whole OS file tree, and the kernel checks every OS file against it as the file is read.
4. The kernel refuses to load code that is not signed, including drivers.

On an ordinary Linux system, writable system folders that survive reboots are a further place where changes can persist. In this design they are rebuilt in memory at each boot, so the only persistent things on the disk are the verified OS, the users' encrypted folders and the shared config.

## Options considered

1. **Best effort:** sign the boot chain where convenient and treat integrity as a goal.
2. **A hard guarantee:** make verification of every link a requirement, test it on every image, and refuse to run a system that fails. Chosen.

## Why

The owner's words: "I want hard guarantees on that." The project already promises that everything belonging to a user lives in that user's folder; this decision is the matching promise about everything else on the disk.

## Costs and accepted consequences

- Every link of the chain has to be built, signed and tested for both architectures, and the build must run tamper tests on every image, for example changing one byte of an OS file and confirming the image refuses to boot.
- Signing keys become critical. Where they are held is open (Q104), and matters all the more because builds run on a hosted service.
- Out-of-tree drivers, Nvidia's in particular ([D13](D013-nvidia-day-one.md)), must be built and signed in our own pipeline.
- Every user enrolls our Secure Boot key at install, as already accepted in [D18](D018-from-source-base.md).
- Convenience features that would let unsigned content into the system are ruled out, and a debug build has to be a separately signed, visibly different image.
- A guarantee of this kind has limits that no software design removes. They are set out, and accepted, in [D103](D103-integrity-guarantee-scope.md).

## Supersedes and superseded by

Supersedes nothing. Its scope is fixed by [D103](D103-integrity-guarantee-scope.md). Refined by [D106](D106-secure-boot-encouraged.md) (Secure Boot not mandatory; the guarantee holds only where it is on), [D107](D107-separate-debug-key.md) (debug builds signed with a key product machines never trust), [D120](D120-tpm-bound-user-folders.md) (user folders bound to the TPM) and [D121](D121-signing-keys.md) (how signing keys start).

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md): the chain link by link, the threat model, the tamper tests, key custody and the open choices.
- [04-state-model.md](../specs/04-state-model.md): what is on the disk outside the OS.
- [07-from-source-base.md](../specs/07-from-source-base.md): what owning the kernel and its signing involves.
