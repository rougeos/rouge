---
id: T842
title: Optimize Apple SEP machine-area boot critical-chain latency (T835 P2)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T13:50Z
---

## Goal

Measure persistent NVMe apple_sep boot latency (separating one-time volatile keybag setup from normal boots), lower machine-secret probe polling from fixed 100 ms to 10->20->50 ms backoff in hardware/apple/sep/src/machine_secret.rs, and investigate overlapping apple-sep module loading with early boot before rouge-machine-area.service.

Measured in T835 on bare-metal M1 (volatile USB-NBD boot): rouge-machine-area.service spent 9.365s on the boot critical chain (6.52s waiting for apple_sep probe + 2.80s volatile first-boot LUKS2/btrfs creation).

## Done when

- [ ] Measure persistent NVMe apple_sep probe latency and machine-secret overhead on bare-metal M1
- [ ] Switch machine-secret probe wait to 10->20->50 ms backoff and evaluate early apple-sep load overlap with os-coordinator
