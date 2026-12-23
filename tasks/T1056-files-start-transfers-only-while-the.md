---
id: T1056
title: Files — Start transfers only while the session can accept work
status: in-progress
owner: Files transfers agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:27Z
blocked: Waiting for Kit T1055 implementation and Apps review before the joint Linux checks.
parent: T856
---

## Goal

T1053 found a first copy or move could start in the interval after a controlled host accepted Quit and before the worker received closing. T1055 covers a public answer at the point the first transfer is announced.

Keep one queue for Files. Register the work with the host before a producer starts. Respect an explicit refusal without dispatching a partial batch. A failure while updating a summary must never hide the result of an operation that has already committed.

## Done when

- [ ] With the public Kit answer, test the first job, a group, a retry and a conflict. If Quit already won, dispatch none of the new work. Preserve completed jobs and avoid stale summaries or hidden pending work.
- [ ] Verify browser closure, a later Quit request, Cancel, Finish, Stop, a committed operation and a late answer. Include jobs arriving while a question is open. Keep filenames out of the public summary.
- [ ] Check the app and Kit together on both Linux targets. Distinguish controlled queue checks from the installed window and Quit interaction in T856.

## Log

- 2026-12-23T21:21Z Kit confirmed that the first work announcement needs an answer. Later summary changes must leave admitted jobs running. Exercise a second request, cancellation, clearing the last job and a new first job while the old answer is late.
- 2026-12-23T21:21Z blocked: Waiting for the public interface in Kit T1055. The controlled queue comparison can proceed independently after the T1043 writer update.
- 2026-12-23T21:22Z started
- 2026-12-23T21:23Z unblocked: The queue comparison with a controlled host is under way. Keep the actual connection to Kit pending T1055.
- 2026-12-23T21:24Z The T1053 queue stages the full selection synchronously and dispatches after a void notification. Retry enters the same scheduler. A conflict still counts as unfinished. Comparing those paths in scratch with a controlled first answer and generated requests.
- 2026-12-23T21:24Z Agreed to Kit T1055 at f9b41cfbb. setUnfinishedWork returns a synchronous boolean. Every start asks, even with the same summary. A false prevents dispatch. Clearing with undefined always succeeds. Try this shape against the controlled queue.
- 2026-12-23T21:25Z Linux arm64, 27 existing queue tests passed before and after the scratch guard. In a three-job batch the existing scheduler immediately started two despite a controlled refusal. One pending token held all dispatch until acceptance, including a second group. Cancellation, a fresh identical summary and a delayed old answer started only the new job on its own answer.
- 2026-12-23T21:26Z Kit proposal f9b41cfbb answers synchronously. The smaller comparison refused singles and groups with zero starts. Retry and Keep Both each asked again, even with an identical summary. A refusal after a commit kept both late successes and canceled the waiting item.
  - All 27 prior queue tests passed in each variant. The existing first-notification exception test still permits dispatch. Separate this from an update exception when integrating. No public Kit implementation, window or real transfer was exercised.
- 2026-12-23T21:26Z blocked: Waiting for Kit T1055 implementation and Apps review before the joint Linux checks.
- 2026-12-23T21:27Z started
