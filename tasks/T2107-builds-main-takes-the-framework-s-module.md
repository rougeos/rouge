---
id: T2107
title: Builds: main takes the framework's module and our elements from the run that built them
status: in-progress
owner: t1491-module
area: os
created: 2026-12-27
updated: 2026-12-27T15:22Z
parent: T2098
---

## Goal

Main compiles the framework's native module again after most landings, though a branch has just built the same thing. It cost 14 to 20 minutes in three of the last four landings, and every other branch waits that much longer for main's store.

The cause, measured in T2098: main takes a module only from a run of the head that was merged. A joint branch compiles it in an early run and takes it from its cache later, so the last run has none to give.

- Accept a run of an ancestor of the merged head too, if the workflow files, the tools and the module's key are the same at both commits. All other checks stay.
- The store of all branches is over its limit (52.5 of 50 GB): one entry of our elements for each branch, removed at the merge, and why an entry is 1.1 GB when 0.4 was expected.

## Done when

- [ ] After a joint landing main's image jobs take the module instead of compiling it, seen on a real run
- [ ] The changed condition was read by both outside readers before it landed
- [ ] The Actions cache stays under 45 GB for two days, with no entry of main's lost

## Log

- 2026-12-27T15:17Z started
- 2026-12-27T15:17Z Started. Branch base/module-ancestor from main.
- 2026-12-27T15:22Z Part 1 committed: main also takes the module from an earlier commit of a merged head, with the same .github, os/tools, os/plugins and key inputs.
  - Reproduced first: the three landings' main runs compiled it. In a dry run against GitHub's answers all six image jobs (both architectures) now take it.
  - It also needed more runs looked at: the right one was up to the ninth of its name (the limit was 5).
