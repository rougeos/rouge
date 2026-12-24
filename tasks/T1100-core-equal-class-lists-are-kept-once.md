---
id: T1100
title: Core: equal class lists are kept once
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-23
updated: 2026-12-24T00:40Z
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
- 2026-12-24T00:34Z Begun with the page: is it still worth doing, now that an element is 272 bytes?
  - The class lists are already sent once each, by number; the tree gives every element a copy again, as sent and as read.
  - A trial branch keeps the batches of Tasks, Files, Messages and about 40 canvas entries, and replays them three ways by turns: as now, without class lists, and with each distinct list read and held once.
  - Two hosted jobs run it, one on each architecture (gh-51474238390, gh-51474262409).
- 2026-12-24T00:40Z x86_64, 748 elements of Tasks, 41 canvas entries (gh-51474262409): the gain is smaller than the count said, and another weight is larger.
  - Tasks: 3.8 MB held becomes 2.0; reading and applying its first batch, 3.3 ms becomes 2.3.
  - Canvas: 6.5 MB held becomes 4.9 after 41 entries; all batches, 111 ms becomes 88.
  - Files: 11.0 MB held becomes 10.9. Its 3,000 records alone are about 10 MB, 243 bytes each as sent and about 3.5 KB as held.
  - Next, once the arm64 job ends: what the records and the other sent props would weigh in a closer form.
