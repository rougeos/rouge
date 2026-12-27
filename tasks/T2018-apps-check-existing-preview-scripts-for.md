---
id: T2018
title: Apps — Check existing preview scripts for unexpected Mac builds
status: queued
owner: Apps preview review
area: apps
created: 2026-12-27
updated: 2026-12-27T09:26Z
parent: T1873
---

## Goal

Kit T2014 changes the off-screen canvas command on its combined branch. Check which existing Apps design branches still use a command that can compile when the cached module does not match. Distinguish the owner’s Open Preview from the off-screen command.

Read source and task metadata only. Leave the previews intact. Do not start a canvas, build or install.

## Done when

- [ ] Trace the commands in current Apps previews. Count the branches that have the new guard, use the earlier behavior or could not be read.
- [ ] Prove on a disposable mismatched module that the new command stops before building. Use inert substitutes for any build or display commands.
- [ ] Report the effect on existing previews, the safe way to check them and any follow-up for Kit.
