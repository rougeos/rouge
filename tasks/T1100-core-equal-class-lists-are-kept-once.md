---
id: T1100
title: Core: equal class lists are kept once
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-23
updated: 2026-12-24T00:32Z
---

## Goal

What an element was sent is kept for later changes, and half of it is class lists that are equal. The count of T566 found 1.8 MB of it in the Tasks app and about 4 MB in a canvas entry.

Equal class lists are kept once, as sent and as decoded, in a window's own tree. The styles they make are shared the same way, which T566 does for a list's rows only.

After T566, on what it leaves.

## Done when

- [ ] The count before and after, for Tasks, Files and one canvas entry, and private memory measured on both architectures
- [ ] Commit and frame times by turns: none slower beyond its noise
- [ ] A change on one element never shows on another with the same classes: a check, seen to fail first

## Log

- 2026-12-24T00:32Z started
