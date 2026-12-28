---
id: T2453
title: The twenty-second joint branch: what goes in, and its whole check
status: in-progress
owner: joint-22
area: os
created: 2026-12-28
updated: 2026-12-28T19:51Z
---

## Goal

Test the next finished pieces of the base system together, in one long run, and bring the desktop's sixty-fifth version into the image.

It holds the question at an app's first start (T1733), our core apps in the image (T515), commands on the computer from a dev environment (T2355) and several people signed in at once (T1940).

With them come a start entry that is whole after a power cut (T2433), a network of its own for each person's apps (T2143), the packages for typing Korean and Chinese (T2308), and a desktop that hangs and is started again (T2442).

A piece whose own run is red comes out again. Others may join before the full run.

## Done when

- [ ] The accepted pieces are merged, one merge each, and every local check is green
- [ ] The desktop's pin is moved, with what the base has to do for it
- [ ] Every piece that needs an image run of its own has a green one, or is out again
- [ ] A full run on the branch's head is green, and the branch is on main

## Log

- 2026-12-28T19:51Z started
- 2026-12-28T19:51Z The ten pieces are merged locally, one commit each. Three things where two pieces meet need a repair of their own before the push.
