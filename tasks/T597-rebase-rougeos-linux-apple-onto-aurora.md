---
id: T597
title: Rebase rougeos/linux-apple onto Aurora Beta head (batched with T470 and T595)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:21Z
---

## Goal

Rebase rougeos/linux-apple from dist-7.4.0-aurora3 onto the Aurora Beta kernel head (+375 upstream commits) in a single batched kernel revision alongside T470 and T595.

Pulls in the scaled hardware cursor fix (#7561), SEP serialization and digest retries (#7547), opt-in built-in Display P3 (#7611), M1 PMP sleep fallback (#7674), hibernate restore (#7708), brcmfmac AWDL/D3/flowring/SSID fixes (#7644, #7483, #7622, #7624), USB-C PD retries (#7527, #7450), DART scanout fix (#7626), GPU render performance (#7594), M5 SPI fix (#7692), and evaluates user4k (#7725) / FEAT_LRCPC config options.

Batched with T470 (drop CAP_SYS_ADMIN from rouge-apple-biometrics) and T595 (read-only numeric UID speaker-lock gate covering both v1 and v2 interfaces) so one cold variant CI kernel build pays for all three.

## Done when

- [ ] rougeos/linux-apple rebased onto Aurora Beta head with T470 and T595 commits on top, tagged and checked for the public-repo hardware-notes rule before push
- [ ] os/elements/variants/apple/kernel.bst updated to the new pinned commit and passes local kernel-check and variant=apple CI build
- [ ] Bare-metal M1 boot verified: SEP derive/clear, scaled cursor at 1.75, sleep/wake, Wi-Fi/BT, Touch ID without CAP_SYS_ADMIN, and speaker-lock UID gate
