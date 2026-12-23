---
id: T1056
title: Files — Start transfers only while the session can accept work
status: done
owner: Files transfers agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T856
---

## Goal

T1053 found a first copy or move could start in the interval after a controlled host accepted Quit and before the worker received closing. T1055 covers a public answer at the point the first transfer is announced.

Keep one queue for Files. Register the work with the host before a producer starts. Respect an explicit refusal without dispatching a partial batch. A failure while updating a summary must never hide the result of an operation that has already committed.

## Done when

- [x] With the public Kit answer, test the first job, a group, a retry and a conflict. If Quit already won, dispatch none of the new work. Preserve completed jobs and avoid stale summaries or hidden pending work.
- [x] Verify browser closure, a later Quit request, Cancel, Finish, Stop, a committed operation and a late answer. Include jobs arriving while a question is open. Keep filenames out of the public summary.
- [x] Check the app and Kit together on both Linux targets. Distinguish controlled queue checks from the installed window and Quit interaction in T856.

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
- 2026-12-23T21:27Z unblocked: Kit fc1197de3 is available for the controlled joint check.
- 2026-12-23T21:28Z Kit fc1197de3 requires an answer per producer, even at an unchanged count. The queue now checks inside its drain loop and suppresses reentrant starts. Testing a failed new announcement separately from an update or clear failure.
- 2026-12-23T21:30Z Focused Linux arm64 check passed 53 queue, progress and reader tests plus Files types. Kit fc1197de3 TypeScript over controlled transport handled 7 starts and 3 Quits. No names appeared in announcements.
  - A first refusal dispatched none. A later refusal preserved existing IDs and late commits. A thrown start failed waiting rows for manual retry. A lost clear retries once. An ongoing outage may retain old host text, but a retained Quit callback can still end the empty queue.
  - The last browser was modeled by dropping the subscription and checking the queue visibility predicate. Installed behavior remains with T856. The two-file patch is ready for Apps review.
- 2026-12-23T21:30Z checked: With the public Kit answer, test the first job, a group, a retry and a conflict. If Quit already won, dispatch none of the new work. Preserve completed jobs and avoid stale summaries or hidden pending work.
- 2026-12-23T21:30Z checked: Verify browser closure, a later Quit request, Cancel, Finish, Stop, a committed operation and a late answer. Include jobs arriving while a question is open. Keep filenames out of the public summary.
- 2026-12-23T21:30Z blocked: Waiting for Apps review and the combined Kit checks on both Linux targets.
- 2026-12-23T21:31Z started
- 2026-12-23T21:31Z unblocked: Apps approved the reviewed two-file patch for a signed local commit.
- 2026-12-23T21:31Z Signed local commit 2d0b6dd76 on parent 18a04cf11. Verified the SSH signature against the configured signing key, exact approved two-file diff and clean worktree. No push.
- 2026-12-23T21:31Z blocked: Waiting for the combined checks on Linux arm64 and x86_64 and landing.
- 2026-12-23T21:31Z Reviewed the signed diff at 2d0b6dd76 on 18a04cf11. Repeated the 53 focused tests and Files types on Linux arm64. Kit’s public code at fc1197de3 with a controlled transport handled seven starts and three Quits. Sent to Kit to check together with T1055.
- 2026-12-23T21:33Z Kit accepted 2d0b6dd76 for the combined branch after T1055. The actual host connection and the Quit prompt are still separate in T856.
- 2026-12-23T21:35Z started: Independent replay of the delayed identity check against the signed queue and public Kit API. Using real generated copy and move operations with controlled Quit decisions.
- 2026-12-23T21:35Z unblocked: Replaying delayed source identity with generated files while Kit prepares the combined run.
- 2026-12-23T21:35Z The replay copy pins Files at 2d0b6dd76 and overlays only Kit’s public unfinishedWork.ts at fc1197de3. Startup still constructs the queue without a host. Comparing that route with a test binding while the actual selected-entry identity reply is held.
- 2026-12-23T21:37Z 24 Linux arm64 cases passed using real generated 64 KiB files. With the Kit binding, accepting Quit during the held identity check canceled both single and two-item copy and move requests before dispatch. Without the binding each operation committed once before the delayed closing event.
  - Cancel allowed a second operation. A thrown first announcement left a failed row without touching either folder. Explicit retry committed once on acceptance and did nothing on refusal. Stop before the native call wrote nothing. Stop after commit preserved the result.
  - Every file matched its expected bytes and each move kept its inode. The renderer decision and event timing were controlled. The actual startup binding and prompt remain in T856.
- 2026-12-23T21:37Z Repeated the 24 cases with the same outcomes after verifying the queue, startup, producer and public Kit source against the two commits. Replay instructions and ordered event records are under build/t1056-replay. No production changes.
- 2026-12-23T21:37Z blocked: Waiting for combined Kit and Files verification on Linux arm64 and x86_64 and coordinator landing.
- 2026-12-23T22:01Z The combined Kit tree includes fc1197de3 before 2d0b6dd76. At 00451779d the Files tree matches a fresh merge of the chooser and transfer changes. Both architecture results remain outstanding.
- 2026-12-23T23:18Z On main in 6a15a42d3. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Check the app and Kit together on both Linux targets. Distinguish controlled queue checks from the installed window and Quit interaction in T856.
- 2026-12-23T23:18Z done

## Result

The queue honors Kit’s refusal before a transfer starts. Controlled tests covered retries, conflicts and committed jobs. T1103 connects the session and T856 retains the Quit interaction.
