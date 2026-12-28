---
id: T2221
title: Session: whether a restart may happen is known before any window closes
status: done
owner: t878-leave
area: os
created: 2026-12-27
updated: 2026-12-28T06:04Z
parent: T878
---

## Goal

Before a restart, a shutdown or a sign-out closes any window, the desktop knows whether it may happen.

A program of another maker ends without asking about work that is not saved. So the desktop closes the windows first, and each may ask (T2200). Today it hears only after that, from the call itself, that a firmware update is being written or that somebody else is signed in. The person has then closed everything for nothing.

The service that ends a session (T878) gets one call more, which looks at everything and does nothing:
- `Prepare`, with what is to happen: a sign-out, a restart or a shutdown. The answer is "ready", or the errors that the call itself has.
- The connection stays open. The real call follows on it, and checks everything again.
- Closing the connection is Cancel. The service closes it after ten minutes, sleep counted, or when the person is no longer the one at the screen.

The administrator's password (D422, stage 2 of T878) comes into the same call later: asked at the press, good for this one end and for the people named in the question.

## Done when

- [x] Prepare answers ready, or the same errors as the call itself, and nothing happens by it
- [x] The call on the same connection checks again; a line or a person that came in between stops it
- [x] The connection ends after ten minutes and when somebody else comes to the front, each shown by a test
- [x] Restart, ShutDown and SignOut as the first message go on as before; LV2 shows both ways on the image
- [x] Read by both outside readers, and on main

## Log

- 2026-12-27T22:01Z started
- 2026-12-27T22:06Z Worktree and branch base/leave-prepare made from main. The way of it:
  - Prepare makes the same looks by the same code; the second message goes through everything again.
  - The seat: the login service writes a file anew at each change of who is in front. The service watches that folder and asks once after a write, so it asks nothing while nothing changes.
  - A second Prepare of the same person ends the first.
- 2026-12-27T22:20Z Written, not pushed yet: the service, its README, 7 new unit tests (36 pass in the build machine), new lines for LV2.
  - The seat, changed from the first plan: any new write of its file ends a prepared connection, and the login service is not asked. The kernel can report two writes as one, so a change away and back could not be told from a session that begins or ends behind the person.
  - LV2's calls run in a container now.
- 2026-12-27T22:36Z Pushed as 459bb860f on base/leave-prepare, with LV2 alone; run 52182139170 is under way.
  - 36 unit tests pass in the build machine. Ten broken versions of the new code each fail at least one of them.
  - LV2's calls in a container: all 50 lines as wanted, 9 of them new.
  - The service grew by 188 lines, 132 of them code.
  - Not shown yet: the change of who is in front with real terminals. The container has none, so the login service was told to change it.
- 2026-12-27T22:36Z Corrected: 8 of LV2's 50 lines are new, not 9.
- 2026-12-27T22:55Z The difference is read by the coordinator and by both outside readers. Review points repaired, not pushed yet: LV2's run has to end first.
  - 37 unit tests pass in the build machine, one of them new, two broken versions more are caught.
- 2026-12-27T23:07Z LV2 is green on the image (run 52182139170 on 459bb860f): all 50 lines as wanted, and three restarts taken as counted.
  - With real terminals: Bob in front for a second ends what Ann had prepared, within 0.1 s.
  - Review points repaired in 41c576f8b, pushed after that run. The full run is 52185690781.
- 2026-12-27T23:26Z The review points are repaired, and the coordinator has read the whole change: accepted.
  - The full run is going. It lands with the sixteenth joint branch.
- 2026-12-27T23:54Z checked: Prepare answers ready, or the same errors as the call itself, and nothing happens by it
- 2026-12-27T23:54Z checked: The call on the same connection checks again; a line or a person that came in between stops it
- 2026-12-27T23:54Z checked: The connection ends after ten minutes and when somebody else comes to the front, each shown by a test
- 2026-12-27T23:54Z checked: Restart, ShutDown and SignOut as the first message go on as before; LV2 shows both ways on the image
- 2026-12-27T23:54Z The full run 52185690781 on 41c576f8b is green: 58 jobs passed, 8 skipped as on every branch. LV2 passes with all 50 lines as wanted. Ready to land.
  - The end by time is shown with 8 seconds in place of the ten minutes. Not shown: that the time the computer sleeps counts.
- 2026-12-27T23:54Z blocked: Accepted and green in every job; lands with the sixteenth joint branch.
- 2026-12-28T03:08Z blocked: Accepted; lands with the sixteenth joint branch.
- 2026-12-28T06:04Z checked: Read by both outside readers, and on main
- 2026-12-28T06:04Z done

## Result

On main with the sixteenth joint branch. The desktop can ask first whether a restart, a shut-down or a sign-out would go through (Prepare), with nothing happening by it.
