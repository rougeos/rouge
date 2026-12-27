---
id: T1626
title: Text: a name too long for its row fades at its end, in the base controls
status: done
owner: t1593-sidebar-rows
area: kit
created: 2026-12-26
updated: 2026-12-27T07:09Z
parent: T315
preview: canvas kit/t1626-name-fade: Long names: fade or ellipsis (compare)
---

## Goal

Owner, 2026-12-26, on Files' sidebar (T875):

"When the sidebar items are longer, we'll need a standard way to truncate, as part of the base controls. I'd like to try doing this with a fade, like in [the reference app]."

The fade itself is in the framework since T315 (`truncate-fade`: only when the text is cut, at its end, 1.5 times the text's size long). No control uses it: sidebar rows, list rows and the others still end in an ellipsis.

Show it in the controls first, beside today's, then make it the standard where the owner wants it. A file's name keeps its end visible (T861): that stays as it is unless the owner says otherwise.

## Thread

- 2026-12-26T12:08Z agent, iteration 1: Names too long for their row, ending in a fade: in sidebars, lists and tables. The switch at the top goes back to today's ellipsis.
  - File names keep their end, as today. Menus, titles and buttons follow the same choice when it is built.
  - your turn: 1 "Fade, in names and in the line under them" (I lean to this), 2 "Fade in names only", or 3 "Keep the ellipsis"?
- 2026-12-27T03:00Z owner: I'm good to fade both. The file apps will need another case which is what happens when we want to truncate a large file name in the middle instead. I believe we already wrote some code for that.
- 2026-12-27T03:00Z agent, state: seen
- 2026-12-27T03:01Z agent: Fading both, then. And yes, the middle cut is written: lists and tables can keep a file name's end ("North coast survey…rev 2.pdf"), and it stays as it is beside the fade; the 'File name' table at the bottom of the preview shows it.
  - The Files app does not switch it on yet; I'm passing that to the coordinator.
- 2026-12-27T03:01Z owner: Nice!
- 2026-12-27T03:01Z agent, state: seen

## Done when

- [x] A preview shows long names in a sidebar and in a list with the fade beside today's ellipsis, short names among them, light and dark, a selected row and one with a count
- [x] The owner's choice is the library's, in every control that cuts a name, with its checks
- [x] The apps are told, with an entry in kit/docs/changes.md

## Log

- 2026-12-26T12:03Z assigned: t1593-sidebar-rows
- 2026-12-26T12:03Z started
- 2026-12-26T12:06Z Trial on kit/t1626-name-fade: a canvas entry 'Long names: fade or ellipsis (compare)' with the fade behind a trial switch; no library default changes. Type check passes; no checks and no run (design round).
  - File names that keep their end (middle cut, T861) are left as they are.
- 2026-12-26T12:08Z preview: canvas kit/t1626-name-fade: Long names: fade or ellipsis (compare)
- 2026-12-26T12:08Z Iteration 1 posted (branch kit/t1626-name-fade), entry 'Long names: fade or ellipsis (compare)', with three choices to look at.
- 2026-12-27T03:01Z Owner, 2026-12-27 03:00Z, in the thread: "I'm good to fade both. The file apps will need another case which is what happens when we want to truncate a large file name in the middle instead. I believe we already wrote some code for that."
  - Settled: names and the line under them fade. Middle cut for file names exists (List titleCut, Table cut; T861) and is kept; apps/files on main does not use it.
- 2026-12-27T03:30Z The coordinator said to build it: merging main (2446c6049), then the fade becomes the library's default.
- 2026-12-27T03:33Z Built on kit/t1626-name-fade (e6a11dfd2): the fade is the library's look in every control that cuts a name; the trial switch is gone; kit/docs/changes.md has its entry. tsc passes but for modules not linked in this worktree. Two hosted jobs running: the checks, and the same check with the ellipsis put back.
- 2026-12-27T07:09Z checked: A preview shows long names in a sidebar and in a list with the fade beside today's ellipsis, short names among them, light and dark, a selected row and one with a count
- 2026-12-27T07:09Z checked: The owner's choice is the library's, in every control that cuts a name, with its checks
- 2026-12-27T07:09Z checked: The apps are told, with an entry in kit/docs/changes.md
- 2026-12-27T07:09Z done

## Result

On main as 939df13a4, with the desktop's thirty-eighth build: names and the line under them fade at their end in every control that cuts one. Numbers keep the ellipsis.

A file's name can be cut in the middle: titleCut on a List, cut on a Table's column. kit/docs/changes.md has the entry, and the apps' coordinator is told.

Checked in the whole run on both processor types.
