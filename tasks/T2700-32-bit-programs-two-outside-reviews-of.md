---
id: T2700
title: 32-bit programs: two outside reviews of the translator
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T04:06Z
parent: T1954
---

## Goal

The owner chose on 2026-12-29 to carry on with the translator for 32-bit programs (T1954). Its first step is two outside reviews of the code.

They ask one thing above all: can a hostile app do more with the translator than without it? If that is so and cannot be closed, the work stops.

## Done when

- [ ] Both outside readers have read each part of the translator
- [ ] Every point is judged; what can harm more than the app itself is repaired, with a test seen red without the repair
- [ ] The owner gets the result in a few plain sentences, or the reason to stop

## Log

- 2026-12-30T03:25Z started
- 2026-12-30T03:31Z Reading prompts ready: seven parts, 47 to 93 KB, in build/reviews/joint/tr32-1 to tr32-7 (local).
  - No reader started. The writer's own unverified notes are in build/t2700/own-notes.md.
- 2026-12-30T04:06Z The first outside reader has read all seven parts, the second four of seven so far. An agent now checks each point against the code and repairs what is true.
- 2026-12-30T04:06Z The points of both readers on the first parts are being checked against the code; repairs go to a branch of their own.
