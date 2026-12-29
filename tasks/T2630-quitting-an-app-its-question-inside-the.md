---
id: T2630
title: Quitting an app: its question inside the window comes forward
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:15Z
parent: T111
---

## Goal

A person who presses Quit and Eject sees the app's question about unsaved work, also when the app asks inside its own window.

Seen in the trial of 2026-12-29 (T2031, stage B): the question lay behind Files, and only "Waiting for Trial Editor to quit" was in sight. The compositor brings an app forward when its question is a dialog of its own; apps built on our framework ask inside the window, so nothing brought theirs forward.

## Done when

- [ ] An asked window that still stands after a moment with no dialog comes forward once, on every way to quit an app: the disk's question, the dock, Task Manager and the end of the session
- [ ] It does not come over a window that the person has gone to since
- [ ] A check is red without it

## Log

- 2026-12-29T15:02Z started
- 2026-12-29T15:04Z Checks for the change are pushed alone first, to see them red (hosted run gh-52547968385). The change itself is written: closing.rs brings a standing asked window forward after 1 s.
- 2026-12-29T15:15Z Seen red without the change (hosted arm64 run gh-52548346618): 4 new cases per renderer fail, nothing else. Now running the change on arm64 and x86_64: clippy, unit tests and the steps that quit or end.
