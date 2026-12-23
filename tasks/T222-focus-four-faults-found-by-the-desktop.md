---
id: T222
title: Focus: four faults found by the desktop explorations
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T19:12Z
---

## Goal

Found on 2026-12-18 by the agents that built the quick launcher (T143) and the lock screen (T205), each worked around in its prototype and written in its doc.
- (1) An input's autofocus does not move the focus to a field mounted after the window's first frame (the launcher's field focuses itself in a layout effect), and the lock screen's field is not focused when the window first opens in the headless session.
- (2) A press on a person's button takes the keyboard out of the password field, and a field mounted again with autofocus does not take it back; macOS keeps the keys in the field.
- (3) The renderer's secure field has no accessible name in the tree; the lock screen names it through a group around it.
- (4) When the launcher's field takes the focus over the desktop prototype, the Messages window's thread lays out again a few frames later (reproduced 4 of 4 times by the first-frame check); the live launcher entry shows only the Files window for that reason.

The command system (T094) and every dialog depend on focus being right, so this goes with brick 4.

## Done when

- [x] A field given the focus on mount takes it when it is mounted after the window's first frame, and at start in a session with no pointer; held by a behaviour check
- [ ] Decided and held: whether a press on a button that is not a text field takes the keyboard from a focused field (macOS keeps it in the field)
- [ ] A secure text field has its accessible name in the tree without a group around it
- [ ] The Messages prototype's thread does not lay out again a few frames after another element takes the focus (or the cause named in the core)

## Log

- 2026-12-18T23:43Z assigned: kit coordinator
- 2026-12-23T19:12Z checked: A field given the focus on mount takes it when it is mounted after the window's first frame, and at start in a session with no pointer; held by a behaviour check
