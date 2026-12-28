---
id: T1853
title: Settings — Read an uncertain appearance or brightness change through Kit
status: done
owner: Settings preferences agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:00Z
parent: T498
---

## Goal

In T1808, Settings heard that a change had not been sent even though the helper received it. Kit T1809 now distinguishes an unknown result. Check this at the Settings caller, including the existing automatic brightness controller and the private appearance comparison.

Use Kit 3b47780c0 and a control on its main parent. Use generated preferences and local test doubles only. No actual preferences, session services or screen changes.

## Done when

- [x] Distinguish a change never submitted from a lost reply after submission, and compare a known refusal. Check the next reading with the old and the proposed value. Preserve unrelated appearance fields and confirm the number of writes across reconnect and a second reader.
- [x] Exercise the existing Settings hooks through Kit’s public surface, name any missing signals and report any needed correction separately. Supply a bounded replay, control and limits.

## Log

- 2026-12-26T23:55Z started
- 2026-12-26T23:56Z The main parent of the merged Kit change is ddfccb4db. The Settings brightness hook is unchanged across the two revisions.
  - The T1808 appearance caller retains refusal.kind but labels both unavailable and unknown as unconfirmed. I will check the two levels separately while both readers follow the next value.
- 2026-12-26T23:57Z Both Settings callers on 3b47780c0 reported unknown after a recorded write lost its reply. The same runs on the main parent incorrectly reported unavailable.
  - A write before any watch was unavailable without reaching a recipient. Both known rejections were refused. The revised Kit appearance stand-in kept all three unrelated fields, compared with none on the parent.
- 2026-12-26T23:58Z checked: Distinguish a change never submitted from a lost reply after submission, and compare a known refusal. Check the next reading with the old and the proposed value. Preserve unrelated appearance fields and confirm the number of writes across reconnect and a second reader.
- 2026-12-26T23:58Z Two final runs per revision matched. Strict controller types passed. Each old-value or proposed-value recovery had three appearance helper requests and two delivered brightness calls, with no repeated send.
  - Both readers agreed on the later reading. Losing the brightness reply alone left the earlier subscription reading visible until the test explicitly closed the stream.
  - Use refusal.kind for the private appearance comparison. Its convenience label combines two distinct cases. The production brightness hook already exposes the distinction. Replay and limits are in build/t1853.
- 2026-12-26T23:58Z checked: Exercise the existing Settings hooks through Kit’s public surface, name any missing signals and report any needed correction separately. Supply a bounded replay, control and limits.
- 2026-12-27T00:00Z Coordinator verified the checksums, read the caller and fixture and replayed both revisions. The observations matched in both runs. A closed write connection alone did not refresh brightness. Both readers agreed after a new reading, with no extra write.
- 2026-12-27T00:00Z done

## Result

With generated services, Kit 3b47780c0 reports unknown on both lost replies. On ddfccb4db both appeared unsent. The brightness controller already exposes the difference. Use refusal.kind for appearance because the trial’s shorter label combines the two outcomes. No installed services or windows ran.
