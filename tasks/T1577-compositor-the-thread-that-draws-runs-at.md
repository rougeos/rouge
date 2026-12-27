---
id: T1577
title: Compositor: the thread that draws runs at once when it wakes
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T04:14Z
parent: T1566
---

## Goal

On a busy computer, a thread that wakes can wait for the kernel's next tick before it runs. For the desktop's drawing thread that is a part of a refresh lost before any work is done.

The OS coordinator found (T274) that two ordinary settings end the wait together: a kernel that runs a woken thread at once, which comes with the image, and a short time slice, which the thread asks for itself. Either one alone does not.

This task is the second. It needs no privilege and no real-time priority, and it takes the place of the real-time thread that was planned.

A slice is not a larger share: the thread gets as much of the processor as before, in shorter turns.

## Done when

- [x] At its start the thread that draws asks for a time slice of 0.3 ms, in a request of its own, so that a kernel which refuses the request for a fast core still takes this one
- [x] Its nice value stays as it was, and no other thread and no program started from the compositor has the slice: checked on a kernel that takes it, red with each fault
- [x] It is on main, and the OS coordinator has the commit

## Log

- 2026-12-26T02:31Z Built and checked on a hosted arm64 runner (job 51883678442, branch kit/t1577-short-turns at 5113209d1): clippy, 368 unit tests, and the step on both painters.
  - The kernel gives the thread that draws turns of 0.3 ms. The compositor's other threads and the program it started keep the kernel's 2.1 ms, and the nice value is as it was.
  - Three planted faults are red: the old parameters kept, what it starts inheriting, and another nice value.
  - It is a request of its own: a kernel without the option for a fast core refuses that whole call, and the slice would be lost with it.
  - It waits for the next build. What it brings is measured with an image whose kernel runs a woken thread at once, which is the OS coordinator's part.
- 2026-12-26T02:31Z checked: At its start the thread that draws asks for a time slice of 0.3 ms, in a request of its own, so that a kernel which refuses the request for a fast core still takes this one
- 2026-12-26T02:31Z checked: Its nice value stays as it was, and no other thread and no program started from the compositor has the slice: checked on a kernel that takes it, red with each fault
- 2026-12-26T04:14Z checked: It is on main, and the OS coordinator has the commit
- 2026-12-26T04:14Z done

## Result

On main in 1cfbd8b2f: the thread that draws asks the kernel for turns of 0.3 ms, so that it runs at once when it wakes on a busy computer; kit run 51890867453 and desktop run 51890870472, read job by job.
- The gain needs a kernel that runs a woken thread at once, which the image has on x86_64 (T274).
- No other thread, and nothing the compositor starts, has the short turns.
