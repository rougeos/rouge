---
id: T2561
title: Tasks app: make task text selectable and copyable
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T10:59Z
---

## Goal

The owner (2026-12-29): "In the tasks app, can we make the task text selectable? I can't copy the key generation command."

Kit already supports opt-in selectable text (`kit/design/tokens.md`: text is non-selectable by default in UI chrome, while content areas opt in), and `kit/apps/tasks/` currently has no selectable text elements.

Enable text selection on task reading/content areas in `kit/apps/tasks/` (task title/ID, goal, choice/question, answer, result, done-when items, log entries, thread messages, and reports) so commands, IDs, commit hashes, and paragraphs can be selected and copied cleanly, while keeping UI chrome non-selectable.

## Done when

- [x] Task detail content in the Tasks app (goal, choice/question, answer, result, done-when items, log entries, thread messages, and reports) is selectable and copyable with Cmd-C / context menu
- [x] Inline code and commands (such as the T2294 command) can be cleanly selected and copied from the Tasks app
- [x] Chrome controls (buttons, sidebar list rows, badges, toolbar labels) remain non-selectable per kit/design/tokens.md
- [x] Verified in the Tasks app (including Tasks test suite)

## Log

- 2026-12-29T08:04Z assigned: t2561-tasks-copy
- 2026-12-29T08:06Z started
- 2026-12-29T08:08Z Text of the task, thread and report made selectable (one text at a time), code blocks got a Copy button, RadioGroup got hasSelectableLabels; pushed 10f547bd52, hosted jobs gh-52478704348 (arm64) and gh-52478726672 (x86_64) running
- 2026-12-29T08:44Z Green at 01c0af533a: gh-52481936923 (arm64) and gh-52481955359 (x86_64), tasks part 142 pass 0 fail, apps/tasks tests 65, components 288, typecheck clean.
  - Faults seen red: nothing selectable (16 lines), field names selectable (3 lines).
  - Not done: no context menu for selected text; selection stays within one text block; not tried on macOS.
- 2026-12-29T08:44Z checked: Inline code and commands (such as the T2294 command) can be cleanly selected and copied from the Tasks app
- 2026-12-29T08:44Z checked: Chrome controls (buttons, sidebar list rows, badges, toolbar labels) remain non-selectable per kit/design/tokens.md
- 2026-12-29T08:44Z checked: Verified in the Tasks app (including Tasks test suite)
- 2026-12-29T08:45Z assigned: kit-coordinator
- 2026-12-29T08:45Z Joined into the 70th build, green on both processors: every text of a task can be selected and copied, and a block of code has a Copy button that takes it exactly as it is in the file.
  - A selection stays within one paragraph. There is no menu for it yet: Command-C copies.
  - The owner's app has it once the build is on main and the app is started again.
- 2026-12-29T09:22Z On main (96471d77f8), ahead of the 70th build. A new copy of the app is ready beside the one that is open; it opens with one command, given to the owner by message.
  - Checked on a Mac: it builds with the module that our workflow made, and its screens draw. Selecting and copying was checked on Linux; on a Mac it is the owner's first try.
- 2026-12-29T09:22Z checked: Inline code and commands (such as the T2294 command) can be cleanly selected and copied from the Tasks app
- 2026-12-29T10:59Z checked: Task detail content in the Tasks app (goal, choice/question, answer, result, done-when items, log entries, thread messages, and reports) is selectable and copyable with Cmd-C / context menu
- 2026-12-29T10:59Z done

## Result

On main with the desktop's 71st build (7fa4482bd6). What a task, a question, a log and a report say in the Tasks app can be selected and copied with Command-C.
There is no menu for copying yet. A selection over several paragraphs came with T2575.
