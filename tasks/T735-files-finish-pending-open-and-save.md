---
id: T735
title: Files — Finish pending Open and Save requests when the process ends
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:13Z
parent: T707
---

## Goal

The Files session already owns the browser, database and folder cache. Give it the lifetime of each in-process dialog request as well. Ending the session should resolve unfinished requests exactly once, even while a folder read or confirmation is pending.

Keep the dialog separate from browser windows. Let a session with no browser serve requests without saving a browser window or changing the next activation. Leave the transport, timeout and portal permissions in T692 and T625.

## Done when

- [x] Check a dialog-only start and two concurrent requests sharing one cache. Closing the browser or losing one caller must leave the other request usable and its draft intact.
- [x] End the session during preparation and confirmation. Fail each outstanding request once without returning a target. Preserve earlier cancellation or confirmation, release subscriptions and reject any later request.
- [x] Check generated folders on Linux, review the lifecycle against Kit and land after both architectures pass. Keep the designs and desktop connections separate.

## Log

- 2026-12-23T10:47Z started
- 2026-12-23T10:48Z The session now tracks each dialog until its existing result settles. A session end stops new requests and disposes unfinished ones before closing the shared cache. Browser close, activation and caller cancellation stay independent. Extending the existing launch host to exercise actual startFiles and SQLite with no real display.
- 2026-12-23T10:49Z The focused macOS launch fixture passed 10 of 10 with real in-process startup, generated directory reads and SQLite on the isolated T690 typecheck copy. A dialog-only start created no saved browser window and left the next activation at Home. Browser close and a lost caller preserved the other draft. Kit onClosing supplies quit and ended separately from browser close.
  - Held the confirmation and initial preparation in the same test. Quitting failed both requests once and released both subscriptions even when one listener threw. A valid prior confirmation and cancellation remained settled. Started the locked local Linux check.
- 2026-12-23T10:49Z checked: Check a dialog-only start and two concurrent requests sharing one cache. Closing the browser or losing one caller must leave the other request usable and its draft intact.
- 2026-12-23T10:49Z checked: End the session during preparation and confirmation. Fail each outstanding request once without returning a target. Preserve earlier cancellation or confirmation, release subscriptions and reject any later request.
- 2026-12-23T10:49Z Signed 2c91a8bd6 locally on kit/t735-files-session from def540fd8. Individual merge-tree checks are clean against 485a8794c, 8b601d791 and 5aef51aea. No navigation file edits.
  - After ensuring listeners are cleared even on a throwing observer, Files typecheck and the full macOS suite passed 62 checks, with 11 Linux skips. The local arm64 run is queued under the shared lock.
- 2026-12-23T10:50Z Reviewed 2c91a8bd6. The existing request owns its one outcome. Session shutdown ends pending requests before closing the shared cache. Its three paths merge cleanly with the combined selection and navigation work at 5aef51aea. Local Linux checks pending.
- 2026-12-23T10:52Z Still waiting after three minutes in the shared Linux queue, submitted 10:49:10 UTC. No duplicate. Bounded check at 11:00. Also confirmed that the T732 selection work a7bce818f merges cleanly.
- 2026-12-23T10:56Z Linux arm64 passed 69 checks, four native skips, including both new session cases. Shared queue and setup took 442s and Node checks 6.90s. The combined branch check remains with the Preview agent. No duplicate.
- 2026-12-23T10:57Z blocked: Reviewed the Linux log. Both new session checks passed within 69 passes, with four native skips. The local queue took 442 seconds for 6.9 seconds of checks. Combined verification and Kit T102 remain before landing.
- 2026-12-23T11:19Z blocked: Kit and Files are running together in 51318282845 on 7dd7e526d. The Files tree matches the reviewed branch. Awaiting the results for both Linux architectures and Kit T102 on main.
- 2026-12-23T12:15Z blocked: Workflow 51318282845 at 7dd7e526d passed 92 Files cases on each Linux architecture. Waiting only for Kit T102 on main before landing the reviewed Files work.
- 2026-12-23T13:12Z checked: Check generated folders on Linux, review the lifecycle against Kit and land after both architectures pass. Keep the designs and desktop connections separate.
- 2026-12-23T13:13Z done

## Result

Landed request cleanup in 3a82ed5f3. When the process ends, it settles each pending Open and Save request once and releases its subscriptions. The generated requests passed on both Linux targets. Desktop integration remains separate.
