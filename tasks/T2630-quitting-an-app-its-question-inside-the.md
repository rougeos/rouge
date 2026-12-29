---
id: T2630
title: Quitting an app: its question inside the window comes forward
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:47Z
parent: T111
---

## Goal

A person who presses Quit and Eject sees the app's question about unsaved work, also when the app asks inside its own window.

Seen in the trial of 2026-12-29 (T2031, stage B): the question lay behind Files, and only "Waiting for Trial Editor to quit" was in sight. The compositor brings an app forward when its question is a dialog of its own; apps built on our framework ask inside the window, so nothing brought theirs forward.

## Done when

- [x] An asked window that still stands after a moment with no dialog comes forward once, on every way to quit an app: the disk's question, the dock, Task Manager and the end of the session
- [x] It does not come over a window that the person has gone to since
- [x] A check is red without it

## Log

- 2026-12-29T15:02Z started
- 2026-12-29T15:04Z Checks for the change are pushed alone first, to see them red (hosted run gh-52547968385). The change itself is written: closing.rs brings a standing asked window forward after 1 s.
- 2026-12-29T15:15Z Seen red without the change (hosted arm64 run gh-52548346618): 4 new cases per renderer fail, nothing else. Now running the change on arm64 and x86_64: clippy, unit tests and the steps that quit or end.
- 2026-12-29T15:30Z arm64 run gh-52550121965: clippy both ways and 724 unit tests pass; the steps pass but one new case of mine, which picked the wrong window of a two-window app. Fixed in the check; running again.
- 2026-12-29T15:43Z Built and pushed on kit/t2630-question-forward (5063bff59a). Closing step green on both renderers on arm64 (gh-52553069905) and x86_64 (gh-52553064837).
  - Clippy both ways, 724 unit tests, and app_hide, dock_windows, game_mode, first_click_paste and lock_leave pass (gh-52550121965, gh-52550116694, same compositor code).
  - Not done: the full desktop workflow, and a look with a real app.
- 2026-12-29T16:00Z A gap closed: after a press on the dock that took the person to another app, the window no longer comes over it; new check for it.
  - At c14dae12ab: clippy both ways, 724 unit tests and the steps closing, app_hide, dock_windows, game_mode, first_click_paste, lock_leave pass on arm64 (gh-52555519784) and x86_64 (gh-52555515775).
  - Not done: the full desktop workflow, and a look with a real app.
- 2026-12-29T16:01Z Read by the coordinator and in the seventy-fourth's joint branch (c14dae12ab), with a sentence in the session's spec.
  - Left for the base's trial on image 28: the trial editor that asks inside its window.
- 2026-12-29T16:04Z checked: An asked window that still stands after a moment with no dialog comes forward once, on every way to quit an app: the disk's question, the dock, Task Manager and the end of the session
- 2026-12-29T16:04Z checked: It does not come over a window that the person has gone to since
- 2026-12-29T16:04Z checked: A check is red without it
- 2026-12-29T18:47Z done

## Result

On main with the desktop's 74th build (6e252fc20d). The trial with a real app and a real disk is part of T2031, on the first image that has this build.
