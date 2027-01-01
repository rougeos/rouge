---
id: T2712
title: Screen reader: the computer remembers that it was last on
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T07:21Z
parent: T2603
---

## Goal

Sign-in remembers that the screen reader was on, so that it speaks by itself after a restart (the owner on T2603, 2026-12-30). This is the base's half: one yes or no of the computer's own, kept over restarts. The sign-in screen's half is T2709.

## Done when

- [ ] The sign-in screen and the person at the screen can each say that the reader was turned on or off; an app cannot
- [ ] After a restart and after a power cut the sign-in screen finds the last word before its first picture
- [ ] Nothing about a person is in what is kept

## Log

- 2026-12-30T03:37Z started
- 2026-12-30T03:38Z Started the base half on a branch of its own.
- 2026-12-30T04:31Z Base half built on a branch, not pushed: the three callers say it, it is kept and found again. Unit tests pass; the new image phases ran in a VM with the new programs put into an existing image, not yet in a built one.
- 2026-12-30T04:31Z assigned: os-coordinator
- 2026-12-30T04:31Z The base's half is built: the computer keeps one word, on or off, and the sign-in screen can read it before anyone signs in. It survived a power cut in a virtual machine. Left: the reading by the coordinator, the desktop's half (T2709), a full run.
- 2026-12-30T04:36Z The change is read and accepted. It goes into a branch after image 31; its test on a built image runs there for the first time.
- 2026-12-30T06:59Z A session's compositor now says it on a socket of its own. Branch pushed. Unit tests pass, and the sign-in phase passed in a VM with the new programs put into an existing image; not yet in a built one.
- 2026-12-30T07:00Z The desktop of a signed-in person now says the word on a socket of its own, apart from the one that checks passwords. Built and tested in a virtual machine; it waits for image 33. The desktop's half is T2709.
- 2026-12-30T07:01Z Two outside readers have the change.
- 2026-12-30T07:21Z Review points repaired and pushed; unit tests pass.
- 2026-12-30T07:21Z Both outside readings are judged and the review points repaired, each with a test. Ready for image 33; the image's own check and the desktop's half come with it.
