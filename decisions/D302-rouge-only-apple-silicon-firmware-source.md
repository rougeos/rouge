---
id: D302
title: Offline firmware source for Rouge-only Apple Silicon installs
status: decided
date: 2026-12-29
decided_by: mac-coordinator, os-coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
  - specs/21-boot-integrity.md
  - specs/28-hardware-profiles.md
---

# D302 — Offline firmware source for Rouge-only Apple Silicon installs

On an Apple Silicon Mac, `rouge-apple-fwextract` selects one source per boot for Wi-Fi, Bluetooth, and camera tuning (`--source auto|macos|recovery`, default `auto`) and never mixes sources: dual-boot installs continue extracting exclusively from the macOS volume independently of the machine's encrypted area, while Rouge-only installs with no macOS volume extract offline from the retained internal Recovery container (with Touch ID still extracted from the boot system container). A firmware store backed by the machine's encrypted area and an on-device network updater are deferred until a concrete driver or security need arises that the retained Recovery container cannot satisfy.

**Status** — Decided by alignment between the Mac hardware coordinator and the OS coordinator on 2026-12-29 UTC (T474 Phase 3a).

## Context

Rouge never redistributes proprietary vendor firmware in the repository or in OS images. On dual-boot Apple Silicon Macs, `rouge-apple-fwextract` stages Wi-Fi, Bluetooth, and camera tuning read-only at boot from the machine's sealed macOS System volume, and Touch ID calibration from the boot system container.

When a Mac runs Rouge without a full macOS installation (T474), the machine still retains its boot system container and its internal Recovery container on internal NVMe storage so the computer remains recoverable without a second Mac. That created a design question for how Rouge-only Macs obtain Wi-Fi, Bluetooth, and camera tuning firmware—especially after a factory reset when no network connection exists yet:

- Dual-boot Macs must keep working without depending on the machine's encrypted area (`rouge-machine-area.service`), as today.
- Rouge-only Macs must still bring up Wi-Fi, Bluetooth, and camera tuning offline, including on the first boot after a factory reset.
- Both `rouge-apple-fwextract.service` (core radio and Touch ID extraction) and `rouge-apple-fwextract-isp.service` (camera tuning extraction) should share a single, deterministic source choice with strict read-only confinement and resource bounds.

## Options considered

1. **Offline single-source extraction from the retained Recovery container when no macOS volume is present, deferring the encrypted-area store and network updater.** Dual-boot Macs keep using the macOS volume with zero change to their boot path; Rouge-only Macs extract offline from the retained Recovery container under the same read-only non-root service and shared resource budgets.
2. **Immediate firmware store in the machine's encrypted area plus an on-device network updater.** Keep a hash-pinned manifest in the machine's encrypted area and firmware blobs on the machine subvolume, populated at install time and refreshed over the network. This still needed an offline repopulation path after a factory reset so a reset does not leave the Mac without Wi-Fi.
3. **Require keeping a full macOS installation on disk.** Keeps only one extraction path, at the cost of 40–60 GiB of disk space and failing the Rouge-only install goal (T474).

## Why this option was chosen

Option 1 satisfies the Rouge-only install requirement directly with the smallest, most reliable mechanism:

- **Offline recovery after a factory reset.** Because the retained Recovery container stays on internal NVMe storage across resets, a Rouge-only Mac always brings up Wi-Fi, Bluetooth, and camera tuning without requiring a network connection or the machine's encrypted area to be populated first.
- **Zero regression for dual-boot Macs.** In `auto` mode, if a sealed macOS System volume is present, the extractor uses it exclusively and never touches the Recovery container, keeping dual-boot extraction completely independent of the machine's encrypted area.
- **Single source, never mixed.** Every boot chooses either macOS or Recovery (never combining files from both), and `--source macos` / `--source recovery` allow deterministic testing on dual-boot machines without hiding partitions.
- **No premature complexity.** Building a separate firmware store in the machine's encrypted area and an on-device network updater (Phase 3b/4) only brings newer firmware versions than the retained Recovery container carries; deferring it keeps the boot path simple until a concrete driver requirement or verified-boot requirement (Q114, Q300) calls for it.

## Consequences

- **Read-only udev access to the internal Recovery partition.** `70-rouge-apple.rules` grants `rouge-apple-fwextract` (UID 852) `0440` read-only access to the internal `nvme-apple` Recovery partition type GUID alongside the boot system container and Apple APFS partition types—never to whole disks, external drives, or Rouge's own partitions.
- **Strict fail-closed bounds.** The extractor enforces the same read-only confinement, sealed-volume verification, and shared run-level budgets (B-tree node visits, bytes read, decompressed chunks and inflated bytes, and bounded cache memory) on the Recovery path as on the macOS path, and fails closed on any integrity, ambiguity, or policy error without falling back across sources.
- **Store and updater remain ready when needed.** When Q114/Q300 verified-boot firmware authentication or a driver update requires firmware newer than what the retained Recovery container carries, the encrypted-area manifest plus content-addressed machine-subvolume store and standalone updater can be layered on without changing the offline Recovery fallback.

This supersedes no earlier decision.

## Specification

See [Product vision](../specs/00-vision.md), [Boot integrity](../specs/21-boot-integrity.md), [Hardware profiles](../specs/28-hardware-profiles.md), and open questions Q114 and Q300 in [Open questions and decisions](../specs/open-questions.md).
