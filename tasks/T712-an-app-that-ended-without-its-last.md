---
id: T712
title: An app that ended without its last moment, once in 63 runs
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-28T01:38Z
blocked: A second occurrence. The closing check prints what the app and the framework said, so the next one names its cause. Since 1df86d3c0 an app that is told to end finishes its writes first (T2231), which may be the cause or not: nothing shows it.
---

## Goal

Once in 63 runs, the canvas ended when its window was closed without having run its own closing code: its control socket stayed behind, and it took 506 ms where 40 to 65 are usual.

An app has a bounded last moment when its last window closes (T432): 200 ms. So either the app's thread was busy for longer than that, or the message that it is closing was lost. The first is a slow machine; the second would lose a person's last change.

## Done when

- [x] The check prints what the app and the framework said about the closing, so that the next failure names its cause
- [ ] The cause is named from the code or from a repeat, and fixed if a closing can be lost

## Log

- 2026-12-23T10:11Z started
- 2026-12-23T10:14Z Read: the closing was not lost. The canvas's handler removes its record, then its socket, then writes its line; the failure has the record gone, the socket there and no line. So it had begun, and stopped after its first step for longer than its 200 ms.
  - 506 ms is the bound (200) and the margin (300) after which the closing's own thread ends a process still there: the interface thread was held too, or the exit waited for a thread in the kernel. A file operation that stood still on the runner is the simplest cause; nothing in that log shows it.
  - No way to lose a closing found in the code once the app's thread is connected; it can be late.
  - The print is on kit/t712-closing-lines (the steps with their times, when each file went, what the threads waited in, whether the machine stood still). Not run yet: its job goes in after T630's.
- 2026-12-23T10:17Z The coordinator's word: the canvas removes its socket first and its record last, so that a closing cut off leaves only what the next command cleans up. Head 8e08f750a, main merged in; it goes into the next joint run, which compiles and runs it. Then the task waits for a second occurrence.
- 2026-12-23T11:14Z checked: The check prints what the app and the framework said about the closing, so that the next failure names its cause
- 2026-12-23T11:14Z On main as 3d21dd20 (run 51307499335). The closing check now prints what the app and the framework said, so the next failure names its cause. The canvas's own closing line passes on both processors: 62 and 63 ms.
  - The second item stays open: the one failure in 63 runs has not come back.
- 2026-12-23T12:54Z Nothing at work here: the change is on main (3d21dd205), and the task waits for a second occurrence, whose trace will say more than the first did.
- 2026-12-28T01:38Z blocked: A second occurrence. The closing check prints what the app and the framework said, so the next one names its cause. Since 1df86d3c0 an app that is told to end finishes its writes first (T2231), which may be the cause or not: nothing shows it.
