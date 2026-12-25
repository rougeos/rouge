---
id: T1515
title: Image: Kit's fourteenth desktop build
status: queued
owner: t1335-pin
area: os
created: 2026-12-24
updated: 2026-12-25T00:10Z
parent: T1335
---

## Goal

Kit's fourteenth desktop build (4380ce657) in our image, after the thirteenth has landed (T1496).

What it brings: a session is ready as soon as its shell is on the screen, without the two seconds it waits today at every start (T1505). An app that stops reading for a while is not cut off (T1486), a blur costs the graphics card less (T1507), and what an app answers is on the screen one refresh sooner (T1390).

## Done when

- [ ] The pin and the renderer's pin are moved, the power service's file says that it shows nothing, and a full run is green
- [ ] On the test PC no start of the session waits for a program that shows nothing (T1505)
- [ ] On the test PC the desktop looks and answers as with the build before

## Log

- 2026-12-24T23:15Z Prepared on base/desktop-pin14 (on pin13's head), nothing pushed: pins at 4380ce657, node-host's crate digest (the compositor's is unchanged), rouge-power.shell says shows = no, service-check learns the word (two new cases; service-check-test 201 passed), and G3 reads the compositor's READY=1 line: sent, and not at the bound.
- 2026-12-24T23:20Z To go with the build after this one (Kit's fifteenth, T1511): the session's units get 20 s for their start, since a start without a graphics card may wait 10 s for one.
- 2026-12-24T23:52Z Main (9f3a8d1d1) merged into base/desktop-pin14, with T1518 and T1508's first three items on it; local checks and the lint job's self-tests pass. Nothing pushed; waiting for the word after T1317.
- 2026-12-25T00:10Z base/desktop-pin14 merged origin/main (ab7a8fe60) and is pushed at 91840365d, once, with no job word; one full run, 51691765923, is in progress.
