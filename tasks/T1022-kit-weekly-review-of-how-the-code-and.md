---
id: T1022
title: Kit: weekly review of how the code and the work folders are organized, week of 2026-12-21
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T20:36Z
---

## Goal

The weekly review of how kit/ and desktop/ are organized (agents/coordinators.md). The last one was T123.

What it reads: files that stand in the wrong place or have grown past what one person reads, names that no longer say what they are, documents that name something gone, checks with no owner, and what the agents' work left behind on the Mac and on the build machine.

It changes little itself: it lists, ranks and does the small safe ones. Nothing is deleted that belongs to another agent, to a branch not merged, or to the owner.

## Done when

- [ ] A page in kit/docs lists what was found, ranked, each with what to do and what it costs
- [ ] The small safe ones are done on one branch, with no change of behavior
- [ ] What the work folders hold is measured, and what may go is listed for the coordinator, not deleted

## Log

- 2026-12-23T20:21Z started
- 2026-12-23T20:36Z Read the whole of kit/ and desktop/ for organization. The first findings, ranked in the page to come:
  - The compositor's check is one file of 16,915 lines, and 88 of the 111 compositor commits since 2026-12-16 touch it.
  - 89 checks take their helpers from another check (packages/components/test/behaviour.py), 29 from painter.py.
  - The macOS job repeats about 20 lines of shell in 12 steps, and its Python takes in up to 15 files made for Linux.
  - kit/ never runs clippy; a first count is running on a hosted runner.
  - 18 documents had no line in the index, and 5 proposals said that nothing was built although it is.
- 2026-12-23T20:36Z The small safe edits are made in the worktree and not committed yet: documents, comments, the ci tool's help after a command, and two package tests skipped where macOS cannot run them. The native module's inputs are unchanged, so nothing needs a build.
