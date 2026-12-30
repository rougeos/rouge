---
id: T2679
title: Builds: main takes the kernel that the merged branch compiled
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T04:58Z
---

## Goal

When an image changes the kernel, the kernel is compiled twice: in the image's branch, and again on main after the merge. The second time gives the same file, bit for bit, and costs 120 minutes on x86_64 (run 52621950837) and about 50 on ARM. It happened with images 29 and 30, and five times this week.

The framework's native module is handed from the merged branch's run to main already (T1920's way, `os/tools/kit-module`). The kernel should go the same way.

## Done when

- [ ] Main's run after a merge that changes the kernel does not compile it, on both architectures, and its log says which run it came from
- [ ] What main takes is checked as strictly as the native module is, and anything that does not match is built as before
- [ ] Both times are measured, before and after

## Log

- 2026-12-30T01:17Z assigned: kernel-handed
- 2026-12-30T01:23Z started
- 2026-12-30T01:23Z On base/kernel-handed: a branch that compiles the kernel uploads it and main takes it under the same checks as the framework's native module. Tool self-test and source checks pass; no base run yet.
- 2026-12-30T01:23Z Read whole and accepted for image 32, after the cache names (T321). Main takes a kernel only from a run of a commit it holds, with the same workflow, tools and inputs; else it compiles as before.
  - Not yet seen working on GitHub: the first real kernel change after it lands shows that.
  - To be looked at again before real signing keys are made: this kernel is what gets signed.
  - A take from one branch to another is not built now.
- 2026-12-30T01:24Z Lead coordinator agrees (2026-12-30), with two conditions: a kernel compiled by a branch's run is signed with development keys only, enforced by the workflow itself; and the exact match and the daily recompile stay. The first is being added.
- 2026-12-30T01:36Z Added: a kernel is taken only where the workflow signs with test keys, and sealing with other keys accepts only a kernel compiled by a run of main. Self-tests pass; no base run yet.
- 2026-12-30T01:38Z Read and accepted for image 32: signing with anything but test keys refuses a kernel that is not marked as compiled by a run of main itself. The mark travels with the cache entry and into the sealing tools. Not yet seen on GitHub.
- 2026-12-30T03:18Z Built and accepted. It goes into image 32, after the change to the caches' names (T321), whose trial run is still going.
- 2026-12-30T04:58Z assigned: os-coordinator
- 2026-12-30T04:58Z Finished as far as it goes now. Nobody works on it; it waits for the image after the M1 laptop's needs (specs/os-plan.md).
- 2026-12-30T04:58Z Correction: it goes into image 32 after all. It makes main's run after each merge shorter, and that wait is what holds up everything now.
