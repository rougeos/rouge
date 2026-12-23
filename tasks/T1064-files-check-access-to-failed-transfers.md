---
id: T1064
title: Files — Check access to failed transfers after the last browser closes
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:44Z
parent: T856
---

## Goal

Find out whether someone can see and retry a failed copy or move after closing the last browser. A failed work announcement in T1056 produced a queue ID and a failed row in the same call.

Check the existing session reader with generated transfers. Separate the decision to show a result from the decision to delay Quit. Keep the T797 design and T881 recovery question open.

## Done when

- [x] Replay failures before and after dismissal with the session reader, including a separate window. Record which results are reachable.
- [x] Compare a bounded alternative on the same cases, including retry, dismissal, stop, successful completion and explicit Quit. Check the number of actual writes.
- [x] Report the smallest change needed in T856 and any open design question, with the limits of the replay.

## Log

- 2026-12-23T21:40Z started: Replaying failure and completion with the session reader and a controlled Quit host on the signed queue.
- 2026-12-23T21:40Z The existing reader asks only about unfinished jobs. Failed rows and committed moves with uncertain destinations are terminal. I will compare that reader with a separate result state derived from existing rows, leaving Quit handling unchanged.
- 2026-12-23T21:42Z The T1038 reader lost access after the last browser closed for both a thrown announcement and a rapid producer failure. The same happened after a real missing-source refusal and after a committed move that Files could not confirm.
  - A visible separate reader kept its failed row. Rejoining with no browser left it inaccessible. Reopening the browser recovered the same row.
- 2026-12-23T21:42Z checked: Replay failures before and after dismissal with the session reader, including a separate window. Record which results are reachable.
- 2026-12-23T21:43Z All 30 paired Linux arm64 checks passed. A three-state reader kept 16 failed or uncertain single results reachable without a browser or separate view. Each mixed group kept 32 failed rows while one separate operation committed.
  - Both readers produced 18 native commits each, eight after manual retry. A pre-commit Stop wrote nothing. A late Stop kept the committed bytes. Results alone never held Quit.
- 2026-12-23T21:43Z checked: Compare a bounded alternative on the same cases, including retry, dismissal, stop, successful completion and explicit Quit. Check the number of actual writes.
- 2026-12-23T21:43Z For T856, derive one reason from existing uncovered rows. Give unfinished work priority. A failure or a changed or unverified move can request a dismissible group without publishing work or retaining new history.
  - T797 still owns the presentation and whether closing a result acknowledges it. Crash recovery remains with T881. The replay used committed React subscribers and controlled host timing. No installed windows or Quit UI were tested.
- 2026-12-23T21:43Z checked: Report the smallest change needed in T856 and any open design question, with the limits of the replay.
- 2026-12-23T21:43Z blocked: Waiting for Apps coordinator review of the result reader evidence.
- 2026-12-23T21:44Z unblocked: Matched all recorded hashes to the trial files and checked the queue, reader and public host against the signed changes. The 30 paired cases reproduced equal write and Quit counts. T1066 covers implementation.
- 2026-12-23T21:44Z done

## Result

The current reader left 16 single transfer failures or uncertain moves out of view. The trial kept those results reachable without a new job, timer or Quit delay. Each variant committed 18 operations, eight after explicit retry.

The trial used real file operations and controlled closing events. The design and installed presentation remain open under T797 and T856.
