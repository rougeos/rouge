---
id: T358
title: initramfs guard: a built-in driver is not a missing one
status: done
owner: small-faults
area: os
created: 2026-12-21
updated: 2026-12-25T09:27Z
---

## Goal

os/tools/initramfs-check says 'built in' for a required driver that the kernel has built in (read from modules.builtin), instead of 'missing'.

Seen on the Mac variant's first full build (T324): nvme_core is built into that kernel and the guard reported it as missing from the initramfs.

## Done when

- [x] A required name found in the kernel's modules.builtin is reported as built in and does not fail the guard
- [x] The tool's self-test covers it

## Log

- 2026-12-25T07:15Z assigned: small-faults
- 2026-12-25T07:16Z started
- 2026-12-25T07:17Z Done on the branch base/small-faults (a76d8aaf2): initramfs-check reads the kernel's modules.builtin, prints 'name: built in' and does not fail for it. New self-test (initramfs-check self-test) passes; not run on a real variant image.
- 2026-12-25T07:17Z checked: A required name found in the kernel's modules.builtin is reported as built in and does not fail the guard
- 2026-12-25T07:17Z checked: The tool's self-test covers it
- 2026-12-25T08:13Z The first run is green (51749500917), read by the OS coordinator. It goes to its full run together with the desktop's next version (T1533).
- 2026-12-25T08:15Z Test run 51749500917 passed: initramfs-check and its self-test on both architectures.
- 2026-12-25T09:27Z done

## Result

On main since 2026-12-25 (run 51753638440).
