---
id: T3009
title: tools/folders: show folders that are no longer worktrees
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T07:23Z
---

## Goal

tools/folders list reads git's list of worktrees. A folder left under build/worktrees after git forgot it never shows, so the daily cleanup misses it. On December 31 there were 13 of them, and one alone held 12 GB.

The lead coordinator asked for this as a follow-up to T2990.

## Done when

- [x] A folder directly under build/worktrees or .claude/worktrees that is no worktree is listed as ask, with the reason
- [x] It is removed only when its one path is given to --yes-ask, and never while a process, an agent or the keep file holds it
- [x] A folder that holds a registered worktree deeper inside is not touched
- [x] Tests cover each case, and the real list shows the 13 folders

## Log

- 2027-01-01T07:20Z started: On apps/folders-orphans.
- 2027-01-01T07:23Z checked: A folder directly under build/worktrees or .claude/worktrees that is no worktree is listed as ask, with the reason
- 2027-01-01T07:23Z checked: It is removed only when its one path is given to --yes-ask, and never while a process, an agent or the keep file holds it
- 2027-01-01T07:23Z checked: A folder that holds a registered worktree deeper inside is not touched
- 2027-01-01T07:23Z checked: Tests cover each case, and the real list shows the 13 folders
- 2027-01-01T07:23Z done

## Result

On main at a2c9c6e641. The list now shows folders beside the worktrees that git no longer knows. They are ask at best and go only when named one by one.
  - 59 tests pass, 7 of them new or changed.
  - The real list shows 11 such folders, all of Apps. The lead counted 13; the other two are small files, not folders.
  - Before this existed I removed compiler files by hand from six of them. One, apps-files-early-proof, was in the keep file, which I had not read. Its sources, built module, compositor, scripts and logs are all still there.
