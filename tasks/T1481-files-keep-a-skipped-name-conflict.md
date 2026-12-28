---
id: T1481
title: Files — Keep a skipped name conflict distinct from a canceled transfer
status: done
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:44Z
parent: T797
---

## Goal

A row currently ends with the same canceled result when a person skips an existing name or stops a running copy. A newly opened view cannot tell which happened. Keep the distinction with the queue’s terminal result so every view can read it without recording button presses.

## Done when

- [x] Trace where a single conflict is skipped and where all work is stopped. Preserve the public phase and original cancellation semantics. Make only a deliberate skip of a current conflict carry evidence of Skip. An obsolete choice must have no effect.
- [x] Compare new readers after Skip, a normal Stop, Quit, a changed suggestion, Keep Both and a copy that commits after a Stop request. Check that the other transfers and their rates stay independent. Cover the queue only and keep the separate preview and folder policy untouched.

## Log

- 2026-12-26T17:14Z The redesigned T797 still uses a single label for every canceled outcome. Include the terminal result from T1682 when checking what a new subscriber sees. Keep D529 uncertain results separate.
- 2026-12-26T17:21Z started: Tracing Skip, Stop and Quit from the active conflict through the queue to later subscribers. The candidate stays private and nonvisual.
- 2026-12-26T17:23Z The current queue cancels a stopped conflict and a waiting item through the same path. Stop All and Quit separately clear waiting work and abort running producers. The previous sample resolved Skip by id and the present T797 shows no conflict.
  - Keep Both already checks the exact current conflict object, which changes with each proposal even while the result stays the same. Skip should use that object too. A distinct optional marker on the canceled answer can pass through the existing saved result and T1682 without changing old rows.
- 2026-12-26T17:24Z Added a queue action that consumes an exact conflict and stores isSkipped only with its terminal canceled answer. The normal cancel path is unchanged. A producer cannot identify its own cancellation as a user Skip.
  - Files types and the 43 queue checks pass. The cases include stale proposals, a previous attempt, Finish Then Quit and stopping a conflict.
- 2026-12-26T17:26Z The real queue and mounted reader reopened a generated SQLite fixture with Skip, ordinary cancellation and an unanswered claim still distinct. The other copy stayed at 100 bytes per second before and after Skip and after remounting, using controlled samples.
  - Refusing the conflict write left an uncertain claim. Refusing just the Skip write left the earlier conflict as evidence only. Neither acquired an action or dispatched work on reopening.
- 2026-12-26T17:26Z checked: Trace where a single conflict is skipped and where all work is stopped. Preserve the public phase and original cancellation semantics. Make only a deliberate skip of a current conflict carry evidence of Skip. An obsolete choice must have no effect.
- 2026-12-26T17:27Z The generated file replay preserved eight originals and six existing destinations. Keep Both created a second name. A controlled copy published after Stop and still appeared complete. Reopening the database dispatched nothing.
  - Strict Files types passed. Five transfer suites passed 117 checks with 37 platform skips. Linux native work remains unverified. The private patch on kit/t1481-skip changes only the queue and two test suites.
- 2026-12-26T17:27Z checked: Compare new readers after Skip, a normal Stop, Quit, a changed suggestion, Keep Both and a copy that commits after a Stop request. Check that the other transfers and their rates stay independent. Cover the queue only and keep the separate preview and folder policy untouched.
- 2026-12-26T17:28Z I applied the patch to a clean copy of a3b50701b. Types and 117 targeted cases passed with 37 platform skips. The disk replay preserved the explicit Skip, left a normal Stop unmarked and reported the late 1,000-byte copy as complete.
  - The second transfer stayed at 100 bytes per second across all three readings. Reopening dispatched nothing. A refused answer retained the original conflict and an unconfirmed outcome remained uncertain.
- 2026-12-26T17:28Z blocked: Hold for the T1480 review and integration with the actual transfer controls. The private queue change needs Linux checks before landing.
- 2026-12-28T02:44Z done

## Result

In the private queue trial an explicit Skip stayed distinct from Stop and a late completion. T797 retains the Linux checks and implementation.
