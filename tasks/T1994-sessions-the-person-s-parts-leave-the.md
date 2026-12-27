---
id: T1994
title: Sessions: the person's parts leave the test session's element
status: queued
owner: t1888-crashes
area: os
created: 2026-12-27
updated: 2026-12-27T07:22Z
parent: T1915
---

## Goal

The sign-in screen, the screen's units and what a session of a person needs come out of the test session's element into one of their own, so that an image for people can carry them and nothing of the test.

Today one element, `test/session`, brings both. The check of T1915 keeps it out of every image for people, and so keeps the desktop out too.

It moves files and names and changes no behaviour. It starts when the sessions' own terminals (T1980) are on `main`, which changes the same files.

## Done when

- [ ] A session element of its own holds the person's parts, with paths that do not say test; the test's tools, the open start and the other compositor stay in test/session
- [ ] The test and development images behave as before: a full run is green and read
- [ ] The check of T1915 passes on a trial image for people that carries the new element, without the desktop being let in
