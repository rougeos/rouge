---
id: T2771
title: Signing out: the sign-in screen is ready before the desktop goes
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T09:12Z
parent: T2765
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "signin/signout animation isn't completely there yet vs prototype."

Today the session ends first and the sign-in screen starts from nothing afterwards. In between the text terminal is seen, so there is no moment in which one can move into the other.

The way to look at first: with several people signed in, the sign-in screen already comes over a session that is locked (T1980). A sign-out could use the same way: lock the session, bring the sign-in screen, and end the session behind it. Then no new state is needed in which the sign-in screen must refuse a password.

The desktop's half is Kit's (T2765).

## Done when

- [ ] At a sign-out the desktop stays on the screen until the sign-in screen is ready behind it, and the text terminal is never seen
- [ ] The session that leaves is locked before the sign-in screen comes forward, and what it ran has ended soon after, as today
- [ ] A desktop that hangs, or a sign-in screen that does not start, holds a sign-out back for a few seconds at most
- [ ] Tried with one person and with two signed in, and read by both outside readers

## Log

- 2026-12-30T09:12Z done

## Result

The same as T2770, which Kit had made a minute before. Its text went into T2770's log.
