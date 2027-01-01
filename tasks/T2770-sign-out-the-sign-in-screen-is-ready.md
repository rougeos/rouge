---
id: T2770
title: Sign-out: the sign-in screen is ready behind before the session ends, so that no black screen is seen
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T09:13Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop: "signin/signout animation isn't completely there yet vs prototype."

Kit can draw the move of the desktop into the sign-in screen (T2765). But today the session ends first and the sign-in screen starts from nothing afterwards, so a black screen or the text terminal is seen in between.

What Kit needs is that order turned round. No new word to either compositor seems to be needed.

## Done when

- [ ] At a sign-out the sign-in screen is started and has drawn behind the person's session, and comes to the front before that session's picture goes
- [ ] It takes no password and does not come forward by itself while the session is still in front
- [ ] How long the screen shows neither is measured on the M1 laptop, before and after

## Log

- 2026-12-30T09:12Z The base's first look, from reading only. With several people signed in, the sign-in screen already comes over a session that is locked (T1980). A sign-out can use the same way: lock the session, bring the sign-in screen, end the session behind it.
  - Then no new state is needed in which the sign-in screen must refuse a password.
  - To hold in the tests: the text terminal is never seen; a desktop that hangs, or a sign-in screen that does not start, holds a sign-out back for a few seconds at most; one person and two signed in; both outside readers.
- 2026-12-30T09:13Z The order is agreed with Kit, for image 34:
  - Apps are asked to close first, while the desktop is in sight, as today.
  - Then the sign-in screen starts behind, while the desktop moves to its locked screen.
  - Once the sign-in screen says that it has drawn, it comes forward, and the session ends behind it.
  - No picture of the person's is handed over. If the sign-in screen does not come in time, the session ends as today.
