---
id: T604
title: Apple Silicon user4k + FEAT_LRCPC + FEX support for x86/x86_64 apps on 16 KiB kernel
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:21Z
---

## Goal

Evaluate and enable per-process 4K page size emulation (user4k, #7725) and Rosetta CPU features (FEAT_LRCPC) in our 16 KiB Apple Silicon kernel, paired with FEX userspace integration, so x86 and x86_64 Linux apps and containers run natively without a VM.

Coordinate with os-coordinator on container/Flatpak execution boundaries (D400, spec 36).

## Done when

- [ ] user4k and FEAT_LRCPC kernel config impact measured (security surface, memory overhead, stability) and approved with os-coordinator
- [ ] FEX userspace element packaged cleanly for the Apple Silicon variant
- [ ] Native x86_64 test binary runs cleanly on bare-metal 16 KiB M1 kernel
