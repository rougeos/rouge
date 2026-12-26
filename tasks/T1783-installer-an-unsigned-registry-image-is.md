---
id: T1783
title: Installer: an unsigned registry image is refused before the erase
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T20:44Z
parent: T1558
---

## Goal

rouge-install, installing from a registry, refuses an unsigned image before the disk is erased.

Today the image's policy is applied by skopeo's copy, which runs after the erase: the copy needs the target's space.

No skopeo command asks the policy without copying. The image proxy's OpenImage does (bootc pulls through it), which is a small protocol client of its own.

The installation from the stick copies its own system and does not go through this.

## Done when

- [ ] An image the policy refuses leaves the disk untouched, with a unit test.
