---
id: T1995
title: Compositor: a build for people that knows nothing of the tests
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T07:22Z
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
