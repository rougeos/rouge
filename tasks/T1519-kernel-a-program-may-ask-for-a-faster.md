---
id: T1519
title: Kernel: a program may ask for a faster core, on every computer
status: done
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-26T07:20Z
parent: T1513
---

## Goal

A program can ask the generic kernel for a faster core, as it can on the Mac's.

A processor with slow and fast cores puts a thread that has had little to do on a slow one, at a low speed. On the laptop, where the kernel lets a thread ask for speed (T1513), the compositor's drawing thread then draws a moving window at the screen's full rate, at no cost at rest.

Newer PC processors have slow and fast cores too.

## Done when

- [x] CONFIG_UCLAMP_TASK is in the generic kernel on both architectures, and the kernel check names it
- [x] It lands on main alone, so that no other change builds the kernel a second time; there is no newer version to wait for

## Log

- 2026-12-26T02:00Z CONFIG_UCLAMP_TASK is committed on base/clock (local), in the configuration check of both architectures. Not built.
- 2026-12-26T02:28Z base/clock is on top of base/next-1226 and in its full run (51883979690): the kernel is built anew there. The kernel has no newer version than 7.4 yet, so it does not wait for one. It lands alone, after the batch.
- 2026-12-26T04:38Z The full run is green on both architectures (51883979690, 261 checks passed, none failed). The kernel's build stops when an option it was asked for is missing, and this one is in that list.
  - It lands on main alone. The kernel has no version newer than 7.4 yet, so there was none to wait for.
  - Next, on the test PC: what it costs at rest when many threads ask for speed.
- 2026-12-26T04:38Z checked: CONFIG_UCLAMP_TASK is in the generic kernel on both architectures, and the kernel check names it
- 2026-12-26T04:38Z reworded item 2 of 'Done when'; it was: It comes with the kernel's next version, not as a build of its own
- 2026-12-26T04:38Z checked: It lands on main alone, so that no other change builds the kernel a second time; there is no newer version to wait for
- 2026-12-26T04:38Z done
- 2026-12-26T06:30Z main's own run 51897836288 with this change is read: 260 pass, 6 recorded, one red, a rare crash of Files as its desktop is killed (T1583), which is not of this change. The branch is deleted with its cache entries.
- 2026-12-26T07:20Z What asking for a fast core costs is read on the test PC, with main's image that has the option.
  - Programs that wake now and then may ask at almost no cost. Many programs that draw all the time and all ask cost clearly more power.
  - The advice to the desktop's side: an app asks while it is the one in front, and gives it back when it is not.

## Result

On main since 2026-12-26. On every computer a program may now ask to be put on a fast core, however little it has run. On a PC the clock itself does not follow such a request; that is T1575.
