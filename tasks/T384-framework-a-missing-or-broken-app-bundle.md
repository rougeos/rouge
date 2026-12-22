---
id: T384
title: Framework: a missing or broken app bundle fails the start loudly instead of leaving a blank window
status: in-progress
owner: framework agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:11Z
---

## Goal

An app started on a bundle that does not exist opens a window, draws nothing, prints no error and never exits.

Found on 2026-12-22 by the renderer update's agent (T042): a check of its own named a bundle that its job does not build, and on the workflow's runners the window stayed blank for 90 seconds with every thread asleep. On the build machine an old copy of the bundle happened to be there, so the check passed. Two full runs and about an hour went into looking for a fault in the renderer.

A bundle that cannot be read, or that fails while loading, must end the start with a clear error and a failing exit code, in the development command and in a packaged app alike.

## Done when

- [ ] The cause named: where the start path swallows a missing or unreadable bundle, and whether a bundle that throws while loading is swallowed the same way
- [ ] A start on a missing bundle, an unreadable one and one that throws at load ends within a second with an error naming the path and a failing exit code; a behaviour check for each, seen to fail first
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-22T03:11Z started
