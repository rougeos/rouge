---
id: T649
title: Scroll hold: the list read short of home after the lift, once on a hosted runner
status: done
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T08:54Z
---

## Goal

The check hold.edge.home failed once on a hosted runner (kit run 51261832421, behaviour-2 on arm64, on a branch that changes nothing in scrolling): after two fingers rested on a list pulled past its top and were lifted, the list was read at 10.3 points from home instead of 0. The line before it passed (held at 11.4, still 0.4 s later).

The same check passed in the three runs read before it that night, and in the run of the larger tree that holds the same code.

To find out: whether the list really stopped short of home after the lift (a fault in the spring's restart, which a person would see), or whether the check read it while it was still on its way on a loaded machine (a fault of the check, which must then wait for a signal and not for stillness).

No bound is loosened and no sleep is added as the fix.

## Done when

- [x] The cause named with a measurement: pinned runs at 2 and 4 CPUs that reproduce it or show how often it happens
- [x] The fault fixed where it is, a run read, landed

## Log

- 2026-12-23T06:37Z started
- 2026-12-23T06:37Z Started. What the failed run's own log says (kit run 51261832421, behaviour-2 on arm64): the line before it was printed 31 ms earlier, with the list held at 11.4 points; the check then read 10.3.
  - So the list had moved 1.1 points of its 11.4 when it was read, and the read came within 31 ms of the lift. The check asks the app whether it is idle right after sending the lift. A held stretch is still, so an app that has not yet taken the lift in answers yes.
  - That is a reading of one log, not the cause proved. Next: 80 tries a round, pinned to 2 and to 4 processors, with where the list goes in the 1.5 s after the lift (in the remote job of T479's second round).
- 2026-12-23T06:58Z The cause is named, by a measurement: the check reads before the app has seen the lift. The list does not stop short.
  - 80 tries pinned to 2 processors (remote run 20261223-063732-5aca): one read short of home, at 10.3 points with the list held at 11.4. These are the failed run's own two figures.
  - In that try the app answered 'idle' 0.3 ms after the lift was sent. A stretch that fingers hold is still, so an app that has not taken the lift in yet has nothing under way.
  - The same list was home 267 ms after the lift. In all 80 tries it rested at 0.0 points from home, 1.5 s later.
  - The fix is in the check, on kit/t649-hold-home (0ec1be09): it waits for the list to arrive home, within the unchanged bound, and reads where the list rests if it never does. No bound loosened, no sleep.
  - Still to come: the second round at 2 processors and the two at 4, then the fix's proof in a further job.
- 2026-12-23T07:04Z The pinned rounds are all read (remote run 20261223-063732-5aca, 4 rounds of 80 tries).
  - 2 processors: 1 of 160 tries read the list short of home. 4 processors: none of 160.
  - In all 320 tries the list came home and rested at 0.0 points from it.
  - The fix's proof is queued (20261223-070444-fbbb): the check three times at 2 and at 4 processors, 320 tries of its new wait, and the check with the lift never sent, which must fail.
- 2026-12-23T07:14Z The coordinator, 2026-12-23: the fix waits in the check itself, not in the list. Its workflow run starts once the pinned proof is read.
- 2026-12-23T07:16Z Waiting on the build machine: the fix's proof (20261223-070444-fbbb) has been in the queue since 07:04 UTC, place 2 of 8 at 07:19. The workflow run follows once it is read (the coordinator starts it).
- 2026-12-23T07:34Z The fix's proof is read (remote run 20261223-070444-fbbb, kit/t649-hold-home at 0ec1be09).
  - The hold part three times at 2 processors and three at 4: six checks pass each time.
  - With the lift never sent, hold.edge.home fails (the list stays at 14.6 points), so a list that stops short is still caught.
  - The new wait: none of 320 tries read short of home. Before it, 1 of 320, at 2 processors. That count alone would prove little; the cause does: the app answered idle before it had taken the lift in.
  - The coordinator is asked to start the kit workflow run.
- 2026-12-23T07:34Z checked: The cause named with a measurement: pinned runs at 2 and 4 CPUs that reproduce it or show how often it happens
- 2026-12-23T07:35Z The proof is read: the hold part passed six times pinned to 2 and 4 processors, 320 tries of the new wait with none read short, and a list that does not come home is still caught.
  - It is judged on the hosted machines together with T539's branch, and lands as its own commit.
- 2026-12-23T08:54Z checked: The fault fixed where it is, a run read, landed
- 2026-12-23T08:54Z done

## Result

On main as 29834ee8.

- The scroll hold check waits for the list to be home, instead of for an app that has not seen the lift.
- Run 51283217446 read: no failure on arm64, x86_64 or macOS.
