---
id: T273
title: Tasks app: a question keeps its lines
status: done
owner: kit coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T02:30Z
---

## Goal

Owner, 2026-12-21: 'In the task app: can we make it so that the text under "your choice" respected the new lines from the source task file? Here it's rendered as just one big blob.'

Found: the app joined the question's lines with spaces, and the tool that writes a question folded it to one line first, so no task file had lines to respect.

## Done when

- [x] The app shows a question's lines and paragraphs as the task file has them
- [x] tools/task ask keeps the lines of a question, and can write an unanswered question again
- [x] The questions now waiting on the owner are written in lines, with the same words and options
- [x] Seen in the owner's running app, read from its tree

## Log

- 2026-12-21T02:09Z Cause: the app joined a question's lines with spaces, and the tool folded a question to one line before writing it, so no task file had lines to keep.
  - Changed: the tool keeps a question's lines and paragraphs (a line that would read as an option, a lean or a heading is refused), the app shows each line and each paragraph break, and 'ask --reword' writes an unanswered question again.
  - The 22 questions waiting on the owner in the kit area were written again in lines by a script that asserts the words are unchanged (numbered points as paragraphs '(1)', lettered ones on their own lines), keeping their options and their place in the inbox.
  - In the owner's running app, reopened after reading that no field held unsent text: a question shows as separate lines (7 for one task, read from the tree).
  - Unit tests 30 of 30, the tool's 22 of 22. Pushed as kit/task-question-lines (d294ea23) for the framework's checks.
- 2026-12-21T02:09Z checked: The app shows a question's lines and paragraphs as the task file has them
- 2026-12-21T02:09Z checked: tools/task ask keeps the lines of a question, and can write an unanswered question again
- 2026-12-21T02:09Z checked: The questions now waiting on the owner are written in lines, with the same words and options
- 2026-12-21T02:09Z checked: Seen in the owner's running app, read from its tree
- 2026-12-21T02:30Z done

## Result

A question keeps its lines: tools/task ask keeps the lines and paragraphs of a question and can write an unanswered one again (--reword); the Tasks app shows each line and paragraph break.

The 22 questions waiting on the owner were written again in lines with the same words and options.

Run 50712297701 green; on main as a3fc9243; seen in the owner's running app from its tree.
