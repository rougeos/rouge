---
id: T841
title: Remove systemd-udev-settle from rouge-apple-fwextract boot path (T835 P1)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T16:31Z
---

## Goal

Remove Wants=/After=systemd-udev-settle.service from os/files/variants/apple/systemd/rouge-apple-fwextract.service and replace it with a targeted bounded wait for internal Apple NVMe partition udev properties.

Measured in T835 on bare-metal M1 (7.4.0-rouge-apple rev2): rouge-apple-fwextract.service is the only userspace unit in the entire OS pulling in systemd-udev-settle.service, adding +1.64s to +1.79s directly on every boot critical chain before basic.target.

## Done when

- [ ] Remove systemd-udev-settle.service dependency from rouge-apple-fwextract.service with a bounded wait for internal NVMe partitions
- [ ] Verify clean Wi-Fi/BT/Touch ID extraction and measure ~1.5s boot critical-chain reduction on bare-metal M1

## Log

- 2026-12-23T16:31Z Implemented locally on unpushed branch mac/t841-t842-boot-latency (commit 3b89604f5):
  - Removed Wants=systemd-udev-settle.service and After=systemd-udev-settle.service from both rouge-apple-fwextract.service and rouge-apple-fwextract-isp.service (ordered After=local-fs.target systemd-udevd.service instead; confirmed these were the only two units in the OS pulling in systemd-udev-settle.service).
  - Added a bounded 5 s (25 ms poll) wait inside discover_internal_nvme_partitions() waiting only for internal nvme-apple partition udev entries while failing closed immediately on hard udev DB errors.
  - Verified 76/76 fwextract unit tests PASS (including delayed udev entry appearance and bounded timeout tests). Holding push until T840 (51381760279) lands.
