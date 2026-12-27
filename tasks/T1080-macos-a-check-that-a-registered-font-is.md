---
id: T1080
title: macOS: a check that a registered font is in memory once
status: done
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-24T03:29Z
---

## Goal

T653 found that on macOS 27 a font registered from bytes took twice its size in memory, and repaired it. No check holds that: the macOS job ran on macOS 15, where the fault cannot show.

The job on macOS 27 (T1034) can hold it. T653's measuring script becomes a check there: an app with a large font beside its own takes about the font's size more, and not twice that.

It lands after the tree that carries T653's repair. The kit coordinator asked for it on 2026-12-23.

## Done when

- [x] On macOS 27 the check is green with the repaired reading of a font and red with the one before, with the same module otherwise
- [x] It runs in the macOS 27 job, decides no run, and its time is written in kit/docs/ci.md

## Log

- 2026-12-23T22:21Z The check is written and tried (run 51451543452), with T653's own trial module, which reads a font either way:
  - macOS 27.0.1: PASS with the repaired reading, 1.00 times the font's size; FAIL with the one before, 2.00 times
  - macOS 15.8.3: PASS both ways, 1.01 and 0.99, so it runs in the macOS 27 job alone
  - 19 to 24 s
  - Ready: kit/t1080-font-memory, on top of kit/t1034-macos-27. It lands after T653's repair: on main as it is it would be red, as it should.
- 2026-12-23T22:21Z checked: On macOS 27 the check is green with the repaired reading of a font and red with the one before, with the same module otherwise
- 2026-12-23T22:21Z Read by the coordinator at 4c739d58a: accepted. It lands with T1034 after the fifth tree, once the workflow file is read by the OS side.
- 2026-12-23T22:45Z main is merged in (T653's repair and T991's check are on it): the Control-Tab check runs on macOS 27 too. A run of both macOS jobs on the merged state is next, once main's own run has made the renderer for the new pin.
- 2026-12-23T23:28Z The OS coordinator said yes to the workflow files of T918, T990, T1034 and T1080. The three branches are joined on today's main: kit/ci-three, e7891e37b.
  - Both macOS jobs on the merged state (51459814691): macOS 15 122 PASS, no FAIL; macOS 27 122 PASS and 2 FAIL, first-size.first.document and .big: the first frame shows the loading state.
  - Starts were 3 to 8 times slower there than in the two runs before the merge. Whether that is the runner or the fifth tree is being measured: both states in turn on the same runners.
- 2026-12-24T01:08Z Waits for the sixth tree (kit/ci-three, e7891e37b, is in it): its first run on `main` is read for this task then. Not on `main` at 01:08Z.
- 2026-12-24T02:10Z Still waits for the sixth tree. Its third run, 51486420154, began at 01:53Z on the head that is to land.
- 2026-12-24T02:26Z On main in 262c41f82.
- 2026-12-24T02:55Z It ran in the macOS 27 job of main's run 51491335384 and passed: 1.0 times the font's size, in 20 s. The job decides no run. The time is in kit/docs/ci.md on kit/t1127-shards.
- 2026-12-24T02:55Z checked: It runs in the macOS 27 job, decides no run, and its time is written in kit/docs/ci.md
- 2026-12-24T03:29Z done

## Result

On macOS 27, a font registered from its file is in memory once: checked in that job, and seen red with the reading from before the repair.
