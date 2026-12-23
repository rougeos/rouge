---
id: T841
title: Remove systemd-udev-settle from rouge-apple-fwextract boot path (T835 P1)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T13:50Z
---

## Goal

Remove Wants=/After=systemd-udev-settle.service from os/files/variants/apple/systemd/rouge-apple-fwextract.service and replace it with a targeted bounded wait for internal Apple NVMe partition udev properties.

Measured in T835 on bare-metal M1 (7.4.0-rouge-apple rev2): rouge-apple-fwextract.service is the only userspace unit in the entire OS pulling in systemd-udev-settle.service, adding +1.64s to +1.79s directly on every boot critical chain before basic.target.

## Done when

- [ ] Remove systemd-udev-settle.service dependency from rouge-apple-fwextract.service with a bounded wait for internal NVMe partitions
- [ ] Verify clean Wi-Fi/BT/Touch ID extraction and measure ~1.5s boot critical-chain reduction on bare-metal M1
