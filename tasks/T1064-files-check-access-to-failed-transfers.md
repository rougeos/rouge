---
id: T1064
title: Files — Check access to failed transfers after the last browser closes
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:40Z
parent: T856
---

## Goal

Find out whether someone can see and retry a failed copy or move after closing the last browser. A failed work announcement in T1056 produced a queue ID and a failed row in the same call.

Check the existing session reader with generated transfers. Separate the decision to show a result from the decision to delay Quit. Keep the T797 design and T881 recovery question open.

## Done when

- [ ] Replay failures before and after dismissal with the session reader, including a separate window. Record which results are reachable.
- [ ] Compare a bounded alternative on the same cases, including retry, dismissal, stop, successful completion and explicit Quit. Check the number of actual writes.
- [ ] Report the smallest change needed in T856 and any open design question, with the limits of the replay.

## Log

- 2026-12-23T21:40Z started: Replaying failure and completion with the session reader and a controlled Quit host on the signed queue.
- 2026-12-23T21:40Z The existing reader asks only about unfinished jobs. Failed rows and committed moves with uncertain destinations are terminal. I will compare that reader with a separate result state derived from existing rows, leaving Quit handling unchanged.
