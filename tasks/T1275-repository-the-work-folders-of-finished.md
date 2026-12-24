---
id: T1275
title: Repository: the work folders of finished pieces are found and removed
status: done
owner: t1275-work-folders
area: kit
created: 2026-12-24
updated: 2026-12-24T10:03Z
---

## Goal

558 working copies of the repository are registered on the owner's Mac. The editor's file watcher and the system's search index read all of them, which was about half of the machine's load on 2026-12-23 (measured by the OS coordinator).

They stay because nobody removes one when its piece of work is done. An agent also makes extra ones, for a merge or a trial, and leaves them.

A tool lists the ones that can go, and says for each why, and what would be lost with it: commits that are nowhere else, files never added, ignored files that no build makes again. It removes only what it is told to. The rule that a finished piece takes its folders with it goes into the agents' brief.

The review of 2026-12-23 (T1022) has scripts that already answer most of these questions.

## Done when

- [x] One command lists the folders of a finished piece of work, with what would be lost, in under a minute, and changes nothing.
- [x] It refuses a folder with an agent, an open task, an open design round, a loose file or a commit that is nowhere else, each seen to be refused in a test.
- [x] The finished folders of this area are gone, and the number that is left is on the task.
- [x] The brief for agents says when they remove their own.

## Log

- 2026-12-24T07:50Z assigned: t1275-work-folders
- 2026-12-24T07:50Z Handed to a new agent. It writes the tool and its tests and lists what could go; it removes nothing of anybody's. The coordinator reads the list and gives the word, folder by folder.
- 2026-12-24T07:51Z started
- 2026-12-24T08:00Z tools/folders and its tests are written; 42 tests pass.
  - On the real tree list takes about 30 s (581 worktrees). Now taking out each rule to see its test fail.
- 2026-12-24T08:54Z Branch kit/t1275-work-folders: tools/folders, 42 tests, a section in agents/machines.md.
  - list takes about 30 s on 591 worktrees: 115 can go, 235 ask, 241 keep. Kit: 73 can go (5.8 GB by du). Nothing was removed.
- 2026-12-24T08:59Z Added at the coordinator's word: ask for a folder used in the last 3 hours, or linked into by another worktree.
  - 44 tests pass, both new ones seen to fail without their rule. Kit now: 65 can go, 52 ask, 161 keep. Nothing removed.
- 2026-12-24T09:20Z Used by the coordinator on kit's own folders: 65 could go, 64 removed (about 5 GB; every branch stays). One was held back because it had just been read. The tool is in the tenth build (kit/joint-j0).
- 2026-12-24T10:03Z checked: One command lists the folders of a finished piece of work, with what would be lost, in under a minute, and changes nothing.
- 2026-12-24T10:03Z checked: It refuses a folder with an agent, an open task, an open design round, a loose file or a commit that is nowhere else, each seen to be refused in a test.
- 2026-12-24T10:03Z checked: The finished folders of this area are gone, and the number that is left is on the task.
- 2026-12-24T10:03Z checked: The brief for agents says when they remove their own.
- 2026-12-24T10:03Z done

## Result

On main in c537f2965: tools/folders list says which work folders can go, with the reasons, and changes nothing; tools/folders remove judges each one again as it takes it away. It never deletes a branch.
Used on this area's folders: 64 of the 65 that could go are gone, about 5 GB. The last one had just been read and can go later. 52 are to be asked about and 161 stay.
The shared brief tells agents when they remove their own.
