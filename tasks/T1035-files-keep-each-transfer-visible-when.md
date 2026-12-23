---
id: T1035
title: Files — Keep each transfer visible when the last browser closes beside a dialog
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:54Z
parent: T856
---

## Goal

D524 counts open browsers. A file chooser and a separate transfer can still be visible when the last browser closes. Check the handoff against the accepted Kit T820 window contract while the real windows are being built.

Use the process queue, measured rates and shared Keep Both proposals with controlled windows. Leave the visual round and the choice of how to route a new folder request separate.

## Done when

- [x] Exercise two browsers, a dialog, a separate transfer and collapsed work together. Close each browser, reopen one and finish or cancel jobs. Check that pending work always has a visible home and no operation runs twice.
- [x] Hold a conflict across the handoff. Check its exact proposed name, individual and combined speed, delayed close and resize events and cancellation of the dialog. Distinguish measured queue behavior from modeled window events and send missing capabilities to Kit.

## Log

- 2026-12-23T20:47Z The proposed T820 changes at 6de9f4597 cover a last browser closing with siblings. During work any close would wait up to 500 ms for the app. A new window replaces the closing one at first presentation or the timeout.
  - Each event belongs to a distinct mounted window. A queued folder request can answer with the target ID or refuse. The additions are with Kit for approval. Treat them as a proposal.
- 2026-12-23T20:47Z started: Checking the shared transfer queue against controlled events for two browsers and a chooser. The extra T820 rules are still proposed.
- 2026-12-23T20:48Z Kit clarified that the proposed launch handler can return the ID of an already open window. The window would come forward immediately even if nothing changed. A later transfer redraw must never decide which browser gains focus. Shared the clarification with the session trial.
- 2026-12-23T20:48Z The Files queue, shared readings and proposal in ed937edfb match 1879c6ef7. The startup code has one active browser and renders null on dismissal.
  - Comparing the unmodified session with a controlled set of windows around the same startup, saved browser keys, queue and chooser.
- 2026-12-23T20:50Z With an uncanceled request held at the identity read, closing the last browser retired its row before the queue had any jobs. Releasing the read started one copy with the chooser still active.
  - The current session stayed blank with no queue reader or work announcement. A persistent test reader presented the dedicated group on admission, then removed it on completion.
  - The caller, producer and window events are controlled. Keep a queue subscription after dismissal even when nothing is pending yet.
- 2026-12-23T20:51Z Both browser close orders passed with a real SQLite row for each, one active chooser, a separate copy, a copy in the group, a waiting move and a name conflict. The test supplied the extra windows.
  - The same proposal survived dismissal, a refused Open and reactivation. Keep Both submitted byte FF once. The source remained the literal escape. Replacing and restoring a proposal invalidated the old answer.
  - The group and separate rates remained 100 and 200 bytes per second, 300 in all. A stall dropped both to zero. Finalization removed only the group rate. Closing either browser and canceling the chooser sent no abort.
- 2026-12-23T20:52Z With the identity read still held, aborting the request returned canceled. Changing the generated source listing returned staleListing. Both produced zero jobs, zero announcements and zero dedicated views.
  - Asked Kit to check an immediate reopen before the progress window presents. A delayed frame for an old window or the chooser must not stand in for the new browser.
- 2026-12-23T20:53Z Ten isolated cases passed in three identical runs on Linux arm64. Replay with bash build/t1035/run. The notes and logs are beside it.
  - A lone conflict stayed available after chooser cancellation. Rejoining the only separate copy required a dedicated group through finalization and cancellation until the producer replied.
  - The original browser callbacks could neither close nor resize the replacement. The test supplied the extra browser and native events. No duplicate attempt, timer or queue listener survived.
  - Kit confirmed the intended handoff follows the latest replacement through a rapid reopen. The first frame still has a 500 ms bound. A simulated 520 ms arrival left a 20 ms gap. Native presentation remains unverified.
- 2026-12-23T20:53Z checked: Exercise two browsers, a dialog, a separate transfer and collapsed work together. Close each browser, reopen one and finish or cancel jobs. Check that pending work always has a visible home and no operation runs twice.
- 2026-12-23T20:53Z checked: Hold a conflict across the handoff. Check its exact proposed name, individual and combined speed, delayed close and resize events and cancellation of the dialog. Distinguish measured queue behavior from modeled window events and send missing capabilities to Kit.
- 2026-12-23T20:54Z done

## Result

Reviewed ten cases with identical logs in three arm64 runs. The process can accept the first copy after the last browser has closed. A session reader caught it. Stale and canceled preparations created no job. Both browser close orders preserved the proposed name and did not repeat work.

T1038 covers the controller. The trial supplied a controlled second browser, transfer producer and window events. T820 and T856 still need to verify the actual display, including reopening before the first progress frame.
