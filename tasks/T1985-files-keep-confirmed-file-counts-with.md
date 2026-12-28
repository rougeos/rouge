---
id: T1985
title: Files — Keep confirmed file counts with the stopped folder copy
status: done
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T06:56Z
parent: T1981
---

## Goal

Try recording which files finished in a single folder copy. Check what two Files windows can still report after Stop and after reopening, including a successful answer received late.

Use generated data in a private trial. Keep the production journal, design and file operations unchanged.

## Done when

- [x] Show which answers survive reopening and how a missing result, a retry or a replacement folder affects the count and Show in Files.
- [x] Repeat the trial independently and record the smallest follow-up and any remaining ambiguity.

## Log

- 2026-12-27T06:49Z started: Trying a private folder record alongside the generated file requests. Counting confirmed answers and checking both original identities separately on each proposed reveal.
- 2026-12-27T06:52Z Found the saved request ID survives a file retry while its batch changes. Testing an explicit folder link in the same transaction as admission and checking that a linked result cannot disappear on dismissal. The cached Kit module and sources passed the T1981 preflight.
- 2026-12-27T06:53Z Seven generated cases passed with the matched Kit copier and fresh processes. Two subscriptions agreed on every folder update and a second connection confirmed the recorded state at checkpoints.
  - A shared copy and a late empty copy both wrote zero bytes. Stop counted two successes with a known total of three and with the total unknown. Stop before the empty copy ran counted one.
  - Exiting before or after publication without a saved answer and refusing that answer all left one confirmed plus one uncertain on reopening. The separate Archive finished in all cases. No work restarted.
- 2026-12-27T06:54Z The retry on the same request counted once. A late first answer, duplicate answers, stale actions, rolled back duplicate admission and attempted dismissal did not change a confirmed count. Show eligibility required a settled stop and both current identities. Missing or replaced folders, a changed parent, unavailable proof and a stale attempt all failed that check.
  - A further exit after saving the last answer but before marking the folder stopped left two confirmed and none unresolved, still stopping. One outer transaction removed the gap. Refusing the parent write then rolled back the good file answer too. Neither reader reported a saved success after that rejection.
- 2026-12-27T06:55Z Private replay and notes are in build/t1985. Run bash build/t1985/replay and bash build/t1985/replay paired. The eight base cases repeated with identical observations and the extra comparison isolates the last write.
  - The next small check is whether closed admission, confirmation that traversal stopped and saved child answers can give a stopped reading without a second summary write. This trial used a generated top folder and real regular files. It exercised neither folder traversal nor navigation.
- 2026-12-27T06:56Z I read the trial and repeated all eight cases and the three transaction comparisons. The two readers agreed and no copy restarted on reopen. A replacement folder and a moved folder at the original location under another parent both failed the reveal check.
  - Confirming a file must survive a failed summary update. Next test whether a closed list of requests, a saved acknowledgment that the walk stopped and the individual file answers are sufficient. The trial did not run a folder walk, navigate or open a window.
- 2026-12-27T06:56Z checked: Show which answers survive reopening and how a missing result, a retry or a replacement folder affects the count and Show in Files.
- 2026-12-27T06:56Z checked: Repeat the trial independently and record the smallest follow-up and any remaining ambiguity.
- 2026-12-27T06:56Z done

## Result

The trial kept late successes and counted retries once. A file on disk without a recorded answer remained uncertain.
Separate writes can leave the folder stopping after the last answer. A failed combined write also loses that answer. The production journal and interface are unchanged.
