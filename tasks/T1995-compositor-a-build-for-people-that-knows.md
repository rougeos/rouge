---
id: T1995
title: Compositor: a build for people that knows nothing of the tests
status: in-progress
owner: t1995-test-hooks
area: kit
created: 2026-12-27
updated: 2026-12-27T11:22Z
---

## Goal

The compositor has options and variables that only its checks use. They are in the one build we make.

An image for people carries nothing of the tests (T1915, the base system's). So the test options and variables become a feature of the build: on for the checks and for test and development images, off in the image for people.

What a person or the system sets stays in both: the log's level, the renderer, reduced motion and the like. The list of those names is part of this task.

To come after the pieces that change the same files now: the desktops (T629), windows that open and close (T1116) and the menus' blink (T1592).

## Done when

- [ ] Without the feature the program refuses the test options as unknown, and reads none of the test variables; a check holds the list.
- [ ] With it, every check of the desktop workflow runs as today.
- [ ] The page of the compositor says which names stay in both builds, and what each is for.
- [ ] The base system knows the feature's name and builds the image for people without it (its part).

## Log

- 2026-12-27T10:52Z assigned: t1995-test-hooks
- 2026-12-27T10:52Z started
- 2026-12-27T10:54Z Listed the compositor's test options and variables and what stays in both builds; sent the list and plan to the coordinator. Next: a measurement of what the build without the feature leaves unused.
- 2026-12-27T11:03Z Measured: without the tests' socket about 120 items in 39 files are reached by nothing. The coordinator decides against a gate at each: the plain build alone does not report unreached code, which is not in the finished program anyway. The check looks at the finished program for the names of the options and variables and for the socket's own words.
- 2026-12-27T11:04Z Change and check written: feature test-hooks, one module for the test variables and options, control socket not built without it, test/plain-check.py in the desktop workflow's virtual-card job. The plain build does not yet have a way to change the touchpad's settings or the scale at run time (only the control socket does today). Hosted job gh-52098984798 runs.
- 2026-12-27T11:22Z The plain build does not yet have a way to change the touchpad's settings or the scale while the compositor runs: only the control socket does that. It is to be built with Settings. Branch for the hand-in: kit/t1995-hooks.
