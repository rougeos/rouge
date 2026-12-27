---
id: T1640
title: Checks: the prototypes part runs into its time limit
status: done
owner: t203-design-round
area: kit
created: 2026-12-26
updated: 2026-12-26T15:26Z
---

## Goal

The part of the behaviour checks that opens the app prototypes is stopped by its own time limit, and what it had not yet checked is then missing.

It took 278 to 299 seconds in every run read on 2026-12-26, and its limit is 300. On main's run of the twenty-sixth build it was stopped on x86_64, and in one hosted job on arm64.

First the limit is raised, so that a run says what it found. Then the part is made shorter or cut in two: it opens some twenty windows one after another, and the notifications and the Control Center on black added about a minute.

## Done when

- [x] The limit leaves room: at least a third more than the longest time read
- [x] The part takes under four minutes, or is two parts, with the same checks
- [x] The table of the parts in kit/docs/ci.md says today's times

## Log

- 2026-12-26T12:35Z checked: The limit leaves room: at least a third more than the longest time read
- 2026-12-26T12:35Z On main in 28044cfaf: the limit is 420 s. In the same commit the desktop checks' warm-up waits up to 90 s for the graphics library, so that a slow first start no longer fails the step after it.
- 2026-12-26T12:36Z assigned: t203-design-round
- 2026-12-26T12:37Z Taken. First the measure: how long each group of checks takes, and how much of it is fixed sleeps, waits, and windows starting. It runs on the build machine at the head of main; the plan goes to the coordinator from its figures.
- 2026-12-26T13:02Z Measured on a hosted runner (gh-51948840367, the build machine had no room): one pass of the part takes 299 s.
  - 229 s of it are fixed sleeps, 6 s waits that end on what they wait for, 5 s the start of all its windows.
  - So joining windows gains nothing; the sleeps after each input and after each settle are where the time is.
  - The plan is with the coordinator. No check is changed before its answer.
- 2026-12-26T13:05Z The coordinator agrees to the plan, with two conditions.
  - An input whose check says that something must not happen keeps its old wait.
  - Beside three quiet rounds, one round with the processors kept busy.
- 2026-12-26T13:09Z The first form is on the branch kit/t1640-prototypes-part, and its rounds run on a hosted runner: the old form once, the new one three times, and each once with every processor busy.
  - An input whose effect the check reads next is followed by a wait for the app itself: a frame asked for after the input is on the screen, the app has answered, nothing moves, and nothing newer was committed.
  - An input after which something must not happen keeps its old wait. So do every recording of frames, the window drags, the blur comparison, the focus-leaving checks and the overlay that goes on its own timer.
  - No check's condition is changed, and all 278 names in the source are still there. What the rounds print is compared name by name.
- 2026-12-26T13:46Z The rounds on a hosted arm64 runner (gh-51952315525, at 3489302b1): the part takes 226 s, from 300 s, with the same 303 names in every round.
  - Quiet, old form: 299.8 s, 298 PASS, 5 UNJUDGED, no FAIL.
  - Quiet, new form, three times: 226.0, 225.8 and 225.5 s, each with 298 PASS, the same 5 UNJUDGED, no FAIL.
  - Every processor busy, old form: 390.9 s, 292 PASS, 10 UNJUDGED, 1 FAIL (app-grid.arrows, read before the key had arrived).
  - Every processor busy, new form: 329.7 s, 292 PASS, 11 UNJUDGED, no FAIL. The one more unjudged is onblack.edge-opens-on-the-standard, a recording with too few frames; its waits were not changed.
  - Under four minutes, but by 14 s only. The plan had estimated 190 s, which was wrong.
  - Still to do: the same rounds on the build machine (running), a trial that the changed checks still catch a fault, the table, one whole kit run.
- 2026-12-26T13:55Z The same rounds on the build machine (20261226-134304-3fe9): 270.8 s with the old form, 190.9 and 191.3 s with the new one.
  - All 303 checks pass in each of the three, with the same names. Nothing is unjudged there, so the 5 the hosted runner cannot judge are judged here, before and after.
  - A trial with eleven faults put into the apps runs on a hosted runner (gh-51956554252): the old and the new form on the same faulty build, to compare what each catches.
- 2026-12-26T13:59Z The fault trial (gh-51956554252): the old and the new form catch the same. With eleven faults in the apps, the same 34 checks fail in both, none in only one of them, and each fault is caught.
  - The faults were in sorting, going back, sending a message, the app grid's Down, the launcher's Down, clearing a group and all notices, the dock, the look switches, the lock screen's arrows and the combined launcher's Page Down.
  - With the dock's fault the desktop's group stops on an error in both forms, so its later checks were not tried (290 names of 303).
- 2026-12-26T13:59Z The document's times are on the branch (5e90b4901), and one whole kit run of it is started by hand on arm64. It usually takes about 21 minutes.
- 2026-12-26T14:20Z The whole kit run of 5e90b4901 passed on arm64 (51957860141). x86_64 did not run on this branch.
  - The part took 224 s, against 299 and 280 s in main's two runs read before. Its 303 names are those of main, with no FAIL and the same 5 UNJUDGED.
  - The shards' parts now add up to 753 to 870 s: 803, 786, 753, 789, 822 and 870 for shards 1 to 6. Shard 6 was 949 s.
  - A correction: the plan said shard 1 was the shortest with 519 s. That count left out one line of its log that names four parts together (322 s). It was 841 s, and the shortest is shard 3. Nothing was moved on that figure.
- 2026-12-26T14:20Z checked: The part takes under four minutes, or is two parts, with the same checks
- 2026-12-26T14:20Z checked: The table of the parts in kit/docs/ci.md says today's times
- 2026-12-26T15:26Z done

## Result

On main in 4d1679ffb: the prototypes' part waits for the app's answer and not for a fixed time, and has room again; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
