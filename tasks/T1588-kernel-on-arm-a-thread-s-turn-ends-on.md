---
id: T1588
title: Kernel: on ARM, a thread's turn ends on time
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T14:20Z
parent: T274
---

## Goal

On ARM our kernel ends a thread's turn only at its clock tick, which comes four times as rarely as on our PCs. On x86_64 the turn ends exactly when it is over.

So on a Mac the thread that draws still waits too long when every processor is busy, even with the short turn it asks for (D419).

Tried on the laptop with the kernel's own switch, off, on and off again: with it, the target is met under every load; without it, it is not. At rest it takes no more power.

## Done when

- [x] Both ARM kernels end a turn on time, and are started with full preemption; the PC's kernel is not touched
- [x] What it costs other work is read on the laptop
- [x] Read on the laptop with an image from main: the target is met with no switch set by hand

## Log

- 2026-12-26T07:56Z started
- 2026-12-26T07:56Z Built on `base/turns-arm` (760ad889c), for both ARM kernels at once: one step in the kernel's recipe changes the default, for aarch64 only, and stops the build if Linux has moved or repaired it.
  - The PC's kernel keeps its cache key, so it is not built again.
  - `preempt=full` goes to both architectures, and the start of the ARM disk now checks that the kernel took it. The check refuses main's last start, as it should.
  - Running: the full run 51918406849, and the Mac variant's build 51918422029.
  - Waiting: what it costs other work, read on the laptop with the script the PC's setting was read with.
- 2026-12-26T08:04Z checked: What it costs other work is read on the laptop
- 2026-12-26T08:04Z What it costs other work is read on the laptop, off and on by turns, four rounds: computing, many tiny programs, programs that wake each other, fresh memory. None became measurably slower, and the power under load is the same within the readings.
  - The target was read there under two of the three loads. Large writes are left for a laptop with the disk in it, since this one had its disk over the network.
  - The decision (D419) and spec 34 have their ARM part, ready for the merge.
- 2026-12-26T09:28Z checked: Both ARM kernels end a turn on time, and are started with full preemption; the PC's kernel is not touched
- 2026-12-26T09:28Z Merged into main. The full run 51918406849 is green on both architectures (261 pass, 6 recorded, none failed), and the ARM kernel's build log shows the changed default and the two checks behind it.
  - The Mac variant's own run (51918422029) is still building; it uses the same step of the recipe.
  - Left: the laptop read again with an image from main, which has the Mac's wake rules too.
- 2026-12-26T09:58Z The Mac variant's own run 51918422029 is green too: its kernel has the changed default, and its command line has preempt=full. The branch is deleted.
  - One run of the variant from main is going (51930303631); its image is the one to read on the laptop.
- 2026-12-26T11:35Z Main's own run with the new ARM kernel (51928339406) is green on both architectures. What is left is the laptop, read again with an image from main; that image is being built (51930303631).
- 2026-12-26T14:18Z Item 3 is done: the Mac's coordinator read it on the laptop with an unchanged image from main (ac609ba48, run 51930303631), nothing set by hand. The drawing thread waits less than the target of 0.5 ms at the 99th percentile when idle, with every processor busy and during a build. The memory load could not be judged there, since that start has no disk of its own.
- 2026-12-26T14:20Z checked: Read on the laptop with an image from main: the target is met with no switch set by hand
- 2026-12-26T14:20Z done

## Result

On main. The ARM kernels end a turn on time and start with full preemption, so the desktop's drawing thread waits less than half a millisecond in 99 of 100 frames on the laptop too, with nothing set by hand.
