---
id: T222
title: Focus: four faults found by the desktop explorations
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T22:44Z
---

## Goal

Found on 2026-12-18 by the agents that built the quick launcher (T143) and the lock screen (T205), each worked around in its prototype and written in its doc.

Of the four faults, one is fixed (T353): a field mounted after the window's first frame takes the focus, and so does one at the start of a session with no pointer.

One is a task of its own, T984: the password field's name for a screen reader.

Left here:
- **A press on a button.** It takes the keyboard out of a focused field, as a press on a person's button did with the lock screen's password. macOS keeps the keys in the field. Which of the two we want is not decided; today only a floating panel keeps them.
- **The Messages prototype.** When the launcher's field took the focus, the thread in the Messages window laid out again a few frames later (4 of 4 times in the first-frame check). It was not looked at since, so a run says first whether it is still so.

## Done when

- [x] A field given the focus on mount takes it when it is mounted after the window's first frame, and at start in a session with no pointer; held by a behaviour check
- [ ] Decided and held: whether a press on a button that is not a text field takes the keyboard from a focused field (macOS keeps it in the field)
- [x] The password field's name is settled in T984: a password field has its accessible name without a group around it
- [ ] The Messages prototype's thread does not lay out again a few frames after another element takes the focus (or the cause named in the core)

## Log

- 2026-12-18T23:43Z assigned: kit coordinator
- 2026-12-23T19:12Z checked: A field given the focus on mount takes it when it is mounted after the window's first frame, and at start in a session with no pointer; held by a behaviour check
- 2026-12-23T19:35Z reworded the goal; it was:
  - Found on 2026-12-18 by the agents that built the quick launcher (T143) and the lock screen (T205), each worked around in its prototype and written in its doc.
  - (1) An input's autofocus does not move the focus to a field mounted after the window's first frame (the launcher's field focuses itself in a layout effect), and the lock screen's field is not focused when the window first opens in the headless session.
  - (2) A press on a person's button takes the keyboard out of the password field, and a field mounted again with autofocus does not take it back; macOS keeps the keys in the field.
  - (3) The renderer's secure field has no accessible name in the tree; the lock screen names it through a group around it.
  - (4) When the launcher's field takes the focus over the desktop prototype, the Messages window's thread lays out again a few frames later (reproduced 4 of 4 times by the first-frame check); the live launcher entry shows only the Files window for that reason.
  - The command system (T094) and every dialog depend on focus being right, so this goes with brick 4.
- 2026-12-23T19:35Z reworded item 3 of 'Done when'; it was: A secure text field has its accessible name in the tree without a group around it
- 2026-12-23T22:44Z checked: The password field's name is settled in T984: a password field has its accessible name without a group around it
