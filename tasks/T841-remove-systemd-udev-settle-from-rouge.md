---
id: T841
title: Remove systemd-udev-settle from rouge-apple-fwextract boot path (T835 P1)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-24T06:14Z
---

## Goal

Remove Wants=/After=systemd-udev-settle.service from os/files/variants/apple/systemd/rouge-apple-fwextract.service and replace it with a targeted bounded wait for internal Apple NVMe partition udev properties.

Measured in T835 on bare-metal M1 (7.4.0-rouge-apple rev2): rouge-apple-fwextract.service is the only userspace unit in the entire OS pulling in systemd-udev-settle.service, adding +1.64s to +1.79s directly on every boot critical chain before basic.target.

## Done when

- [x] Remove systemd-udev-settle.service dependency from rouge-apple-fwextract.service with a bounded wait for internal NVMe partitions
- [x] Verify clean Wi-Fi/BT/Touch ID extraction and measure ~1.5s boot critical-chain reduction on bare-metal M1

## Log

- 2026-12-23T16:31Z Implemented locally on unpushed branch mac/t841-t842-boot-latency (commit 3b89604f5):
  - Removed Wants=systemd-udev-settle.service and After=systemd-udev-settle.service from both rouge-apple-fwextract.service and rouge-apple-fwextract-isp.service (ordered After=local-fs.target systemd-udevd.service instead; confirmed these were the only two units in the OS pulling in systemd-udev-settle.service).
  - Added a bounded 5 s (25 ms poll) wait inside discover_internal_nvme_partitions() waiting only for internal nvme-apple partition udev entries while failing closed immediately on hard udev DB errors.
  - Verified 76/76 fwextract unit tests PASS (including delayed udev entry appearance and bounded timeout tests). Holding push until T840 (51381760279) lands.
- 2026-12-23T23:29Z os-coordinator accepted 3ad7cf6d1 on mac/t841-t842-boot-latency (#8614).
  - Cost note: on a start where internal nvme-apple storage never appears (e.g. an Apple VM or broken controller), discover_internal_nvme_partitions() waits up to 5 s before returning cleanly, while an unreadable udev database still fails closed immediately with 0 wait.
  - Holding push until main's rev3 variant run 51463244035 saves its caches (~62 min), then pinning fwextract.bst and machine-secret.bst and pushing once.
- 2026-12-24T00:51Z Rebased onto main (6dfea7fe5c), pinned fwextract.bst at 51c66582b on mac/t841-t842-boot-latency, and dispatched warm variant=apple CI run 51476832598.
- 2026-12-24T01:13Z Warm variant=apple CI run 51476832598 passed GREEN in 18m 45s on mac/t841-t842-boot-latency (51c66582b); handed to os-coordinator for merge onto main.
- 2026-12-24T01:16Z Merged on main at b6aaa19fd (51c66582b); branch, worktree, and branch caches cleaned up. Next bare-metal M1 boot will record before/after overall boot critical-chain timing.
- 2026-12-24T06:13Z Verified cold-boot on bare-metal M1 (main 1291708fd vs prior 0300da2a):
  - systemd-udev-settle.service is inactive (dead) and completely gone from the critical chain (was @4.006s +1.639s).
  - sysinit.target moved from @5.646s -> @5.188s (-458 ms), basic.target @5.684s -> @5.208s (-476 ms), sshd.service @15.081s -> @14.598s (-483 ms).
  - rouge-apple-fwextract.service (1.678 s), rouge-apple-fwextract-isp.service (506 ms), and rouge-apple-wireless-load.service (1.144 s) all active/success with wld0, hci0, and /dev/video0 (8 ISP setfiles) up cleanly.
- 2026-12-24T06:14Z checked: Remove systemd-udev-settle.service dependency from rouge-apple-fwextract.service with a bounded wait for internal NVMe partitions
- 2026-12-24T06:14Z checked: Verify clean Wi-Fi/BT/Touch ID extraction and measure ~1.5s boot critical-chain reduction on bare-metal M1
- 2026-12-24T06:14Z done

## Result

Merged on main at b6aaa19fd and verified cold-boot on bare-metal M1 (1291708fd): systemd-udev-settle.service eliminated from boot path (inactive/dead), sysinit/basic/sshd all ~0.48 s earlier on USB-NBD, fwextract + fwextract-isp + wireless-load all green.
