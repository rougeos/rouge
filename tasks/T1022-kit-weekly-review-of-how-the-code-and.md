---
id: T1022
title: Kit: weekly review of how the code and the work folders are organized, week of 2026-12-21
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-24T06:13Z
---

## Goal

The weekly review of how kit/ and desktop/ are organized (agents/coordinators.md). The last one was T123.

What it reads: files that stand in the wrong place or have grown past what one person reads, names that no longer say what they are, documents that name something gone, checks with no owner, and what the agents' work left behind on the Mac and on the build machine.

It changes little itself: it lists, ranks and does the small safe ones. Nothing is deleted that belongs to another agent, to a branch not merged, or to the owner.

## Done when

- [x] A page in kit/docs lists what was found, ranked, each with what to do and what it costs
- [x] The small safe ones are done on one branch, with no change of behavior
- [x] What the work folders hold is measured, and what may go is listed for the coordinator, not deleted

## Log

- 2026-12-23T20:21Z started
- 2026-12-23T20:36Z Read the whole of kit/ and desktop/ for organization. The first findings, ranked in the page to come:
  - The compositor's check is one file of 16,915 lines, and 88 of the 111 compositor commits since 2026-12-16 touch it.
  - 89 checks take their helpers from another check (packages/components/test/behaviour.py), 29 from painter.py.
  - The macOS job repeats about 20 lines of shell in 12 steps, and its Python takes in up to 15 files made for Linux.
  - kit/ never runs clippy; a first count is running on a hosted runner.
  - 18 documents had no line in the index, and 5 proposals said that nothing was built although it is.
- 2026-12-23T20:36Z The small safe edits are made in the worktree and not committed yet: documents, comments, the ci tool's help after a command, and two package tests skipped where macOS cannot run them. The native module's inputs are unchanged, so nothing needs a build.
- 2026-12-23T20:45Z The page is kit/docs/organization-review/2026-12-23.md: nine findings, ranked, and a plan in eight stages.
  - First stage: the checks' helpers out of behaviour.py and painter.py. The most valuable is the compositor's check, one file of 16,915 lines, and it wants a moment with no compositor branch in flight.
  - Clippy over the whole of kit/ (gh-51432505205): 3 errors in tests, 42 warnings to read, 42 more only in one crate's test build. No fault among them that was seen.
  - The small safe edits and the page are on kit/t1022-organization. Types pass; the plain tests of packages/system, packages/cli and the Tasks app's store have no failure. No workflow run was started.
- 2026-12-23T20:45Z Work folders measured, nothing deleted: 348 folders, 132 GB on the disk. 40 of them (21.2 GB) may go on the coordinator's word, 8 more after a question, 39 hold commits that are neither on main nor on GitHub as they are. The list, folder by folder, went to the coordinator by message.
- 2026-12-23T20:45Z checked: A page in kit/docs lists what was found, ranked, each with what to do and what it costs
- 2026-12-23T20:45Z checked: The small safe ones are done on one branch, with no change of behavior
- 2026-12-23T20:45Z checked: What the work folders hold is measured, and what may go is listed for the coordinator, not deleted
- 2026-12-23T21:45Z blocked: Finished and reported; the branch is in the joint tree (kit/joint-e0, 0658efee2). Waits for that tree to land on main, which is the coordinator's.
- 2026-12-23T22:44Z done
- 2026-12-24T06:13Z The first of the work folders are gone: 21 finished ones of this area, all on main, nothing uncommitted, no agent there. Each was looked into first; their branches stay, and commits of the renderer that lay only in one of them are kept in our local copy (refs/kept/). The disk went from 194 to 209 GB free. 558 folders are still registered.

## Result

On main in c3fe8e0a1 and 26c285a2a. Its follow-ups are tasks of their own (T1037, T1076).
