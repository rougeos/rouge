---
id: T1038
title: Files — Notice unfinished transfers after the browser closes
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T856
---

## Goal

T1035 reproduced a copy joining an empty queue after the last browser closed. Make the need for a dedicated window follow the live queue and the active browser and separate transfer views. Keep the reader available for the entire session, including a windowless start.

Follow D524 without choosing the initial presentation in T797. Work on the nonvisual controller and its session lifetime. T856 covers native display and the Quit prompt after design review.

## Done when

- [x] Use one existing queue. With no browser, notice an admitted job immediately, even after a dismissal or refused Open. A cancelled or stale preparation creates no work. Ignore completed jobs and count pending conflicts and finalization until the terminal result.
- [x] Keep visible separate transfers separate. A chooser or a saved database key cannot stand in for a browser. Cover reopening, changing which jobs have their own window, stale callbacks and shutdown. Check that no idle timer or extra producer is left.
- [x] Exercise the real session with a controlled view and queue. Check the Files suite and both Linux targets before landing. Keep the actual native window test in T856.

## Log

- 2026-12-23T20:55Z started: Building the nonvisual transfer controller and replaying the T1035 late admission with the real Files session.
- 2026-12-23T20:56Z A live session reader needs only a yes or no answer. It can check unfinished queue entries without sampling the speed meter or running a clock.
  - I will mount it around real Files startup in the controlled view, including startup without a window. T856 can mount the same hook with its approved view.
- 2026-12-23T20:59Z The unmodified Files suite passed 391 checks on Linux arm64 with two environmental skips. The new reader uses a boolean snapshot of the live queue and shares the unfinished test with the process work summary.
  - The real session test controls the producer and admission read across dismissal. A separate check counts hook commits, subscriptions and meter reads during progress.
- 2026-12-23T21:00Z checked: Use one existing queue. With no browser, notice an admitted job immediately, even after a dismissal or refused Open. A cancelled or stale preparation creates no work. Ignore completed jobs and count pending conflicts and finalization until the terminal result.
- 2026-12-23T21:00Z checked: Keep visible separate transfers separate. A chooser or a saved database key cannot stand in for a browser. Cover reopening, changing which jobs have their own window, stale callbacks and shutdown. Check that no idle timer or extra producer is left.
- 2026-12-23T21:00Z Ready for review on kit/t1038-files-transfer-session at base ed937edfb. build/t1038/session.patch has SHA-256 80753bfc90013d1b5cf9d2c3a9ff0d4b99239d4d60b64eb34a09f9e074fe9c24.
  - Linux arm64 passed 148 focused checks, scoped types and controller and component structure. The Files suite passed 395 of 397, skipping the macOS-only check and a permission case this account could read. The unchanged tree skipped the same two.
  - The controlled session retained one subscription across dismissal and refused Open. Eight progress updates produced zero extra session commits or meter reads. Waiting work, conflicts and finalization kept the window needed. Late admission ran once. Stale or canceled admission never started work.
  - Only the controlled view mounts the hook. T856 must mount it above all windows and provide the actual native window and Quit UI. No launch, design, host hold or native changes.
- 2026-12-23T21:00Z blocked: Waiting for coordinator review before signing, followed by Kit checks for both Linux architectures. T856 owns native integration.
- 2026-12-23T21:01Z started: Coordinator approved the exact review patch. Signing it locally and checking the committed diff and parent.
- 2026-12-23T21:02Z Signed c011cdb08cf74ba15291402f98bfb1e19848678a locally on kit/t1038-files-transfer-session. No push.
  - Verified the SSH signature against the configured public key. The parent is ed937edfbcdbd90e0aa8ebb7f4308a1c9dd89b63. The three-file diff before and after signing matches the approved patch byte for byte.
- 2026-12-23T21:02Z blocked: Waiting for the joint workflow on Linux arm64 and x86_64 and coordinator landing. T856 covers the native window.
- 2026-12-23T21:02Z Reviewed the queue and controller at c011cdb08 and verified the signature and the exact three-file patch. The Files suite added four passing cases to the unchanged baseline. Requested joint verification from Kit.
  - The controller was mounted in the controlled view only. T856 owns its placement in the running app.
- 2026-12-23T21:04Z Reapplied c011cdb08 and T1036 over the T663 tree in a private index. Every app file matches the combined branch at 2307dd7cf. Kit reports the initial Files checks passed. Both architecture results are still needed.
- 2026-12-23T23:18Z On main in 04e45d4a0. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Exercise the real session with a controlled view and queue. Check the Files suite and both Linux targets before landing. Keep the actual native window test in T856.
- 2026-12-23T23:18Z done

## Result

The session controller detects unfinished transfers even when the last browser has closed. The test used a controlled view. The native handoff remains in T856.
