---
id: T1878
title: Apps — Measure how much a single task watch keeps in memory
status: done
owner: Apps measurement agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:51Z
parent: T1873
---

## Goal

A task listener held about 50 MiB in T1873. Measure how much of that comes from reading unrelated tasks. Compare an isolated one-task watch with the current reader on generated examples. Keep live subscriptions and the shared tool untouched.

## Done when

- [x] Measure the unchanged reader against a small isolated alternative. Confirm that owner replies, unread design notes and task updates are still delivered in the same order. State what remains untested.
- [x] Give the tool’s coordinator the result and the limits. Leave no extra waits running.

## Log

- 2026-12-27T00:48Z started
- 2026-12-27T00:48Z The listener fills its cache before checking the requested IDs. I am comparing those passes in short separate processes on an isolated generated board, retaining the same event ordering and marks.
- 2026-12-27T00:49Z On 720 generated tasks of 4,333 bytes each, first-pass physical footprint was 27.75 MiB for the current reader and 23.50 MiB for a one-ID filter. Matching events, marks and first-seen counts across ten passes included a partial file, rollback, rename and repeated done.
- 2026-12-27T00:50Z The final fresh processes used 28.19 versus 23.77 MiB on 720 generated tasks. The difference after ten passes was 4.48 MiB. Matching full event and mark records included an answer, two notes, quiet, a renamed task with another note and done. The separate mixed-area control preserved delayed unread. This does not measure the live board.
- 2026-12-27T00:50Z checked: Measure the unchanged reader against a small isolated alternative. Confirm that owner replies, unread design notes and task updates are still delivered in the same order. State what remains untested.
- 2026-12-27T00:50Z Calibrated using file sizes only. The 1,879 names totaled 15,454,588 logical bytes. Generated 1,879 tasks of 8,225 bytes each with alternating ASCII and Unicode examples. Physical footprint after ten passes was 49.98 MiB reading all versus 24.08 MiB reading one. Events and marks matched. The generated distribution is an estimate, not a measurement on live contents.
- 2026-12-27T00:50Z Stopped both task-specific listeners and verified they exited. Sent the measurement and limits to the Apps coordinator for the tool coordinator. No shared code changes.
- 2026-12-27T00:51Z I repeated the trial against the same tool version. After ten passes on 1,879 generated tasks I measured 50.09 MiB for the full cache and 23.91 MiB for a single task. The smaller examples also matched for two IDs and an area with named tasks. Gave Kit the replay in T1880. No live subscriptions were changed.
- 2026-12-27T00:51Z checked: Give the tool’s coordinator the result and the limits. Leave no extra waits running.
- 2026-12-27T00:51Z done

## Result

Filtering which files a listener reads saved about 26 MiB per process on the generated board. Events and marks matched. Kit T1880 covers the change to the shared tool and live checks.
