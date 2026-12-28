---
id: T1995
title: Compositor: a build for people that knows nothing of the tests
status: done
owner: t1995-test-hooks
area: kit
created: 2026-12-27
updated: 2026-12-27T14:15Z
---

## Goal

The compositor has options and variables that only its checks use. They are in the one build we make.

An image for people carries nothing of the tests (T1915, the base system's). So the test options and variables become a feature of the build: on for the checks and for test and development images, off in the image for people.

What a person or the system sets stays in both: the log's level, the renderer, reduced motion and the like. The list of those names is part of this task.

To come after the pieces that change the same files now: the desktops (T629), windows that open and close (T1116) and the menus' blink (T1592).

## Done when

- [x] Without the feature the program refuses the test options as unknown, and reads none of the test variables; a check holds the list.
- [x] With it, every check of the desktop workflow runs as today.
- [x] The page of the compositor says which names stay in both builds, and what each is for.
- [x] The base system knows the feature's name and builds the image for people without it (its part).

## Log

- 2026-12-27T10:52Z assigned: t1995-test-hooks
- 2026-12-27T10:52Z started
- 2026-12-27T10:54Z Listed the compositor's test options and variables and what stays in both builds; sent the list and plan to the coordinator. Next: a measurement of what the build without the feature leaves unused.
- 2026-12-27T11:03Z Measured: without the tests' socket about 120 items in 39 files are reached by nothing. The coordinator decides against a gate at each: the plain build alone does not report unreached code, which is not in the finished program anyway. The check looks at the finished program for the names of the options and variables and for the socket's own words.
- 2026-12-27T11:04Z Change and check written: feature test-hooks, one module for the test variables and options, control socket not built without it, test/plain-check.py in the desktop workflow's virtual-card job. The plain build does not yet have a way to change the touchpad's settings or the scale at run time (only the control socket does today). Hosted job gh-52098984798 runs.
- 2026-12-27T11:22Z The plain build does not yet have a way to change the touchpad's settings or the scale while the compositor runs: only the control socket does that. It is to be built with Settings. Branch for the hand-in: kit/t1995-hooks.
- 2026-12-27T12:13Z Done and seen: branch kit/t1995-hooks at 3496fcf04. Desktop run 52102137519 green on arm64 and x86_64; kit run 52100865145 (at 0b36ee0cf) green, its autocorrect job after one re-run (a download answered 503). Waiting to land after T1592 and T2024; main is merged and run once more then. The base system's part is not done.
- 2026-12-27T12:13Z checked: Without the feature the program refuses the test options as unknown, and reads none of the test variables; a check holds the list.
- 2026-12-27T12:13Z checked: With it, every check of the desktop workflow runs as today.
- 2026-12-27T12:13Z checked: The page of the compositor says which names stay in both builds, and what each is for.
- 2026-12-27T12:14Z Read whole, handed in and joined into the forty-first version, sooner than planned: both whole runs of the branch are green on both processor types. The one red job was a download of the spelling check's dictionaries.
- 2026-12-27T13:54Z Waiting on the coordinator, nothing to do here: the work is accepted and in the forty-first version's branch, which runs the whole checks before it lands on main.
- 2026-12-27T14:15Z checked: The base system knows the feature's name and builds the image for people without it (its part).
- 2026-12-27T14:15Z done

## Result

On main in the forty-first version (d1042e094): the compositor's build for people refuses every test option and reads no test variable. The base system has the feature's name and the list, and builds its test images with it when it takes this version.
