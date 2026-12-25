---
id: T358
title: initramfs guard: a built-in driver is not a missing one
status: queued
owner: small-faults
area: os
created: 2026-12-21
updated: 2026-12-25T07:15Z
---

## Goal

os/tools/initramfs-check says 'built in' for a required driver that the kernel has built in (read from modules.builtin), instead of 'missing'.

Seen on the Mac variant's first full build (T324): nvme_core is built into that kernel and the guard reported it as missing from the initramfs.

## Done when

- [ ] A required name found in the kernel's modules.builtin is reported as built in and does not fail the guard
- [ ] The tool's self-test covers it

## Log

- 2026-12-25T07:15Z assigned: small-faults
