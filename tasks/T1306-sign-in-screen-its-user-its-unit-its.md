---
id: T1306
title: Sign-in screen: its user, its unit, its helper, and the handover between sessions
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T07:21Z
parent: T1276
---

## Goal

The computer starts to a sign-in screen, and comes back to it after a sign-out or a crash of the session, with no text console in between.

The base's half: the system user rouge-greeter, its unit on terminal 1, and a small root helper that signs a person in and starts the session. The screen itself is the desktop's.

The switch between terminals happens only once the next picture is ready. A sign-out starts the sign-in screen first and waits for it, 2 seconds at most. A restart, a shutdown and a forced sign-out do not wait.

Design: desktop/compositor/docs/proposals/lock-and-sign-in.md, section 3. It follows the desktop's trial (its step 0).

## Done when

- [ ] The test image starts to a screen that takes a password, and the desktop comes
- [ ] Killed ten times, the screen is back each time; a session that crashes past its limit leads back to it
- [ ] Only rouge-greeter can open the helper's socket
- [ ] No console is seen between two sessions, in the lab's capture too
- [ ] The list of accounts says who signed in last and what a sign-out could not save
- [ ] The time to the screen has a limit in the image's tests (T1136); a sign-out keeps its own
- [ ] Spec 34 section 6 says what is built; both outside harnesses have read it
