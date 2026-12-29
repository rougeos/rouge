---
id: T2503
title: Services: the caller check reads a long list of mounts line by line
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T01:34Z
---

## Goal

Every system service looks at who calls it before it does anything. For that it also reads the caller's list of mounts, to tell an app in a sandbox from a person's own program.

That list is read as a whole today, up to a fixed length. It is to be read line by line, so that its length does not matter.

## Done when

- [ ] The list is read line by line, and what the check decides is the same as before
- [ ] The cost of a call is measured with a short and with a very long list
- [ ] Both outside readers have read it, and it is on main

## Log

- 2026-12-29T00:51Z Taken on. It begins when the merge on T2305's branch is done and tested.
- 2026-12-29T01:02Z Begun, on a branch of its own from main.
- 2026-12-29T01:34Z The list is read in small pieces, whatever its length, and nothing of it is kept.
  - What the check decides is the same: the rule as it was is in the tests, and both agree on 50,000 lists.
  - A check takes 0.2 ms with the usual list, as before, 1 ms with 1,000 mounts and 12 ms with 10,000.
  - On a local branch, for the coordinator to read.
