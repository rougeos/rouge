---
id: T2776
title: Apps service: its test on arm64, in a virtual machine on a Mac
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:34Z
parent: T2354
---

## Goal

The apps service's own test (F14: what a person's programs may ask, and Software's controller with one install, one update and one removal) runs on x86_64 only, as the accounts tests have no arm64 half. The M1 is arm64, and Software comes to it with image 32. So it runs there once now, and can be run again for image 32.

## Done when

- [x] F14 runs whole in a virtual machine on arm64 with image 31, and its rows are in T2661
- [x] How it is run there is one command, written in os/docs/mac-vm.md, or it is written why it is not worth one

## Log

- 2026-12-30T10:49Z started
- 2026-12-30T10:50Z Added mac-vm test F14 on branch base/f14-arm64: it runs the accounts test's part FP unchanged on the never-started disk under HVF. Making the disk of image 31's arm64 artifact (run 52700542398); main's run 52733309392 has no arm64 image artifact yet.
- 2026-12-30T11:44Z F14 ran whole on arm64 (image 31 artifact of run 52700542398, tests at 302c7af90c, VM on a Mac under HVF): pass, 97 checks, none failed, none left unjudged.
  - The other rows of the Flatpak part passed too (F8 recorded). Two time rows failed, RT-FP and PT-FP: opening a key slot and the machine's start were over the runners' limits on a busy Mac. They are not counted as passed.
  - The guest got no default route from QEMU 11.2 with restrict=on; mac-vm sets one that leads nowhere, as a runner's machine has.
  - One command: os/tools/mac-vm make RUN_ID && os/tools/mac-vm test F14 (branch base/f14-arm64, commit 2d94450737, not landed).
- 2026-12-30T11:44Z checked: F14 runs whole in a virtual machine on arm64 with image 31, and its rows are in T2661
- 2026-12-30T11:44Z Read by the coordinator and taken into image 32's tree. F14 passed on arm64 with image 31's image: 97 checks, install, update and removal by the real service.
  - Two rows with the runners' time limits were red on the Mac: opening a key slot (5 to 13 s, limit 5) and two starts (32 and 86 s, limit 30). The Mac was busy with other work, its fixed computing took 2.4 times as long. Not counted as passed, and not taken for a fault of the product.
- 2026-12-30T14:54Z In image 32, whose full run goes since 14:56Z (52774644614).
- 2026-12-31T04:34Z checked: How it is run there is one command, written in os/docs/mac-vm.md, or it is written why it is not worth one
- 2026-12-31T04:34Z done

## Result

The trial runs with one command, described in os/docs/mac-vm.md: tools/mac-vm test F14.
