---
id: T1845
title: Onboarding — Reopen the computer choices in a fresh process
status: done
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:39Z
parent: T497
---

## Goal

T1843 restarted setup in memory. Check the boundary between two processes with the private progress directory described by OS T1757, using a scratch directory and generated computer choices. A suggestion may be absent when setup starts again.

This is a private comparison for the Onboarding caller. Leave the installed system, platform services, real accounts, public code and design alone. Make no choice of a permanent storage format.

## Done when

- [x] Reopen confirmed language, keyboard, time zone, the offline choice and explicit accessibility false in a separate process. Preserve an unfinished edit without accepting it. Compare with absent, partial and unsupported progress. An unavailable reading cannot complete a step.
- [x] Compare the size with the OS budget. Show what happens to the last complete reading if the trial stops before publishing the next one. Use only the allowed computer fields and no account inputs. Supply a replay and state what remains for the installed image.

## Log

- 2026-12-26T23:35Z started
- 2026-12-26T23:35Z OS provides a private 1 MiB progress directory. The comparison will run a writer and separate readers on generated choices there, represented only by disposable project scratch. It will stop one child after staging and before replacement, then compare the published choices and the size of both files.
  - The trial omits the first-account operation entirely. The current computer readings will come from the in-memory sources used in T1843.
- 2026-12-26T23:36Z The controlled writer exited after flushing a 163-byte replacement and before publishing it. An independent reader observed the unchanged 216-byte previous record and retained the unfinished edit. After a deliberate publication, fresh unavailable or changed computer readings both prevented a complete review.
  - I will repeat the comparison with a suggestion available initially and absent after restart.
- 2026-12-26T23:37Z Two replays each passed strict checks and 14 distinct child processes. The readers had no suggestions file. A prior accessibility choice of false, an explicit offline choice, all three reviews and the pending edit survived. Missing, invalid, unsupported and unreadable progress gave no matches. A valid subset restored one review.
  - Both files together held 379 bytes of payload and occupied 8,192 bytes locally, within 1 MiB. The private example in build/t1845 proves the interrupted publication boundary only. Power loss, the installed directory and its cleanup still need image checks.
- 2026-12-26T23:37Z checked: Reopen confirmed language, keyboard, time zone, the offline choice and explicit accessibility false in a separate process. Preserve an unfinished edit without accepting it. Compare with absent, partial and unsupported progress. An unavailable reading cannot complete a step.
- 2026-12-26T23:37Z checked: Compare the size with the OS budget. Show what happens to the last complete reading if the trial stops before publishing the next one. Use only the allowed computer fields and no account inputs. Supply a replay and state what remains for the installed image.
- 2026-12-26T23:39Z I read the writer and reader, checked the manifest and reran the test. Strict checking passed. All 14 process results matched the saved evidence byte for byte. The interrupted writer exited as intended before replacement. An unavailable reading could not silently complete a review.
- 2026-12-26T23:39Z done

## Result

The setup trial reopened three reviews, an explicit accessibility choice of false, offline mode and a pending keyboard edit without suggestions. Interrupting publication kept the previous record intact. The two records used 379 bytes and occupied 8,192 bytes locally.

These were generated choices in separate processes. The installed directory, cleanup and power loss still need image checks. The trial leaves the storage format open.
