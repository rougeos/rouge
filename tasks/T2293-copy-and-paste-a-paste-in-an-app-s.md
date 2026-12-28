---
id: T2293
title: Copy and paste: a paste in an app's second window once put nothing in
status: in-progress
owner: t2293-lost-copy
area: kit
created: 2026-12-28
updated: 2026-12-28T04:57Z
---

## Goal

In one run of the framework's checks (2026-12-28, arm64), a text copied in one window of an app was not there when it was pasted from the menu in the app's other window. It has been seen once.

The check copies and clicks the other window at once, with no pause between. Twenty-four further rounds on the same tree and twenty-four on `main` were green, so nothing says that a change of that day caused it.

One place to look first: the compositor takes a copy only from the app that has the keyboard. If nobody has it for a moment while it goes from one window to the other, a copy that arrives then may be passed over without a word. That is a guess.

## Done when

- [ ] The cause is known, or the check says enough at its next failure to find it: what the copy was at the moment of the paste, and whether the paste was asked for
- [ ] A person's copy in one window of an app is never lost when they click the app's other window right after it, shown by a check that copies and clicks without a pause

## Log

- 2026-12-28T04:45Z assigned: t2293-lost-copy
- 2026-12-28T04:45Z started
- 2026-12-28T04:50Z Read the hand-overs. Main suspect: the renderer forgets its input serial when the menu's surface goes, and a copy written after that is dropped with no word. Found the run it was seen in (52216042272, arm64, edit-menu.surface.windows). No trial yet; plan sent to kit-coordinator.
- 2026-12-28T04:57Z kit-coordinator accepted the plan (#14870): the trace without a wait decides; also try the pointer moving off the menu and Copy by keyboard. Started hosted job gh-52227913831 (arm64): control, plain / pointer-off / keys, a late copy and a dropped copy put in.
