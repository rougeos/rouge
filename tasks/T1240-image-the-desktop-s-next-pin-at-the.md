---
id: T1240
title: Image: the desktop's next pin, at the seventh joint tree
status: in-progress
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T05:10Z
---

## Goal

The image takes the desktop's work since b6fe0bf4, at the commit of Kit's seventh joint tree, 3687a4105, which is on main.

With it go:

- T251: the files of ours for Thai and Korean, and Rouge System as one name for the interface font.
- T1159: the apps service answers to com.rougeos.Apps alone. Its former name goes.
- T1183: the framework's package says which steps it serves.
- T1238: Files, packaged under an account's trial id, beside the image's copy.

What stays out: the look of GTK apps (T761). Its service comes with the eighth tree.

## Done when

- [ ] Every reference to the desktop's commit is at 3687a4105, and each vendored digest is worked out again there
- [ ] Thai and Korean text is drawn with our files in a program that is not ours, read on the image
- [ ] The apps service has one name, and the desktop's reader lists the image's apps under it
- [ ] Files under an account's trial id and the image's Files run side by side, each with its own data, and the same after a restart of both
- [ ] One full run on the branch is read job by job, and Files' first frame beside main's is told to the coordinator

## Log

- 2026-12-24T05:10Z started
- 2026-12-24T05:10Z Started: branch base/desktop-pin6, from main at 6272b7ff4. First everything is prepared locally; one push when the coordinator says so.
