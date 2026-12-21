---
id: T336
title: Tasks app: Command-Return sends the answer
status: in-progress
owner: tasks app agent
area: kit
created: 2026-12-21
updated: 2026-12-21T11:10Z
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
- 2026-12-21T11:00Z Read the form, the command system and the renderer's field.
  - The Tasks app has no command registry yet: it gets one per window (TasksView, TasksWindow), as the Files prototype has.
  - Plan: a command answer.send (Mod+Enter) whose handler the answer's form registers, enabled exactly when Send is; the field keeps its own Command-Return through onSubmit, which the field consumes, so the window does not see that press (to be proven by a check).
  - New Task gets a modal command scope while open, so that Command-Return in the dialog never sends the answer behind it.
- 2026-12-21T11:02Z Pushed ee419804 to kit/t336-cmd-return ([skip ci]); type check, native module and the Tasks suite started on the remote build machine.
- 2026-12-21T11:10Z Remote run on ee419804 passed: the type check, and the whole Tasks suite, 0 failures, with the seven new checks:
  - shortcut.not-sent-when-empty, shortcut.sent-from-option (focus on the group), shortcut.disabled-once-answered
  - shortcut.send-tooltip (Send Answer, Ctrl+Enter), shortcut.sent-from-field-once
  - shortcut.not-from-new-task, shortcut.thread-field-unchanged, shortcut.sent-reply-once
  - Next: mutant runs, to see each check fail without the part it guards.
