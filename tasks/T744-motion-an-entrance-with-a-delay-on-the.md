---
id: T744
title: Motion: an entrance with a delay, on the renderer's clock
status: done
owner: t291-motion-round
area: kit
created: 2026-12-23
updated: 2026-12-23T14:26Z
---

## Goal

An entrance can start a set time after its element appears, on the renderer's own clock.

Asked by the notification column (T203). The owner, 2026-12-23: "Let's move the delay to 40ms.", and later that day, on the motion: "Yes, let's use the standard motion." So the column's content fades in 40 ms after its edge starts, with the standard motion (D229).

Today the delay is a timer in the app. The timer, the commit and the first frame add about 55 ms, so 40 ms asked is about 97 ms seen (measured, two openings).

The renderer has such a delay on its own clock. The framework does not pass it on: no field in the core, no call in the backend, and `delay-*` is a build error in both style resolvers.

## Done when

- [x] The interface is settled with the coordinator in a few lines: how a delay is written on an entrance (and whether on an exit), beside the standard motions, and what Reduce Motion does with it
- [x] Built in the core, the backend and both style resolvers; the fade's first frame comes within one frame of the 40 ms set, in a check that fails with a timer
- [x] The notification column uses it in place of its timer, and its agent has measured it again

## Log

- 2026-12-23T11:03Z started
- 2026-12-23T11:04Z Read how the renderer delays an entrance, and sent the interface to the coordinator for a yes. No code yet.
  - A class in milliseconds, `enter-delay-40`, beside the element's motion and its `enter-*` effect; `delay-*` stays a build error.
  - No delay on an exit for now: nothing found that needs one.
  - Reduce Motion keeps the delay, and the entrance becomes the short fade.
  - From the renderer's source, not yet run: an element waiting for its entrance can take the focus, so the column's fade need not start from 1%.
  - To test before the column moves over: reopening it while it closes.
  - Branch `kit/t744-entrance-delay`, from main at 7c1f45474, not pushed.
- 2026-12-23T11:04Z Waiting on the coordinator's yes to the interface (message #5057) before writing code.
- 2026-12-23T11:10Z The coordinator said yes to the interface as written (#5081, 11:10Z), and to one compile on the Mac. Two cases are added to the check: an element removed during its delay is never drawn, and one that takes the focus while it waits keeps it. Writing the code now.
- 2026-12-23T11:15Z The delay is written: the core, the backend and both style resolvers, with a new conformance group, `enter-delay`.
  - The TypeScript resolver's 28 tests pass and the types are clean.
  - The approved compile on the Mac has started; it waits its turn if another build holds the lock.
- 2026-12-23T11:17Z Found while reading the renderer: a scroll area's entrance is played by the wrapper that holds its scroll bar, and the wrapper did not take the delay. The backend now gives it to the wrapper too, and the check has a case for it.
  - The pages are written: motion, protocol, backend, and the note for app authors.
  - The Mac compile is running; the last one took about 8 minutes. Next: the new check, off-screen on the Mac.
- 2026-12-23T11:31Z The entrance's delay is ready for its hosted run: branch kit/t744-entrance-delay, head 02a02aa6d, pushed.
  - Off-screen on the Mac, three runs of three pass. The fade starts 39.3, 40.0 and 40.1 ms after the edge for 40 asked, with the app busy for 120 ms; the same content put there by a timer starts at 114 to 115 ms, and the check refuses it.
  - An element removed while it waits is never drawn, and one that takes the focus while it waits keeps it.
  - Brought back while it leaves, an element turns around from where it is drawn, with no jump.
  - Not run yet: the Rust unit tests, the comparison of the two style resolvers, and the check in a real window.
  - Found, not part of this change: a scroll area's entrance plays at 0.30 s whatever its motion class says. Asked the coordinator where to fix it.
- 2026-12-23T11:31Z checked: The interface is settled with the coordinator in a few lines: how a delay is written on an entrance (and whether on an exit), beside the standard motions, and what Reduce Motion does with it
- 2026-12-23T11:45Z The hosted run is under way (run 51321922139). The builds, the debug check and macOS passed; the tests on arm64 are running.
- 2026-12-23T12:04Z The hosted run on 02a02aa6d (51321922139) passed: debug check, macOS, build, conformance, unit and pictures, the four behaviour jobs and the compositor, on arm64. The x86_64 build was still going at 12:01Z and does not decide the run. Ready for the coordinator to read and land.
- 2026-12-23T12:04Z checked: Built in the core, the backend and both style resolvers; the fade's first frame comes within one frame of the 40 ms set, in a check that fails with a timer
- 2026-12-23T12:04Z Item 2 ticked on the hosted conformance job. Measured on Linux in the joint run (51322932182), which carries the same code: the fade starts 38.1 ms after the element appears for 40 asked; the same content put there by the app's own 40 ms timer starts at 114.2 ms, so the check fails with a timer.
- 2026-12-23T12:23Z On main as d8d15cb4c (the coordinator, 12:23Z). Told the notification column's agent, with how it is written; item 3 waits for their measurement.
- 2026-12-23T12:27Z The notification column is on the delay, on its own branch (its agent, 12:27Z): both timers are gone, with no workaround. Item 3 waits for its measurement, in line on the build machine.
- 2026-12-23T13:11Z checked: The notification column uses it in place of its timer, and its agent has measured it again
- 2026-12-23T13:11Z The notification column measured on the delay by its own agent (13:11Z), two openings and two closings, on the build machine. Item 3 ticked; all three are.
  - From the edge's first frame to the content's: 36 and 38 ms for 40 asked. With the timer it was 91 and 115 ms.
  - From the press to the edge's first moved frame, opening: 115 and 110 ms, against 104 and 111. Two samples each, so the difference is within their spread.
  - Not measured on the column: reopening it partway through closing. That rests on this task's own measurement, and the column's agent reads it at their next merge.
  - The column's change is on its own branch, not on main yet. Ready for the coordinator to close.
- 2026-12-23T13:14Z The notification column, measured with it on the Linux build machine: its content starts 36 and 38 ms after its edge, for 40 asked; 91 and 115 ms with the timer it replaces.
- 2026-12-23T13:14Z done
- 2026-12-23T14:26Z The case left open is measured, by T203 on the notification column (c24093ad9): reopened partway through closing, the content goes back from where it was drawn, with no jump, and the 40 ms are not waited again.
  - The delay as T203 reads it from drawn frames: 31 and 32 ms in one run, 36 and 38 in another, for 40 asked. It is within a frame, and early in all four. Not looked into: whether that is the frames they are read from or the delay itself.

## Result

An entrance can wait a chosen time without a timer in the app (enter-delay-40), on main as d8d15cb4c.

On the notification column the content starts 36 and 38 ms after the edge, for the 40 ms the owner asked for. The column takes it with its own landing (T203).
