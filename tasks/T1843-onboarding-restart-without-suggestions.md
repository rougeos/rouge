---
id: T1843
title: Onboarding — Restart without suggestions and recover an interrupted first attempt
status: done
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:33Z
parent: T497
---

## Goal

OS clarified two startup cases for T1757. The suggestions file may not exist at all. If setup disconnects before confirmation, the prior attempt can still be unwinding when a person starts again.

Use the T1823 and T1836 private callers and Kit’s current T1817 fake with generated answers only. Keep the preview and real account and settings services untouched.

## Done when

- [x] Compare a missing suggestions file with an empty version 1 reading at first start and after restart. Preserve reviewed false, a pending edit and the offline choice. No automatic writes or choice from an earlier incomplete visit.
- [x] Trace a drop during creation or display of the recovery key, a busy reply on a deliberate retry and a drop after confirmation. Check that stale actions cannot repeat a write and that Kit owns state checks. Give the coordinator a replay and installed limits.

## Log

- 2026-12-26T23:30Z started
- 2026-12-26T23:30Z The T1836 trial caller groups all creation refusals together. Kit already distinguishes a missing answer from busy. I will check which reason the caller needs to keep for an explicit retry.
  - The current Kit branch still owns the startup check and recovery after confirmation. A separate response that setup is no longer new during creation also asks for state.
- 2026-12-26T23:31Z Absent suggestions and an empty version 1 gave equal startup and restart comparisons. Earlier reviews, an explicit false, an offline decision and the unfinished keyboard edit survived an in-memory restart. Visits alone created no choice.
  - The first 12 paths passed with a single added refusal reason. A drop during creation or while the key was held sent no extra state request. Only a fresh press reached busy.
- 2026-12-26T23:32Z Fourteen generated programs passed strict checking and two replays matched. Kit made one startup read per program. Losing creation or the displayed key added none. A dropped confirmation and a dropped sign-in each led to a fresh read. An explicit no-longer-new answer to creation also triggered a read.
  - The earlier caller failed case 6 because it discarded the refusal reason. The one-line private change keeps busy distinct from a missing answer. No writes came from old actions, navigation or restart. Replay and limitations are in build/t1843. Actual installed progress and session recovery remain unchecked.
- 2026-12-26T23:32Z checked: Compare a missing suggestions file with an empty version 1 reading at first start and after restart. Preserve reviewed false, a pending edit and the offline choice. No automatic writes or choice from an earlier incomplete visit.
- 2026-12-26T23:32Z checked: Trace a drop during creation or display of the recovery key, a busy reply on a deliberate retry and a drop after confirmation. Check that stale actions cannot repeat a write and that Kit owns state checks. Give the coordinator a replay and installed limits.
- 2026-12-26T23:33Z I reproduced the failure in case 6 with the earlier private caller. Preserving the refusal reason distinguished a busy service from a lost reply. I checked strict types and matched the recorded counts in all 14 cases. The restart was an in-memory handoff.
- 2026-12-26T23:33Z done

## Result

Missing suggestions and an empty version 1 produced the same result. Reviewed choices and unfinished work survived the simulated restart. The example keeps the specific refusal reason. Kit issued every required state check, with no second reader in Apps.
