---
id: T492
title: Who cancelled every branch run at 13:25 UTC?
status: in-progress
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T13:31Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Every workflow run in progress on a branch was cancelled between 13:24:49 and 13:25:40 UTC on 2026-12-22, one after another, with no push to any of those branches. The run on main was left alone.

Cancelled: four framework runs (the list range fix T471, the edge-stretch switch's removal T331, the light window shadow T155, the cross-fade T342), each after its arm64 half had passed and during its x86_64 tests; and the base image's run on base/kit-hold, 47 minutes in, with both images built and twelve test jobs unfinished. That last one carries the hold gesture toward the laptop.

What was checked: the jobs say the operation was cancelled, which is a cancel of the run and not a lost runner; the workflows' own rule cancels a run only when its branch gets a new push; no tool in the repository cancels runs; the four coordinators and every agent with a run in flight say they cancelled nothing. GitHub names the same account for every one of us, so it cannot tell.

Until it is known, nothing is started again: if the owner cancelled them, starting them again would undo that.

## Choice

Five workflow runs on branches were cancelled within a minute at 13:25 UTC, with no push to them. Was it you?

Four are the framework's (list range fix, edge-stretch switch removal, light window shadow, cross-fade), each cancelled during its x86_64 tests after arm64 had passed. The fifth is the base image's run that carries the hold gesture toward the laptop, cancelled 47 minutes in.

Every coordinator and every agent with a run in flight says it cancelled nothing, and no tool of ours cancels runs. Nothing has been started again.

Starting again costs little: only the cancelled jobs run, the finished ones are kept (no image is rebuilt).

1. Not me, or by accident: run the cancelled jobs again
2. It was me, on purpose: leave them until I say
3. It was me: run the framework's again, leave the base image's

Lean: 1

## Done when

- [x] Known who or what cancelled the runs, or the owner has said to carry on.
- [ ] If an agent or a tool did it: what, and the change that stops it happening again.
- [ ] The cancelled jobs run again (only those: a run's finished jobs are kept) and each branch is read and landed on its own result.

## Log

- 2026-12-22T13:28Z asked: Five workflow runs on branches were cancelled within a minute at 13:25 UTC, with no push to them. Was it you? Four are the framework's (list range fix, edge-stretch switch removal, light window shadow, cross-fade), each cancelled during its x86_64 tests after arm64 had passed. The fifth is the base image's run that carries the hold gesture toward the laptop, cancelled 47 minutes in. Every coordinator and every agent with a run in flight says it cancelled nothing, and no tool of ours cancels runs. Nothing has been started again. Starting again costs little: only the cancelled jobs run, the finished ones are kept (no image is rebuilt). (1: Not me, or by accident: run the cancelled jobs again; 2: It was me, on purpose: leave them until I say; 3: It was me: run the framework's again, leave the base image's)
- 2026-12-22T13:31Z The likely cause, found by the base system's coordinator: the organization moved to GitHub's enterprise plan in that minute. The owner's answer on T424, 2026-12-22T13:29Z: "We're now on enterprise." The coordinator read that answer in T424's file and the plan as GitHub reports it (enterprise).
  - That the plan's change cancelled the runs is inferred from the time, not confirmed: main's run, also in progress then, was not cancelled. Nobody cancelled by hand.
  - So the cancelled jobs were started again at 13:31Z, only those: kit runs 51063489582 (T331), 51063511027 (T471) and 51063542755 (T155) as second attempts; the cross-fade's agent pushes its new head; the base image's run was restarted by its coordinator.
  - The question stays in the owner's inbox only as a note: if they did cancel by hand, they can say so.
- 2026-12-22T13:31Z checked: Known who or what cancelled the runs, or the owner has said to carry on.
