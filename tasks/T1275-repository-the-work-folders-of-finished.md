---
id: T1275
title: Repository: the work folders of finished pieces are found and removed
status: in-progress
owner: t1275-work-folders
area: kit
created: 2026-12-24
updated: 2026-12-24T08:00Z
---

## Goal

558 working copies of the repository are registered on the owner's Mac. The editor's file watcher and the system's search index read all of them, which was about half of the machine's load on 2026-12-23 (measured by the OS coordinator).

They stay because nobody removes one when its piece of work is done. An agent also makes extra ones, for a merge or a trial, and leaves them.

A tool lists the ones that can go, and says for each why, and what would be lost with it: commits that are nowhere else, files never added, ignored files that no build makes again. It removes only what it is told to. The rule that a finished piece takes its folders with it goes into the agents' brief.

The review of 2026-12-23 (T1022) has scripts that already answer most of these questions.

## Done when

- [ ] One command lists the folders of a finished piece of work, with what would be lost, in under a minute, and changes nothing.
- [ ] It refuses a folder with an agent, an open task, an open design round, a loose file or a commit that is nowhere else, each seen to be refused in a test.
- [ ] The finished folders of this area are gone, and the number that is left is on the task.
- [ ] The brief for agents says when they remove their own.

## Log

- 2026-12-24T07:50Z assigned: t1275-work-folders
- 2026-12-24T07:50Z Handed to a new agent. It writes the tool and its tests and lists what could go; it removes nothing of anybody's. The coordinator reads the list and gives the word, folder by folder.
- 2026-12-24T07:51Z started
- 2026-12-24T08:00Z tools/folders and its tests are written; 42 tests pass.
  - On the real tree list takes about 30 s (581 worktrees). Now taking out each rule to see its test fail.
