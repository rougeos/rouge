---
id: T375
title: CI: a merge of main into a branch starts the other workflow's run for nothing
status: queued
owner: desktop checks agent
area: kit
created: 2026-12-22
updated: 2026-12-22T00:22Z
---

## Goal

A branch that merges main starts the other workflow's run for nothing.

Measured 2026-12-22 at 00:21Z, when the organization's limit of 60 jobs was reached with 34 more waiting (the OS coordinator's count): of the desktop's 16 runs in flight, three were on branches that change nothing in that workflow's part against main.

- the kit run on a compositor-only branch (twice: 8 jobs each)
- the desktop run on a framework-only branch (2 jobs)

Cause: a workflow's path filter looks at the files in the push, and a push that merges main carries main's files of the other part.

The coordinator cancelled the three by hand after checking each branch's difference against main.

## Done when

- [ ] On a kit/<name> branch, the kit workflow runs its jobs only when the branch differs from main under the kit workflow's paths, and the desktop workflow only when it differs under the desktop's; main is unchanged
- [ ] Shown on a branch that merges main and changes only the other part: the run ends in seconds with nothing built, and says why
- [ ] A branch that does change the part still gets its full run, and the words in square brackets still add jobs
- [ ] The OS coordinator is told before the workflow files change; kit/docs/ci.md and AGENTS.md say it
