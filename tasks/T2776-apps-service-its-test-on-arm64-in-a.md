---
id: T2776
title: Apps service: its test on arm64, in a virtual machine on a Mac
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T10:50Z
parent: T2354
---

## Goal

The apps service's own test (F14: what a person's programs may ask, and Software's controller with one install, one update and one removal) runs on x86_64 only, as the accounts tests have no arm64 half. The M1 is arm64, and Software comes to it with image 32. So it runs there once now, and can be run again for image 32.

## Done when

- [ ] F14 runs whole in a virtual machine on arm64 with image 31, and its rows are in T2661
- [ ] How it is run there is one command, written in os/docs/mac-vm.md, or it is written why it is not worth one

## Log

- 2026-12-30T10:49Z started
- 2026-12-30T10:50Z Added mac-vm test F14 on branch base/f14-arm64: it runs the accounts test's part FP unchanged on the never-started disk under HVF. Making the disk of image 31's arm64 artifact (run 52700542398); main's run 52733309392 has no arm64 image artifact yet.
