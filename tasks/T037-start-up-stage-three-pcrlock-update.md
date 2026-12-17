---
id: T037
title: Start-up, stage three: pcrlock, update timer, boot loader update, nsresourced
status: in-progress
owner: start-up agent
area: base
created: 2026-12-17
updated: 2026-12-17T00:48Z
---

## Goal

Stage three of the start-up work (D140) on base/startup-2: pcrlock services and the bootc update timer off, systemd-boot-update checked against the signed loader, systemd-nsresourced no longer started by user lookups, measured over several boots in S1.

## Done when

- [ ] pcrlock services and bootc-fetch-apply-updates.timer off, with reasons in the preset
- [ ] systemd-boot-update: what it would copy established; kept or off with the reason
- [ ] nsresourced trigger confirmed and stopped if safe
- [ ] S1 records NV index count and several boots; CI green on the branch

## Log

- 2026-12-17T00:48Z Pushed a3c7929 to base/startup-2 (pcrlock and bootc timer off, signed-only boot loader update, nsresourced out of userdb); base run 49944737192 started
