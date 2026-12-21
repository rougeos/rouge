---
id: T290
title: Task board: goals, results and questions in lines and lists instead of one block
status: done
owner: board agent
area: kit
created: 2026-12-21
updated: 2026-12-21T05:03Z
---

## Goal

The owner, 2026-12-21: "I see some tasks that have big blobs of text with no new lines. Can you update them so that they're more readable?"

What was found: about 125 goals, 40 results and 15 questions of the desktop's tasks are one paragraph of 450 to 1,300 characters.

The Tasks app already draws paragraphs and lists; the text was simply written as one block, and a result is folded to one line by the tool.

To do:
- Give the tool a way to lay a section out again in lines, paragraphs and lists, that refuses any change of words.
- Lay out the goals, results and questions of the desktop's and the apps' tasks with it, those in the owner's inbox and in progress first.
- Let a result keep its lines.
- Write the rule down for whoever writes a task next.

## Done when

- [x] The tool lays a section out again and refuses a change of words, with tests
- [x] Every goal, result and question of the kit and apps tasks longer than a few lines is in short paragraphs or lists, words unchanged
- [x] A result keeps its lines, and the spec and AGENTS.md say how a task's text is written
- [x] The coordinator has looked at the board in the running Tasks app

## Log

- 2026-12-21T03:50Z started: reading the tool, the app's Markdown and Choice parsing
- 2026-12-21T03:53Z tools/task reflow ID --section Goal|Result|Choice (text on standard input, --dry-run): same words in the same order or refused;
  - a bullet '- ' is the one marker a goal or a result may gain, a question none; no log line, updated kept;
  - done keeps a result's lines. 27 tool tests pass (5 new)
- 2026-12-21T03:53Z checked: The tool lays a section out again and refuses a change of words, with tests
- 2026-12-21T03:56Z laid out the waiting and in-progress tasks' long goals and questions (about 50 sections in 40 tasks) with tools/task reflow from branch kit/t290-board;
  - validate passes; three examples sent to the coordinator: T135, T257, T074
- 2026-12-21T04:02Z The owner looked and did not see it fixed ('I just need more newlines in the .md files').
  - Measured: the goals of tasks in progress are laid out, but 730 Log lines over 300 characters remain in the open kit tasks, with long paragraphs the first pass left alone.
  - The agent's scope is widened to the Log, Done-when items and Answers, with a lower bar (200 characters).
- 2026-12-21T04:07Z pushed 59ec1e27: a log entry or Done-when item of several lines (indented ' - ' items under it), reflow --section Log and 'Done when', log with several lines;
  - 29 tool tests pass; app unit tests added for the forms; Answers not split (choice.ts would drop the form).
  - Waiting Choices (13) and Goals (7) of every area laid out by sentence at a 200-character bar.
- 2026-12-21T04:10Z checked: Every goal, result and question of the kit and apps tasks longer than a few lines is in short paragraphs or lists, words unchanged
- 2026-12-21T04:10Z Board laid out through reflow, every area:
  - Logs of every task (2,459 entries now in lines: 405 waiting, 766 in progress, 65 queued, 1,223 done; 24 stay one long sentence with nothing to cut), Done-when items over 200 characters in 72 tasks (cut at ';' or sentence ends, as items under the item), the waiting tasks' questions and goals;
  - validate passes with the branch's tool.
  - Answers not split: the app's choice parser reads any other line there as a broken choice.
  - Rule text for the spec and AGENTS.md committed on the branch (148906d6), not yet pushed: waiting for the branch run so as not to cancel it.
- 2026-12-21T04:14Z Merged main twice (no rebase); pushed bd9fabf2: the rule for the spec and AGENTS.md (both of the owner's sentences quoted) for the coordinator to read.
  - Second pass over what was still over 300 characters (build/t290/long.py, every area, open tasks first): cut at colons and semicolons outside parentheses and code, echoed option lists '(1: ...; 2: ...)' at each option, a piece still over 300 at a comma or ' and ' near its middle; 162 sections laid out through reflow, none refused; validate passes.
  - Lines still over 300: Log 549 -> 146, Goal 19 -> 4, Done when 13 -> 1, Choice 3 -> 2 (both are option lines, byte for byte by rule), Result 2 -> 0, Answer 17 (one line by the app's format).
  - What is left is one long parenthetical or an owner's quote line with no cut outside parentheses.
- 2026-12-21T04:15Z Landed on main: the tool (8924970c: reflow for Goal, Result, Choice, Log and Done when; a log entry, a Done-when item and a result keep several lines; 29 tests) and the rule in the spec and AGENTS.md (3d43c51b).
  - The coordinator ran a mechanical pass over every task of every area (sentence ends, then semicolons and colon lists), and the agent a second one for what remained: lines over 300 characters went from about 2,400 to about 170, each of those one long parenthetical or an option line kept byte for byte.
  - Answers are left as typed (the form cannot carry lines without an app change; not worth it now).
- 2026-12-21T04:43Z checked: A result keeps its lines, and the spec and AGENTS.md say how a task's text is written
- 2026-12-21T04:43Z Result of my part:
  - Branch run 50726581963 on a8e21df5 passed, arm64: unit-pictures (with the new markdown and choice unit tests), conformance, behaviour 1 and 2.
  - Tool: reflow for Goal, Result, Choice's question, Log and Done when; log and done keep lines; 29 tool tests pass. Landed on main as 8924970c; the rule for the spec and AGENTS.md as 3d43c51b.
  - Pass one (split.py): sentence ends outside parentheses, backticks and short quotes, and '; ' in a long sentence, at a 200-character bar; a log entry or Done-when item keeps its first sentence on its line, the rest as ' - ' items.
  - Pass two (long.py): a line still over 300 cut after a colon or semicolon outside parentheses and code, an echoed option list at each 'N:', then at a comma or ' and ' near the middle; no piece under 30 characters.
  - Lines over 300 characters, before pass two and after: Log 549 -> 146, Goal 19 -> 4, Done when 13 -> 1, Choice 3 -> 2 (option lines, kept byte for byte), Result 2 -> 0, Answer 17 -> 17.
  - Known limits: an Answer stays one line (the app reads any other line there as a broken choice; the coordinator ruled it is not worth changing now); a line that is one long parenthetical is not cut. Accepted by the coordinator.
- 2026-12-21T05:03Z checked: The coordinator has looked at the board in the running Tasks app
- 2026-12-21T05:03Z done

## Result

Long texts on the board are in short lines and lists, in every area, with no word changed.

- The tool: tools/task reflow lays a Goal, Result, Choice, Log or Done-when section out again and refuses any change of words; a log entry or item of several lines continues on indented lines; a result keeps its lines.
- The board: lines over 300 characters went from about 2,400 to about 170; what remains is single parentheticals, option lines and the owner's typed answers, kept as written.
- The rule is in AGENTS.md and specs/14-task-board.md.
- Looked at in the running Tasks app by the coordinator: the selected task's longest text is 265 characters.
