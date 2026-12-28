---
id: T2107
title: Builds: main takes the framework's module and our elements from the run that built them
status: in-progress
owner: t1491-module
area: os
created: 2026-12-27
updated: 2026-12-28T13:22Z
blocked: Ready in the seventeenth joint branch. Judged on main's first build after that landing.
parent: T2098
---

## Goal

Main compiles the framework's native module again after most landings, though a branch has just built the same thing. It cost 14 to 20 minutes in three of the last four landings, and every other branch waits that much longer for main's store.

The cause, measured in T2098: main takes a module only from a run of the head that was merged. A joint branch compiles it in an early run and takes it from its cache later, so the last run has none to give.

- Accept a run of an ancestor of the merged head too, if the workflow files, the tools and the module's key are the same at both commits. All other checks stay.
- The store of all branches is over its limit (52.5 of 50 GB): one entry of our elements for each branch, removed at the merge, and why an entry is 1.1 GB when 0.4 was expected.

## Done when

- [ ] After a joint landing main's image jobs take the module instead of compiling it, seen on a real run
- [x] The changed condition was read by both outside readers before it landed
- [ ] The Actions cache stays under 45 GB for two days, with no entry of main's lost

## Log

- 2026-12-27T15:17Z started
- 2026-12-27T15:17Z Started. Branch base/module-ancestor from main.
- 2026-12-27T15:22Z Part 1 committed: main also takes the module from an earlier commit of a merged head, with the same .github, os/tools, os/plugins and key inputs.
  - Reproduced first: the three landings' main runs compiled it. In a dry run against GitHub's answers all six image jobs (both architectures) now take it.
  - It also needed more runs looked at: the right one was up to the ninth of its name (the limit was 5).
- 2026-12-27T15:25Z Part 2 pushed on base/module-ancestor, a full run started.
  - The store: 52.75 GB of 50. Our elements 30.9 GB, of it branches 28.7 (about 1.1 GB an entry); 3 branches hold more than one entry of an architecture.
  - A branch now keeps one entry of our elements (gh-cache one, after the save; the sweep too). Main's are not touched.
  - What an entry holds is printed by element from this run on; 0.4 GB in the docs dates from 12-17.
- 2026-12-27T15:48Z Why an entry is 1.1 GB, measured on run 52129841957 (x86_64, unpacked 1.8 GB).
  - Nvidia's user space 633 MB and the firmware 462 MB: 1.1 of 1.8 GB. Debug files 0.37 GB. 0.4 GB in the docs was from before these.
  - They now have an entry of their own, named by their BuildStream keys: a branch that changes neither restores main's and saves none.
  - Built in seconds from their sources, but main's copy is what the nightly check compares, so they stay cached.
- 2026-12-27T16:13Z Run 52132763249, image jobs green: the elements' entry is 0.42 GB on x86_64 and 0.46 on aarch64 (were 1.11 and 1.19).
  - The large elements' entry, 0.70 and 0.73 GB, is saved by this branch only until main has one.
  - The branch's earlier entry was deleted at once; nothing was built twice. The test jobs are still running.
- 2026-12-27T16:33Z Review points repaired, main merged, pushed; a full run started.
- 2026-12-27T18:00Z Full build run of the repaired branch is green.
  - One-entry sizes per branch: 0.42 GB x86_64, 0.46 GB aarch64; firmware and graphics user space 0.70 and 0.73 GB.
  - Store: 44.2 GB in 49 entries at this reading.
  - The root tests of the accounts service fail one timing test, on this branch and on main alike.
- 2026-12-27T19:45Z blocked: Accepted and in the fourteenth. Waits until that is on main; then main's first image builds are read.
- 2026-12-27T20:50Z checked: The changed condition was read by both outside readers before it landed
- 2026-12-27T20:50Z On main with the fourteenth joint branch. Next: main's first image jobs are read: was the module taken or compiled, and the cache's size.
- 2026-12-27T21:29Z First main run with the change (52169653832), image jobs green.
  - The framework's module was taken from a branch run (52159072118) on both architectures, not compiled. Taking it: 22 s x86_64, 10 s aarch64.
  - Our elements' entries: 0.47 GB x86_64, 0.51 GB aarch64. Firmware and graphics user space: 0.70 and 0.73 GB.
  - Store: 52.4 GB in 83 entries, not under 45. 18.3 GB of it is 16 large entries of branches that do not have the change yet.
- 2026-12-27T22:42Z First branch run after it, x86_64 only (52173768770): one entry of our elements, 0.47 GB. Firmware and graphics user space read from main's, none saved by the branch.
  - Store later the same evening: 45.6 GB in 82 entries, still just over 45.
  - To read once more in two days.
- 2026-12-28T06:46Z The cache was over its limit on 2026-12-28 (58.9 GB listed, 50 allowed): 42 GB were copies of freedesktop-sdk's x86_64 parts, one for each branch.
  - The cause and the repair are in T1503's log. The two days of this task's last item count from the seventeenth's landing.
- 2026-12-28T11:36Z unblocked
- 2026-12-28T11:36Z Read on main's first run after the sixteenth joint branch (52236522205): the module was compiled again, 18 minutes on x86_64, though the branch had built it. The cause is being looked for.
- 2026-12-28T11:39Z Why main compiled the module on x86_64: the joint branch's second run found it in an older entry after its cache key moved, so it handed nothing on.
  - aarch64 had no such entry, compiled, and main took it.
  - Repair ready for reading: a branch restores the module by its exact key only.
- 2026-12-28T11:41Z Repaired in the seventeenth joint branch: a branch takes the module from a cache only under its exact name, so that it always has one of its own to hand on. Seen when main builds after that landing.
- 2026-12-28T13:22Z blocked: Ready in the seventeenth joint branch. Judged on main's first build after that landing.
