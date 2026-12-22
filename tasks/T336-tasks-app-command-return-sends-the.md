---
id: T336
title: Tasks app: Command-Return sends the answer
status: done
owner: tasks app agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:29Z
---

## Goal

The owner, 2026-12-21:

"Let's add CMD+Enter as shortcut to submit an answer in tasks app."

In the Tasks app, Command-Return sends the answer of the task that is open: from the written-answer field, from a picked option, from anywhere in the answer's form. The design round's thread already sends on Command-Return from its field.

## Done when

- [x] Command-Return (Control-Return on Linux) sends the answer from the text field and with the focus on an option or elsewhere in the form; it does nothing when Send is disabled (nothing picked and nothing written, or a send in progress)
- [x] The Send button tells its shortcut the way our controls do (a tooltip or the command's own label), not a new text in the form
- [x] Behaviour checks: sent from the field, sent from a picked option, not sent when empty; the thread's field unchanged
- [x] Landed, and the owner's Tasks app restarted on it when they are not in the middle of an answer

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
- 2026-12-21T11:16Z Mutant runs on the remote machine (the code changed in the run's container only):
  - Without the field's onSubmit: shortcut.sent-from-field-once fails, nothing is sent. So a multi-line field keeps Command-Return whether or not it submits, and the window's command never sees a press made in the field: one press, one send.
  - With the command never enabled: shortcut.sent-from-option fails.
  - The New Task check pressed the key in a multi-line field, which keeps it, so it could not fail; it now presses it from the dialog's Area menu (7ec92fc7). Rerunning with the dialog not modal, and comparing the Tasks canvas pictures with main's.
- 2026-12-21T11:21Z Remote run on 7ec92fc7: the eight shortcut checks pass; with New Task not modal, shortcut.not-from-new-task fails (the answer behind the dialog was sent from its Area menu), so the modal scope is needed and the check bites.
- 2026-12-21T11:24Z Started kit.yml on 7ec92fc7 by hand (its head is marked [skip ci]): run 50789974115. The picture comparison with main is queued on the remote machine behind two other jobs.
- 2026-12-21T11:30Z Waiting: the picture comparison has been queued on the remote machine for ten minutes behind two long jobs of other tasks; left in the queue, not waited on. The workflow run goes on meanwhile.
- 2026-12-21T11:45Z Pictures: the 16 Tasks canvas entries, light and dark, rendered on the remote machine from the branch and from main's app sources: 32 pictures, 0 differ byte for byte. The form looks as before (the tooltip shows only on hover).
- 2026-12-21T11:52Z Workflow run 50789974115 (on 7ec92fc7): arm64 build, conformance and both behaviour shards passed; unit-pictures failed in npm-test only.
  - The Tasks controllers' test (react-test-renderer, no native host) broke: an active CommandWindow publishes its commands to the host, which is not there.
  - Fixed in f3c8a4ac: the test draws the window inactive, both draws alike. Pushed unmarked; the unit tests rerun on the remote machine too.
- 2026-12-21T11:55Z Remote: the Tasks unit tests on f3c8a4ac, 45 pass, 0 fail. Waiting for the workflow run on f3c8a4ac.
- 2026-12-21T12:23Z Workflow run 50794617362 on f3c8a4ac: the arm64 jobs passed (build, unit-pictures, conformance, behaviour-1, behaviour-2); the x86_64 jobs that ended passed too, behaviour-2 x86_64 still running and not deciding.
  - The Tasks suite in behaviour-1 arm64: 104 pass, 0 fail, the eight shortcut checks among them.
  - Not verified: the key on macOS (Command-Return) in the owner's app; on Linux it is Control-Return, as the command system maps Mod.
  - Ready for the coordinator to land.
- 2026-12-21T12:23Z checked: Command-Return (Control-Return on Linux) sends the answer from the text field and with the focus on an option or elsewhere in the form; it does nothing when Send is disabled (nothing picked and nothing written, or a send in progress)
- 2026-12-21T12:23Z checked: The Send button tells its shortcut the way our controls do (a tooltip or the command's own label), not a new text in the form
- 2026-12-21T12:23Z checked: Behaviour checks: sent from the field, sent from a picked option, not sent when empty; the thread's field unchanged
- 2026-12-21T12:25Z Landed on main (3752b9ee): run 50794617362 read by the coordinator (every arm64 job green; x86_64 green but its second behaviour shard, still running, which decides no run) and the app's code read. Left: the owner's Tasks app restarted on it (after the main checkout's module is rebuilt on the new renderer pin, and only when no answer is being written), and the key tried on macOS.
- 2026-12-21T12:40Z The owner's Tasks app is restarted on main (72ac54e4) at 12:42Z, after reading its tree for unsent text (none) and with the owner away from the Mac for 13 minutes; its tree shows the Send button's tooltip. The display is off, so the window fills in when it turns on. Left: the key tried by the owner on macOS.
- 2026-12-21T12:40Z checked: Landed, and the owner's Tasks app restarted on it when they are not in the middle of an answer
- 2026-12-21T23:29Z done

## Result

On main and in the owner's Tasks app since 2026-12-21 12:42Z. Left for the owner: trying the key.
