---
id: T627
title: A second click at another place, right after the first, is lost about once in 300
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
---

## Goal

Found beside T596, on main too: when two clicks at two different places reach an app in one burst (move A, click, move B, click, nothing between them), the second click is lost about once in 300 bursts. Never when the two are 50 ms apart, never the first click; at 2 and at 4 CPUs.

It is not the test tool's pipe: the whole burst is one write, read the same by the old tool and the fixed one.

Two suspects, neither proven. The app's side: the second motion and press reach the app while it still handles the first click, and the press is hit-tested at the old place (the area of T444). Or the tool: its two clicks carry the same millisecond and no frame between them, which a double-click rule could read as one.

It matters if it is ours: a person's quick second click somewhere else must never be dropped.

## Done when

- [x] A lost try caught with the app's input trace: whether the second press reached the app, and where it was hit-tested
- [x] The side named. If ours: fixed, with the burst as a check that passes 3,000 of 3,000. If the tool's: the tool sends what a real device would, and the check's text says so

## Log

- 2026-12-23T06:31Z Plan for the measurement sent to the coordinator (not started: no job until the train with T596 has landed).
  - A third suspect from reading: the check reads too early, and the click is late, not lost. Idle knows only input that has reached the window, and gives up after three passes. Not proven.
  - Each burst is followed through the tool's and the app's Wayland logs, the window's button record and the test bundle's handlers, then the state is read again for 2 s: the first step without the second click names the side.
  - Correction: "never when 50 ms apart" rests on about 600 bursts, too few to say never at 1 in 300. The gap-0 rate is 4 of 1,200.
- 2026-12-23T06:35Z The coordinator's answer to the plan: go, once the train has landed.
  - The 3,000 of 3,000 is a landing proof on the build machine, seen to fail before the fix and to pass after; the shard's 15 tries stay.
  - If the click is late and not lost, the fault is in the check's wait: it must know of input still on its way, never a longer sleep.
  - If the long run ends with no wrong read, that is reported and the work stops there.
  - Waiting for the train; the measurement script is written meanwhile, no job started.
- 2026-12-23T06:53Z started
- 2026-12-23T07:00Z The smoke (run 20261223-065401-8802, main at afacedfb4, 2 CPUs, 80 bursts): 0 wrong of 40 plain, 2 wrong of 40 with the logs on, and both were late, not lost.
  - The bar changed 12 and 38 ms after the check had read it. The tool sent, and the app received, all four button events within 1 ms of the send; the app's handler for the second click ran 88 and 94 ms after it.
  - The check's idle returned at once: the clicks had not been taken in by the window yet, so it had nothing to wait for. Only the 0.1 s sleep after it covered them.
  - This is with the logs on, which slow the app. The long run must show the same for the plain arm before the side is named.
  - Seen beside it: about 60 ms pass between the first click's handler and the second's, in good bursts too. One block with the hold trace is added to see where they go.
- 2026-12-23T07:01Z Waiting: seven jobs are queued on the build machine; the long run starts when the queue is empty. Reading the hold's source and the check's wait meanwhile.
- 2026-12-23T07:37Z Paused behind T511 by the coordinator's order; the long run still starts by itself when the build machine's queue is empty.
- 2026-12-23T16:09Z The long run has started on the build machine: 20261223-160838-7eb0, up to 3,000 bursts, 2 processors, the plain and the logged arm taking turns, on main at afacedfb4.
- 2026-12-23T16:22Z The long run ended (20261223-160838-7eb0, 1,500 bursts, 2 processors): 18 wrong reads, every one late, none lost. No person loses a click.
  - In the plain arm 8 of 1,300; the second control was chosen 7 to 38 ms after the check had looked. In the arms with logs 10 of 200, 8 to 40 ms.
  - The cause is the check's wait: it asks the app whether it is idle right after it has handed the clicks to the input tool, and the app says yes when the clicks have not reached it yet. A fixed 0.1 s then has to cover the whole way.
  - The time between the two clicks' handlers (61 ms in the middle, 52 to 70) is ours and on purpose: the second click waits until the app has answered the first (T444). Its press waits 33 ms and its release 51 ms.
  - Next: the wait is for the answer itself, with a bound, and 3,000 of 3,000 on the build machine.
- 2026-12-23T16:57Z The proof ended (20261223-162340-77d8, the check's own two bursts at 2 processors, in turns with the wait it had).
  - With the new wait 3,000 of 3,000 second clicks landed, the slowest answer after 139 ms. With the old one 3 of 5 runs failed, on the same machine in the same half hour.
  - The mend is 5dc0c8a8d (kit/t627-second-click) and lands with T511's next head, as the coordinator asked. Checks only.
- 2026-12-23T16:57Z checked: A lost try caught with the app's input trace: whether the second press reached the app, and where it was hit-tested
- 2026-12-23T16:57Z checked: The side named. If ours: fixed, with the burst as a check that passes 3,000 of 3,000. If the tool's: the tool sends what a real device would, and the check's text says so
- 2026-12-23T19:33Z In the coordinator's joint tree (3703f545c), kit run 51407557066: back-to-back passes with the new wait, 9 of 9 lines, no second click lost. Lands with that tree.
- 2026-12-23T19:34Z done

## Result

On main in 2e601de39, with the burst as a check; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
