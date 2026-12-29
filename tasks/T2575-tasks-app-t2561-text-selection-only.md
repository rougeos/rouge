---
id: T2575
title: Tasks app (T2561): text selection only selects a single line
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T10:59Z
parent: T2561
---

## Goal

The owner (2026-12-29), testing the newly opened Tasks app after T2561: "Bug in the tasks app text selection: it only selects text on a single line."

Investigate why dragging across a multi-line wrapped paragraph in the Tasks app (`kit/apps/tasks/`, or underlying Kit/Rune selectable text hit-testing / macOS drag selection) only selects text on a single line, fix it, and verify multi-line selection + `Command-C` copy on macOS as well as Linux.

## Done when

- [x] Dragging across wrapped lines inside a multi-line paragraph in the Tasks app selects across all lines (not capped to a single line)
- [x] Verified on macOS (as well as Linux behaviour checks) that multi-line drag selection and Command-C copy the full selected text

## Log

- 2026-12-29T09:46Z assigned: kit-coordinator
- 2026-12-29T09:46Z started
- 2026-12-29T09:49Z Found: not wrapping. A selection stayed inside one text, and most lines of a task are texts of their own; our own check even asked for that.
  - The renderer can select over several texts; our framework did not offer it. Now `select-text` on the element that holds them makes them one selection, and Tasks' details and reports use it (kit/t2575-select-across, 93dac12f06).
  - New checks: the Tasks app on Linux, and on GitHub's Mac a real drag over a wrapped paragraph, down and up over several texts, and Command-C. Running now.
- 2026-12-29T10:11Z checked: Dragging across wrapped lines inside a multi-line paragraph in the Tasks app selects across all lines (not capped to a single line)
- 2026-12-29T10:11Z checked: Verified on macOS (as well as Linux behaviour checks) that multi-line drag selection and Command-C copy the full selected text
- 2026-12-29T10:11Z Seen on a Mac with a real pointer and Command-C (GitHub's macOS 15): a paragraph of three lines, down and up over several texts, a part, Command-A, and texts that stay apart. The Tasks app on Linux: 147 checks, none failed.
  - The owner gets the app with one command. The landing on main follows when the rest of the run is over.
- 2026-12-29T10:16Z The whole run of the branch is read: macOS, units and pictures green. Its three red lines are explained.
  - Two were the new check's own (it used places from before the page moved), repaired and green since.
  - One is the word list's old fault, which the 70th build repaired; the branch is from before it.
  - It lands with the 71st build. The owner has the app already, by one command.
- 2026-12-29T10:59Z done

## Result

On main with the desktop's 71st build (7fa4482bd6). A drag selects over wrapped lines and from one paragraph into the next, and Command-C copies all of it.
Checked on Linux and on a Mac. The owner's app has had it since the morning.
