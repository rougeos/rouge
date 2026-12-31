---
id: T428
title: OS tests and tools: the later stages of the organization review
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-29T19:01Z
---

## Goal

The later stages of the weekly organization review's plan (T411), which only make existing bricks tidier. Each changes no behaviour and rides inside the merge of a branch that touches the same files, so that none starts a build of its own.

In the order the review gives:

- the two workflow comments and the lab tool's usage line that no longer match;
- the dead tools removed (make-disk, repack-image, and boot-qemu once nothing cites it);
- cargo_vendor.py's unit tests run in the lint job (they run nowhere today);
- one preparation of a VM runner, used by the integrity, accounts and updates workflows;
- the accounts tests' parts behind one list, as the integrity groups are;
- vmtest.py moved beside the tests, with one module for recording results;
- the image checks moved out of the lint job into a script that runs on a loaded image;
- integrity.py split by area.

The review and its plan are in the untracked build/os-org-review/review-2026-12-21.md; the next weekly review reads what is left.

## Done when

- [ ] Each stage is landed inside a merge, or dropped with a reason in the log
- [ ] The same test keys and plan output before and after each stage

## Log

- 2026-12-29T19:01Z Taken over by T2584, which is done. One stage is dropped: os/tools/vmtest.py stays where it is, since nothing is gained by moving it.
- 2026-12-29T19:01Z done
