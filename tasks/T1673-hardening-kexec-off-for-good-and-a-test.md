---
id: T1673
title: Hardening: kexec off for good, and a test that devices are held to their own memory
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T13:42Z
parent: T1668
---

## Goal

Two settings that are good for any computer, and that the anti-cheat of large online games also asks for.

- The kernel cannot be replaced by another one while it runs (kexec). Our locked-down kernel refuses it already; one setting says so for good, from the start.
- Devices reach only the memory that is meant for them (IOMMU). On the test PC this is on. No test holds it, so a change could switch it off unseen.

Small. It goes with the next change of the base that is built anyway.

## Done when

- [ ] The setting for kexec is in every image, and a test reads it
- [ ] A test says whether devices are held to their own memory on a computer that can do it
