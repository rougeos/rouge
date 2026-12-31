---
id: T2916
title: Terminal — Keep prompts and lines in place after resizing and reopening a shell
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T09:50Z
parent: T507
---

## Goal

Reopen a session at a new width without splitting prompts or adding blank rows. Preserve the running shell and its history.

In the installed x86_64 trial of image 36 (52937945187), shrink Terminal from 30 rows by 110 columns to 22 by 87. The shell answers after reopening. The first prompt starts near the right edge and breaks across rows. Several empty rows precede the second size command.

Compare the pictures before resizing, after resizing and after reopening. Identify what the app, editor and environment service each retain.

## Done when

- [ ] Reproduce the misplaced output with generated text. Separate a live resize from replay of the same session. Identify where the first difference enters.
- [ ] Keep prior prompts, line breaks and new input in the expected positions after reopening wider or narrower. Preserve session identity and avoid replaying input.
- [ ] Check both Linux targets and compare the installed pictures and session behavior after the fix.

## Log

- 2026-12-31T09:50Z started
- 2026-12-31T09:50Z I checked the original pictures in run 52937945187. The prompt starts normally in G7-terminal-answer. After the resize, both size commands are left aligned in G7-terminal. On reopening, G7-terminal-reopened-before already shows split prompts and blank lines before the test asks for the saved variable.
