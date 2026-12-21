---
id: T336
title: Tasks app: Command-Return sends the answer
status: in-progress
owner: tasks app agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:57Z
---

## Goal

The owner, 2026-12-21:

"Let's add CMD+Enter as shortcut to submit an answer in tasks app."

In the Tasks app, Command-Return sends the answer of the task that is open: from the written-answer field, from a picked option, from anywhere in the answer's form. The design round's thread already sends on Command-Return from its field.

## Done when

- [ ] Command-Return (Control-Return on Linux) sends the answer from the text field and with the focus on an option or elsewhere in the form; it does nothing when Send is disabled (nothing picked and nothing written, or a send in progress)
- [ ] The Send button tells its shortcut the way our controls do (a tooltip or the command's own label), not a new text in the form
- [ ] Behaviour checks: sent from the field, sent from a picked option, not sent when empty; the thread's field unchanged
- [ ] Landed, and the owner's Tasks app restarted on it when they are not in the middle of an answer

## Log

- 2026-12-21T10:57Z started
