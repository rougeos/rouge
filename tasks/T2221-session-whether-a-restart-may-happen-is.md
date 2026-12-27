---
id: T2221
title: Session: whether a restart may happen is known before any window closes
status: in-progress
owner: t878-leave
area: os
created: 2026-12-27
updated: 2026-12-27T22:20Z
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

- [ ] Prepare answers ready, or the same errors as the call itself, and nothing happens by it
- [ ] The call on the same connection checks again; a line or a person that came in between stops it
- [ ] The connection ends after ten minutes and when somebody else comes to the front, each shown by a test
- [ ] Restart, ShutDown and SignOut as the first message go on as before; LV2 shows both ways on the image
- [ ] Read by both outside readers, and on main

## Log

- 2026-12-27T22:01Z started
- 2026-12-27T22:06Z Worktree and branch base/leave-prepare made from main. The way of it:
  - Prepare makes the same looks by the same code; the second message goes through everything again.
  - The seat: the login service writes a file anew at each change of who is in front. The service watches that folder and asks once after a write, so it asks nothing while nothing changes.
  - A second Prepare of the same person ends the first.
- 2026-12-27T22:20Z Written, not pushed yet: the service, its README, 7 new unit tests (36 pass in the build machine), new lines for LV2.
  - The seat, changed from the first plan: any new write of its file ends a prepared connection, and the login service is not asked. The kernel can report two writes as one, so a change away and back could not be told from a session that begins or ends behind the person.
  - LV2's calls run in a container now.
