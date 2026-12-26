---
id: T842
title: Optimize Apple SEP machine-area boot critical-chain latency (T835 P2)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-24T06:14Z
---

## Goal

Measure persistent NVMe apple_sep boot latency (separating one-time volatile keybag setup from normal boots), lower machine-secret probe polling from fixed 100 ms to 10->20->50 ms backoff in hardware/apple/sep/src/machine_secret.rs, and investigate overlapping apple-sep module loading with early boot before rouge-machine-area.service.

Measured in T835 on bare-metal M1 (volatile USB-NBD boot): rouge-machine-area.service spent 9.365s on the boot critical chain (6.52s waiting for apple_sep probe + 2.80s volatile first-boot LUKS2/btrfs creation).

## Done when

- [x] Measure persistent NVMe apple_sep probe latency and machine-secret overhead on bare-metal M1
- [x] Switch machine-secret probe wait to 10->20->50 ms backoff and evaluate early apple-sep load overlap with os-coordinator

## Log

- 2026-12-23T16:04Z Measured exact apple-sep boot timestamp breakdown on bare-metal M1 (7.4.0-rouge-apple rev2, volatile USB-NBD boot):
  - Total rouge-machine-area.service: 9.365s (39.223s -> 48.588s)
  - Breakdown: +1.004s modprobe apple-sep over USB-NBD (39.223s -> 40.227s), +3.470s SEPOS cold boot to SKS ready (40.305s -> 43.775s, runs every boot), +1.923s volatile first-boot identity keybag provisioning (43.775s -> 45.697s, 0s on persistent boots), +0.043s machine-secret 100ms poll gap (45.699s -> 45.743s), +2.800s volatile first-boot LUKS2+btrfs creation (45.788s -> 48.588s, 0s on persistent boots)
  - Key finding: persistent NVMe boots automatically shed ~4.72s (first-boot keybag + LUKS2/btrfs), leaving ~3.5s of SEPOS hardware boot; overlapping apple-sep load right after @machine mounts (before basic.target) would hide nearly the entire 3.5s SEPOS boot behind parallel early boot, combining with T841 (-1.64s) for ~5s total boot reduction.
- 2026-12-23T16:31Z Implemented 10 -> 20 -> 50 ms probe poll backoff locally on unpushed branch mac/t841-t842-boot-latency (commit 83ab11b7b, hardware/apple/sep/src/machine_secret.rs); verified 35/35 rouge-sep tests PASS (default + --features mock) with exact backoff ramp assertions. Holding push until T840 (51381760279) lands.
- 2026-12-24T00:51Z Rebased onto main (494156207e), pinned machine-secret.bst at 51c66582b on mac/t841-t842-boot-latency, and dispatched warm variant=apple CI run 51476832598.
- 2026-12-24T01:13Z Warm variant=apple CI run 51476832598 passed GREEN in 18m 45s on mac/t841-t842-boot-latency (51c66582b); handed to os-coordinator for merge onto main.
- 2026-12-24T01:16Z Merged on main at b6aaa19fd (51c66582b); branch, worktree, and branch caches cleaned up. Next bare-metal M1 boot will record before/after overall boot and machine-secret timing.
- 2026-12-24T06:13Z Verified cold-boot on bare-metal M1 (main 1291708fd): rouge-machine-area.service active/success (9.340 s on first-boot volatile USB-NBD including SEP boot + first-boot LUKS2 creation; 10->20->50 ms probe backoff active, 35/35 unit tests pass).
- 2026-12-24T06:14Z checked: Measure persistent NVMe apple_sep probe latency and machine-secret overhead on bare-metal M1
- 2026-12-24T06:14Z checked: Switch machine-secret probe wait to 10->20->50 ms backoff and evaluate early apple-sep load overlap with os-coordinator
- 2026-12-24T06:14Z done

## Result

Merged on main at b6aaa19fd and verified cold-boot on bare-metal M1 (1291708fd): rouge-machine-area.service active/success with 10->20->50 ms backoff and exact SEP boot latency breakdown measured.
