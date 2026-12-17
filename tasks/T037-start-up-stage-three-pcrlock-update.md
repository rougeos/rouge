---
id: T037
title: Start-up, stage three: pcrlock, update timer, boot loader update, nsresourced
status: in-progress
owner: start-up agent
area: os
created: 2026-12-17
updated: 2026-12-17T02:21Z
---

## Goal

Stage three of the start-up work (D140) on base/startup-2: pcrlock services and the bootc update timer off, systemd-boot-update checked against the signed loader, systemd-nsresourced no longer started by user lookups, measured over several boots in S1.

## Done when

- [x] pcrlock services and bootc-fetch-apply-updates.timer off, with reasons in the preset
- [x] systemd-boot-update: what it would copy established; kept or off with the reason
- [x] nsresourced trigger confirmed and stopped if safe
- [x] S1 records NV index count and several boots; CI green on the branch

## Log

- 2026-12-17T00:48Z Pushed a3c7929 to base/startup-2 (pcrlock and bootc timer off, signed-only boot loader update, nsresourced out of userdb); base run 49944737192 started
- 2026-12-17T02:14Z Base run 49944737192 green on a3c7929: S1 passes; nsresourced inactive after 4 boots; 4 TPM NV indices at each boot; userspace 4.41/4.09/4.09/4.13 s; spec 24 section 12.7 written (c01f2a0)
- 2026-12-17T02:14Z checked: pcrlock services and bootc-fetch-apply-updates.timer off, with reasons in the preset
- 2026-12-17T02:14Z checked: systemd-boot-update: what it would copy established; kept or off with the reason
- 2026-12-17T02:14Z checked: nsresourced trigger confirmed and stopped if safe
- 2026-12-17T02:14Z checked: S1 records NV index count and several boots; CI green on the branch
- 2026-12-17T02:17Z Coordinator: stage three reviewed (preset list, the two drop-ins, the test changes); merge prepared, to be pushed to main when main's current build has finished
- 2026-12-17T02:21Z Merged to main (69b080b) by the coordinator; main's build 49958575191 started
