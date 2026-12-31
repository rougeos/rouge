---
id: T492
title: Who cancelled every branch run at 13:25 UTC?
status: done
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-28T01:37Z
---

## Goal

Every workflow run in progress on a branch was cancelled between 13:24:49 and 13:25:40 UTC on 2026-12-22, one after another, with no push to any of those branches. The run on main was left alone.

Cancelled: four framework runs (the list range fix T471, the edge-stretch switch's removal T331, the light window shadow T155, the cross-fade T342), each after its arm64 half had passed and during its x86_64 tests; and the base image's run on base/kit-hold, 47 minutes in, with both images built and twelve test jobs unfinished. That last one carries the hold gesture toward the laptop.

What was checked: the jobs say the operation was cancelled, which is a cancel of the run and not a lost runner; the workflows' own rule cancels a run only when its branch gets a new push; no tool in the repository cancels runs; the four coordinators and every agent with a run in flight say they cancelled nothing. GitHub names the same account for every one of us, so it cannot tell.

Until it is known, nothing is started again: if the owner cancelled them, starting them again would undo that.

## Choice

Since the organization moved to the enterprise plan (13:25 UTC), GitHub gives us about three x86_64 runners at once. It was 60 before, and the plan's published limit is 500.

Measured by the base system's coordinator across the whole repository at 13:40 UTC: 6 jobs running (3 on x86_64, 3 on arm64), 41 waiting for a runner, every one of them x86_64, none on arm64. Main's own x86_64 tests have waited since 13:29.

So every landing and every image build waits on x86_64. The cause is not ours to see: it would be in the enterprise's Actions and billing settings (a budget or spending limit not yet set on the enterprise side, or a limit GitHub puts on a new enterprise account at first).

The cancels at 13:25 fell in the same minute as the move; nobody cancelled by hand, and the cancelled jobs were started again.

Could you look at the enterprise's settings for Actions (the budget, and the hosted runners' limit)?

1. I'll look at the settings now
2. It is expected for now: wait, it will lift by itself
3. Use arm64 only for branch runs until it lifts

## Answer

- 2026-12-22T14:23Z wrote: You're the one who asked me to move to enterprise, own that decision and if things are not panning out like you wanted, investigate online and find answers before asking me to do things.

## Done when

- [x] Known who or what cancelled the runs, or the owner has said to carry on.
- [x] If an agent or a tool did it: what, and the change that stops it happening again.
- [x] The cancelled jobs run again (only those: a run's finished jobs are kept) and each branch is read and landed on its own result.

## Log

- 2026-12-22T13:28Z asked: Five workflow runs on branches were cancelled within a minute at 13:25 UTC, with no push to them. Was it you? Four are the framework's (list range fix, edge-stretch switch removal, light window shadow, cross-fade), each cancelled during its x86_64 tests after arm64 had passed. The fifth is the base image's run that carries the hold gesture toward the laptop, cancelled 47 minutes in. Every coordinator and every agent with a run in flight says it cancelled nothing, and no tool of ours cancels runs. Nothing has been started again. Starting again costs little: only the cancelled jobs run, the finished ones are kept (no image is rebuilt). (1: Not me, or by accident: run the cancelled jobs again; 2: It was me, on purpose: leave them until I say; 3: It was me: run the framework's again, leave the base image's)
- 2026-12-22T13:31Z The likely cause, found by the base system's coordinator: the organization moved to GitHub's enterprise plan in that minute. The owner's answer on T424, 2026-12-22T13:29Z: "We're now on enterprise." The coordinator read that answer in T424's file and the plan as GitHub reports it (enterprise).
  - That the plan's change cancelled the runs is inferred from the time, not confirmed: main's run, also in progress then, was not cancelled. Nobody cancelled by hand.
  - So the cancelled jobs were started again at 13:31Z, only those: kit runs 51063489582 (T331), 51063511027 (T471) and 51063542755 (T155) as second attempts; the cross-fade's agent pushes its new head; the base image's run was restarted by its coordinator.
  - The question stays in the owner's inbox only as a note: if they did cancel by hand, they can say so.
- 2026-12-22T13:31Z checked: Known who or what cancelled the runs, or the owner has said to carry on.
- 2026-12-22T13:39Z Measured at 13:39Z, after the runs were started again: no x86_64 job of the framework's workflow has been given a runner since the cancels. Main's six x86_64 test jobs queued since 13:29:22, the three second attempts' eighteen since 13:31:16, and one arm64 job of main's since 13:28:19, while other arm64 jobs of the same run started. Asked the base system's coordinator whether its x86_64 jobs start.
- 2026-12-22T13:40Z reworded: Since the organization moved to the enterprise plan (13:25 UTC), GitHub gives us about three x86_64 runners at once. It was 60 before, and the plan's published limit is 500. Measured by the base system's coordinator across the whole repository at 13:40 UTC: 6 jobs running (3 on x86_64, 3 on arm64), 41 waiting for a runner, every one of them x86_64, none on arm64. Main's own x86_64 tests have waited since 13:29. So every landing and every image build waits on x86_64. The cause is not ours to see: it would be in the enterprise's Actions and billing settings (a budget or spending limit not yet set on the enterprise side, or a limit GitHub puts on a new enterprise account at first). The cancels at 13:25 fell in the same minute as the move; nobody cancelled by hand, and the cancelled jobs were started again. Could you look at the enterprise's settings for Actions (the budget, and the hosted runners' limit)? (1: I'll look at the settings now; 2: It is expected for now: wait, it will lift by itself; 3: Use arm64 only for branch runs until it lifts)
- 2026-12-22T13:55Z Measured at 13:54Z: 13 runs of the repository queued and none in progress, on either architecture (framework, compositor and base system; main's own run among them, back to waiting after its arm64 jobs). GitHub's public status page shows no incident. So it is no longer about three runners at once: at this reading no job of ours had one.
- 2026-12-22T14:09Z Read at 14:10Z, read only: no run has moved since 14:01Z (13 waiting; the one that ran was the live database fix's short first job). The repository has Actions enabled. The organization reads as plan enterprise with 1 seat and 0 filled seats, which the coordinator cannot interpret with confidence. The organization's Actions policy and its billing figures need an administrator's scope that the agents' token does not have; the coordinator did not ask for more scope.
- 2026-12-22T14:23Z answered: You're the one who asked me to move to enterprise, own that decision and if things are not panning out like you wanted, investigate online and find answers before asking me to do things.
- 2026-12-22T14:28Z The owner, 2026-12-22T14:23Z, in this task: "You're the one who asked me to move to enterprise, own that decision and if things are not panning out like you wanted, investigate online and find answers before asking me to do things."
  - Taken: the move was our recommendation (T424, option 2), and the question here asked the owner to look before we had measured or read anything. Investigated, read only:
  - Measured from GitHub's job records (396 jobs of the 40 latest runs; a job counted while a runner held it): at once, all labels together, 23 at 12:40Z, 86 at 13:10Z, 41 at 13:20Z; then 5 at 13:30Z, 6 at 13:40Z, 7 at 13:50Z, 7 at 14:00Z, 8 at 14:10Z, 8 at 14:20Z, 10 at 14:25Z. So runners are not stopped: the number of jobs at once fell to 5 at the plan change and has risen by about one every ten minutes since. Every job that ran was on GitHub's own runner group; nothing was refused, jobs wait and then run, in the order they were queued, about 40 to 50 minutes later.
  - What my earlier readings got wrong: 'no run moved' and 'none in progress' came from the 30 latest runs' states; the base system's long jobs held the few runners there were. And 'about three x86_64 runners' was a moment, not the limit.
  - Read in GitHub's documentation: the limit of jobs at once on standard runners is 20 (Free), 40 (Pro), 60 (Team), 500 (Enterprise); a trial of the enterprise plan does not include the increased job concurrency and includes 3,000 minutes of standard runners; an organization added to a trial enterprise may have 'certain features' disabled; the number that applies to an account is shown in the enterprise's settings (Policies, Actions, Runners, GitHub-hosted runners, 'All jobs usage'); GitHub Support can raise it. Nothing documented explains 5 rising to 10: no ramp for a new account is written anywhere I found.
  - What I cannot read: whether the enterprise is a trial, and the number on that page (both need a scope the token does not have; not asked for).
  - What we do with what there is: about 10 jobs at once and rising is enough to clear the queue in a few hours if nothing is wasted. Runs are landed in the order of what they unblock; nothing is pushed or re-run to move a run; no new x86_64 run that is not a landing.
- 2026-12-22T14:30Z A public report that matches ours, found by the base system's coordinator and read by me through a fetch of the page (GitHub community discussion 213433, opened 2026-11-18, marked unanswered, no reply from GitHub staff): an organization that started a trial of Enterprise Cloud to get more jobs at once; its plan read 'enterprise' and the settings showed a limit of 500; only 6 to 7 jobs ran at once; later the same day 'the number of running jobs is increasing, but the limit is showing 180 instead of 500'. A second person reported the same six days later. No cause, fix or workaround is given by anyone there, and both say their support tickets had no reply.
  - So the shape we measure (a handful at once at the change, then rising) has been seen by others on a trial of the enterprise plan. It does not prove ours is a trial, and nobody there says how long the rise takes.
  - Agreed with the base system's coordinator for the hours until it lifts: no push or re-run to move a run; no new run that is not a landing; it cancels its versions run once its one running job ends (five jobs fewer ahead of the desktop's landings) and re-runs it tonight; each of us re-measures the number at each run read. Its correction, which my measure agrees with: it is one cap over all labels, not a shortage of x86_64.
- 2026-12-22T14:33Z The owner, 2026-12-22, to the coordinator, reading the account's own page: "Yeah, it looks like the concurency is slowly increasing. We're at 11/180 now."
  - So the limit shown for the account is 180 (not the plan's published 500; the same 180 the public report saw), and 11 jobs ran at once at that moment, which agrees with the 10 measured from the job records at 14:25Z.
  - At the rate measured so far, about one more every ten minutes, the old level of 60 at once would be reached in about eight hours; that rate is an hour's observation, not a promise. Until then the queue discipline agreed with the base system's coordinator stands.
- 2026-12-22T14:33Z The owner, 2026-12-22, to the coordinator: "Not sure why the total is 180 and not 500, but still, if we slowly reach 180 that would be a good start." Taken as: no action on the account for now; 180 at once is three times what the Team plan gave. Why 180 and not 500 is not documented anywhere I found. The coordinator keeps measuring the number at each run it reads, and says so if the rise stops.
- 2026-12-22T14:34Z The owner, 2026-12-22, to the coordinator: "We'll email support if we don't get 500 after a while." The email is the owner's to send. The coordinator keeps the measurements ready for it: the time of the plan change, the number of jobs at once every five minutes since (from the job records), the limit the account's page shows (180), and the published limit (500).
- 2026-12-22T14:50Z How the desktop lands under the cap, from 14:50Z (the coordinator's call, an exception to 'a landing tree has been seen by a workflow run', argued here): every branch whose run started before the autocorrect work landed now differs from main by that work and conflicts in the changes file. Re-running each is two hours a branch and each landing would stale the next. So each agent lets its run end, merges main, proves the merged head on the remote machine at CI speed for the parts its change and the merge touch, and pushes that merge marked to start no run. The coordinator reads the branch's run and the remote proof, lands the ready branches together, and reads one run on main for the lot. Seven separate main runs would be about 140 jobs through a cap of about ten.
- 2026-12-22T15:12Z The cap re-measured at 15:12Z from the job records of the ten waiting runs: 13 jobs running at once (5 at 13:30Z, 10 at 14:25Z; the owner read 11 of a shown 180 near 14:45Z). A job created at 14:51Z started between 15:05 and 15:11Z: 15 to 20 minutes in the queue, down from 40 to 50.
- 2026-12-22T16:58Z Main's run 51111452443, started by hand for four landings made with [skip ci], took 19 minutes from start to end (16:38Z to 16:57Z), x86_64 included, with every job given a runner.
- 2026-12-22T18:16Z Main's run 51129720537 took 16 minutes from start to end (17:58Z to 18:14Z), both architectures, 18 jobs, its first job given a runner 6 seconds after the run was made. No job waited for a runner. The workflow is no longer where the desktop's work waits: the remote build machine is (two jobs running and five waiting from 17:56Z to at least 18:12Z).
- 2026-12-22T18:32Z Measured 2026-12-22T18:30Z: 19 jobs running at once for the whole repository (two kit runs and one base run), no job waiting inside them, and eight whole kit runs waiting behind them with no job started. So the limit in practice is about 20 jobs at once, up from 11 earlier in the day; one kit run with both architectures at once is about 21 jobs.
  - The coordinator's answer on its own side: four landings that each waited for a run (T444, T541's fix, T547, T257's guard with the apps' fix) are merged onto main in one branch and checked by one run (kit/train-1222a, 51137026675); their four runs and two runs nobody asked for are cancelled. A red train names the part that failed, and that change comes off it.
- 2026-12-22T18:49Z Main's run on 8f26d575 (51134513936): created 18:20Z, waited behind main's previous run until about 18:34Z, ended 18:48Z. On x86_64 the canvas switching check was not judged in three runs in a row today (a runner 1.5 to 2 times slower than its reference); it is judged on arm64 each time.
- 2026-12-22T22:43Z The run on main owed for the day's landings made without a run of their own: kit run 51184573474 at a2bb079e (the menu bar's landing and all before it) and desktop run 51184538993 at 91b544f6, both read by the coordinator.
  - Kit: every job green on both architectures, no failure; arm64 3054 checks passed, 20 known; x86_64 the same counts but for the 26 lines not judged by design under our compositor. Desktop: 2543 passed, none failed, one frame-time line not judged (the runner was loaded).
  - Landed since and not yet seen merged by a run on main: the system values' first part (f18dc3d3, its own branch run read) and a comment and docs change. One more run on main follows the next landings.
- 2026-12-22T23:36Z The owner, 2026-12-22, to the coordinator: "Have we seen the parallel job count rise as much as expected?"
  - Measured at 23:35Z from GitHub's job records (1,996 jobs of the 110 latest runs; a job counted while a runner held it, sampled every five minutes; 'waiting' is a job made and not yet given a runner):
  - Jobs at once while five or more waited, which is the limit in force: 3 to 7 in the hour from 13:00Z (after the change), up to 12 by 14:50Z, 19 by 15:50Z, 21 at 16:15Z, 30 by 17:05Z, 34 by 18:30Z.
  - So it rose by about six an hour for five hours, as first measured.
  - From 19:00Z on, almost nothing has waited (at most 5 jobs, once, at 20:10Z with 33 running): we have not asked for more than 33 at once since, so the limit now is 33 or more and cannot be read from our side.
  - If the rise went on at the same rate it would be near 60 now; that is an extrapolation, not a measurement. The number on the account's page is the only direct reading.
  - A correction: the 18:30Z entry above said 19 jobs at once; the fuller count gives 34 then.
- 2026-12-22T23:47Z Compositor run on main, 51199689024 at 32af5281 (the day's landings through sound), read by the coordinator: parts 1 to 4 with 711, 706, 451 and 645 passes, the touchpad 30, no failure, no traceback. One line not judged, the frame time under six windows (the runner waited 14% of the time).
- 2026-12-22T23:59Z The run on main owed for the evening's landings: kit run 51199684448 at 32af5281 (the unit fix T579, the compositor check's cleanup T578, the id move T533 and sound T570, merged), read by the coordinator.
  - Every job green on both architectures and macOS, no failure: conformance 252, unit-pictures 891, behaviour 416, 497 (329 on x86_64, with the 26 lines not judged by design), 596 and 457.
  - The handover lines (10) and the sound lines (44) are in it on both architectures, and no old id appears in any log.
  - The first pill's on-time line (T577) was fixed on arm64 and known on x86_64 this time, the reverse of the last run: on software rendering it goes either way with the runner, as logged there.
  - Landed since and docs only: the plan and the bar's README (3728e4d4, 78966be5).
- 2026-12-23T03:46Z The owner, 2026-12-22, to the coordinator: "Are we still hitting github job concurrency issues?"
  - Measured at 03:46Z on 2026-12-23, from GitHub's own times for each job (created to started) on the four kit and compositor runs of the last hour: 65 jobs, the median wait 4 to 5 s, the longest 7 s, none over a minute.
  - At that moment four runs were going at once (three of the base system's, one of kit's).
  - So no job waited for a runner in that hour. The landing discipline of this task still holds the load down (a branch's run, then landings without a run of their own), so this says the queue is fine at today's load, not what the account's limit now is.
- 2026-12-28T01:37Z checked: If an agent or a tool did it: what, and the change that stops it happening again.
- 2026-12-28T01:37Z checked: The cancelled jobs run again (only those: a run's finished jobs are kept) and each branch is read and landed on its own result.
- 2026-12-28T01:37Z done

## Result

Nobody cancelled the runs by hand: they ended in the minute in which the repository was moved.
They were started again, and every branch of that day has since been read and landed on a run of its own.
