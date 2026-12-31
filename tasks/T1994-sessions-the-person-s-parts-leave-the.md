---
id: T1994
title: Sessions: the person's parts leave the test session's element
status: in-progress
owner: t1888-crashes
area: os
created: 2026-12-27
updated: 2026-12-29T03:31Z
blocked: On main with the thirteenth. Left: the check on an image for people that carries the session, which waits for the sign-in screen (T1276)
parent: T1915
---

## Goal

The sign-in screen, the screen's units and what a session of a person needs come out of the test session's element into one of their own, so that an image for people can carry them and nothing of the test.

Today one element, `test/session`, brings both. The check of T1915 keeps it out of every image for people, and so keeps the desktop out too.

It moves files and names and changes no behaviour. It starts when the sessions' own terminals (T1980) are on `main`, which changes the same files.

## Done when

- [x] A session element of its own holds the person's parts, with paths that do not say test; the test's tools, the open start and the other compositor stay in test/session
- [x] The test and development images behave as before: a full run is green and read
- [ ] The check of T1915 passes on a trial image for people that carries the new element, without the desktop being let in

## Log

- 2026-12-27T14:08Z started
- 2026-12-27T14:08Z A person's session and sign-in screen are in rouge/session; test/session keeps the open start, its tools and two marks. The check of T1915 passes on the new element's files laid into a made root, and turns red with the test drop-in there. A full run is under way.
- 2026-12-27T14:49Z The forty-first desktop's branch stands on the log line change and has the same compile error; both are repaired in one go.
- 2026-12-27T16:12Z Full run 52126695458 read: all integrity groups green (play, setup, people among them), both architectures' images and lint; the one red is accounts short-5's S-C-died (T178's). The check of T1915 on an image for people with the new element was tried only on a made root holding the element's files, not on a built image.
- 2026-12-27T17:52Z blocked: Built and accepted; waits for the thirteenth joint branch (run 52138384319) to land.
- 2026-12-27T18:37Z checked: A session element of its own holds the person's parts, with paths that do not say test; the test's tools, the open start and the other compositor stay in test/session
- 2026-12-27T18:37Z checked: The test and development images behave as before: a full run is green and read
- 2026-12-27T18:37Z unblocked
- 2026-12-27T18:37Z blocked: On main with the thirteenth. Left: the check on an image for people that carries the session, which waits for the sign-in screen (T1276)
- 2026-12-29T03:31Z The sign-in screen is on main, so the wait is over. Left: the check on a trial image for people that carries the session.
